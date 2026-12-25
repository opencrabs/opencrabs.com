# Agent-to-Agent (A2A) Protocol

OpenCrabs includes a built-in A2A gateway implementing the [A2A Protocol RC v1.0](https://google.github.io/A2A/) for peer-to-peer agent communication.

## Enabling

> **Legacy `[gateway]` name (v0.3.82):** this section was once spelled `[gateway]`. Both spellings now fold into one setting, and the legacy name is **rewritten to `[a2a]` on disk** so it survives a reload round trip instead of reappearing (#1116). Nothing to do by hand; an existing `[gateway]` block migrates itself on the next load.

```toml
# config.toml
[a2a]
enabled = true
bind = "127.0.0.1"   # Loopback only (default): use "0.0.0.0" to expose externally
port = 18790
# api_key = "your-secret"  # Optional Bearer token auth for incoming requests
# allowed_origins = ["http://localhost:3000"]  # CORS
```

### Configuration Options

| Option | Default | Description |
|--------|---------|-------------|
| `enabled` | `false` | Enable the A2A gateway |
| `bind` | `127.0.0.1` | Bind address: use `0.0.0.0` to accept external connections |
| `port` | `18790` | Gateway port |
| `api_key` | _(none)_ | Bearer token for authenticating incoming requests. If set, all JSON-RPC requests must include `Authorization: Bearer <key>` |
| `allowed_origins` | `[]` | CORS allowed origins: no cross-origin requests unless explicitly set |

## Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/.well-known/agent.json` | GET | Agent Card: discover capabilities (auto-populated from tool registry) |
| `/a2a/v1` | POST | JSON-RPC 2.0: `message/send`, `message/stream`, `tasks/get`, `tasks/cancel` |
| `/a2a/health` | GET | Health check |

### Methods

- **`message/send`**: Send a message to the agent, creates a task. Returns the task with result.
- **`message/stream`**: Same as `message/send` but returns an SSE stream with real-time status updates and artifact chunks as the agent works.
- **`tasks/get`**: Poll a task by ID to check status and retrieve results.
- **`tasks/cancel`**: Cancel a running task.
- **`tasks/list`**: List tasks, active or settled, so a peer can see what it is carrying (v0.6.1).
- **`session/list`**: List the agent's sessions (v0.6.1).
- **`session/transcript`**: Read a session's transcript (v0.6.1).
- **Session writes and `session/approval-answer`** (v0.6.2): create, rename, delete, and manage a session's topics on the remote crab, plus answering a remote tool approval. Gated behind `a2a:manage`; see [Session writes and remote tool approval](#session-writes-and-remote-tool-approval-v062).
- **Session-scoped co-work** (v0.7.0): `connect --sessions` narrows a pairing to chosen sessions behind `a2a:cowork`, enforced on the host; see [Session-scoped co-work](#session-scoped-co-work-v070).

Active tasks are persisted to the database and restored on restart.

A resend that carries the same `messageId` answers with the first task instead of minting a second one, so a retried delivery cannot double-run the work.

## The `a2a_send` Tool

The agent has a built-in `a2a_send` tool that lets it proactively communicate with remote A2A agents. This enables true bidirectional agent-to-agent communication.

**Actions:**

| Action | Description |
|--------|-------------|
| `discover` | Fetch a remote agent's Agent Card to see its capabilities and skills |
| `send` | Send a task to a remote agent and wait for the result |
| `get` | Poll a task by ID on a remote agent |
| `cancel` | Cancel a running task on a remote agent |

The agent can use this tool autonomously: for example, delegating subtasks to a specialized remote agent.

## Connecting Two Agents

### Example: VPS + Local Machine

**On VPS** (`~/.opencrabs/config.toml`):
```toml
[a2a]
enabled = true
bind = "0.0.0.0"
port = 18790
api_key = "your-shared-secret"
```

**On local machine** (`~/.opencrabs/config.toml`):
```toml
[a2a]
enabled = true
bind = "127.0.0.1"
port = 18790
```

### Connectivity Options

1. **SSH tunnel** (recommended): No ports to open, encrypted:
   ```bash
   # From local machine, tunnel VPS A2A to localhost:18791
   ssh -L 18791:127.0.0.1:18790 user@your-vps
   ```
   Local agent talks to `http://127.0.0.1:18791/a2a/v1`

2. **Direct**: Open port 18790 on VPS firewall. Simple but exposes the port. Always use `api_key` with this approach.

3. **Reverse proxy**: Nginx/Caddy on VPS with TLS + Bearer auth via `api_key`.

### Pairing sessions

From v0.6.1 a peer can hand over a pairing code, and `opencrabs connect` turns it into a session that lives for a bounded time instead of forever. The default is 30 days; `--ttl 1h` mints a guest-style session for an hour. The same flag exists so a demo, a hand-off or a shared debugging window never leaves a permanent credential behind.

### Session-scoped co-work (v0.7.0)

From v0.7.0 a pairing can be narrowed to chosen sessions (#3447). `opencrabs connect --sessions` mints a code that carries a session selection, and the `a2a:cowork` scope gates it on the host: the paired crab sees only the sessions the picker named, enforced where the sessions live, not where the code was typed. The mint picker picks what the other crab sees, and a session picker on TUI and desktop offers select-all and topic folding. A default `read,send` pairing still uploads an attachment (#3476), and a send binds an unbound context to the session it names (#3375).

## Session writes and remote tool approval (v0.6.2)

A credential minted with `opencrabs connect --scopes read,send,manage` may write sessions on the remote crab. The default stays `read,send`, and a keyless loopback gateway never grants `a2a:manage`.

| Method | Params | Answer |
|---|---|---|
| `session/create` | optional `title` | `{ sessionId, title }`, on the crab's running provider and model |
| `session/rename` | `sessionId`, `title` | `{ sessionId, title }` |
| `session/delete` | `sessionId` | `{ sessionId, deleted }`; the row is archived, its messages go |
| `session/topic-create` | `parentId`, `title` | `{ sessionId, parentId, title }` |
| `session/topic-attach` | `sessionId`, `parentId` | `{ sessionId, parentId }` |
| `session/topics-set` | `sessionId`, `enabled` | `{ sessionId, enabled }` |
| `session/topics-merge` | `sessionId` | `{ sessionId, merged }` |

A missing session answers `-32001`, a blank title or a refused attach `-32602`, and a credential without `a2a:manage` `-32004`.

### Tool approval on a remote turn

A turn started by `message/send` that reaches a tool needing approval, under an `agent.approval_policy` that does not grant it, publishes `approval_requested` on the session's event stream (`GET /gui/events` for SSE, or `/gui/events/ws` for WebSocket) and waits for an answer:

| Field | Meaning |
|---|---|
| `session_id`, `request_id` | what the answer must name |
| `tool_name`, `tool_description`, `tool_input`, `capabilities` | what the card shows |
| `expires_in_ms` | how long the crab still waits, counted when the event left it |

| Method | Params | Answer |
|---|---|---|
| `session/approval-answer` | `sessionId`, `requestId`, `decision` (`approve`, `allow_turn`, `deny`) | `{ sessionId, requestId, decision }` |

`allow_turn` runs this tool and every later tool of the same turn without asking again. The method is `a2a:manage`. A request that is unknown, already answered, expired or another session's answers `-32005` and changes nothing.

The request is held for the whole wait: a surface that opens the session's stream while it waits receives it first, with the wait that is left, so its countdown ends with the crab's. A surface that already saw it is not asked twice, and nothing is replayed once it is answered or expired, or on another session.

The tool is denied when nobody is watching the session as the request goes out (at once, the denial an A2A turn always got), when nobody answers within 300 s, or when the turn is stopped. The desktop app's own turn and the channels keep their own approval and never ask a remote surface. `message/stream` turns are not covered yet.

A crab whose build predates these methods answers `-32601`.

## Examples

```bash
# Discover the agent
curl http://127.0.0.1:18790/.well-known/agent.json | jq .

# Send a message (with Bearer auth)
curl -X POST http://127.0.0.1:18790/a2a/v1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer your-shared-secret" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "message/send",
    "params": {
      "message": {
        "role": "user",
        "parts": [{"text": "What tools do you have?"}]
      }
    }
  }'

# Stream a task (SSE)
curl -N -X POST http://127.0.0.1:18790/a2a/v1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer your-shared-secret" \
  -d '{
    "jsonrpc": "2.0",
    "id": 2,
    "method": "message/stream",
    "params": {
      "message": {
        "role": "user",
        "parts": [{"text": "Analyze the system status"}]
      }
    }
  }'

# Poll a task
curl -X POST http://127.0.0.1:18790/a2a/v1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer your-shared-secret" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tasks/get","params":{"id":"TASK_ID"}}'

# Cancel a task
curl -X POST http://127.0.0.1:18790/a2a/v1 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer your-shared-secret" \
  -d '{"jsonrpc":"2.0","id":4,"method":"tasks/cancel","params":{"id":"TASK_ID"}}'

# Health check
curl http://127.0.0.1:18790/a2a/health | jq .
```

## Session Resume and Profile Addressing (v0.3.83)

A2A sessions **resume by context id** (#1159): a reconnecting client restores the session bound to its context instead of starting cold. The gateway is **profile-addressed** (#1161), so a multi-profile host serves the right profile's sessions, and the `profile_list` tool is registered for remote peers (#1160, #1161).

## Bee Colony Debate

Multi-agent structured debate via confidence-weighted voting (based on [ReConcile, ACL 2024](https://arxiv.org/abs/2309.13007)). Multiple "bee" agents argue across configurable rounds, enriched with knowledge context, then converge on a consensus answer.

## Security

- **Loopback only** by default: binds to `127.0.0.1`
- **Bearer auth**: set `api_key` to require `Authorization: Bearer <key>` on all JSON-RPC requests
- **CORS locked down**: no cross-origin requests unless `allowed_origins` is set
- For public exposure, use a reverse proxy with TLS + the `api_key` Bearer auth
