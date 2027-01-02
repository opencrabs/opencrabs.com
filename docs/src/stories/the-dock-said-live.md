# The dock said LIVE. YouTube had two frames.

<div class="story-meta">

*X · Incident* **DevOps · Infra**

</div>

Four platforms, one broadcast, and three of them showed a spinner while OBS insisted every target was live and had been for minutes. The crab found the cause in the encoder logs: five hardware encoders at 1080p60 on a chip with two encode engines, and a YouTube relay that had pushed two frames in seventy-five seconds. The fix was subtraction, one encode into a local hub and stream-copy out to all four. Then it wired the chat into OBS, caught itself posting as the wrong Google account, and built the stats dashboard while the stream was still running.

<div class="story-author">

Adolfo Usier · Creator

</div>

**Real incident, 2027-01-01 into 01-02.** One Mac, OBS, four simultaneous destinations: X, YouTube, Twitch and Kick. Viewers on three of them watched a loading spinner. The dock disagreed. The crab worked it end to end, on air, in the same session the audience was watching:

- **The dock was lying, and the logs proved it:** YouTube was closing the connection because no video arrived (RTMP send error 32, broken pipe). The plugin reconnected, the socket was accepted, and the dock started a fresh "live" timer. "Live for three minutes" meant "the socket connected on the latest retry", not "YouTube has video". YouTube's own stream health read `noData` the entire time
- **Five encoders, two engines:** OBS was running five Apple VideoToolbox H.264 sessions at 1080p60 at once, one each for Twitch, the local recording, YouTube, Kick and X, the last three through obs-multi-rtmp. The chip has two video encode engines. 30 to 56% of frames lost on Twitch and the recording, 92 to 99% skipped on the relays. At its worst the YouTube relay pushed **2 frames in 75 seconds**, then logged "Reconnecting in 2.00 seconds"
- **The usual suspects ruled out with measurements, not guesses:** rendering lag was 0.0%, so frames were dying between the renderer and the encoder, not on the network. The new local speech setup was ruled out too, separate hardware, its encoder service at 5% CPU. The control case settled it: the night before, recording only, one encoder, 0.0% skipped
- **Why one bad relay poisoned the others:** the relay that kept reconnecting always held the newest encoder session, and the newest session is the one starved hardware drops first. Kick and X kept older sessions and got partial frames, which is why they span occasionally instead of dying outright
- **A known upstream bug, not a config mistake:** OBS feeds every encoder on a canvas from one thread, and its VideoToolbox encoder hardcodes RealTime off while always setting an expected frame rate. When the hardware falls behind, that thread blocks and every output suffers, stream, recording and replay buffer alike. Open upstream since September 2026
- **The fix was subtraction:** stop encoding five times. One OBS encode publishes to a MediaMTX hub bound to loopback only, then one `ffmpeg -c copy` pusher per platform forwards the same bytes to all four. No re-encode, no quality loss, five encodes became one
- **Two traps that cost real time:** ffmpeg reading RTMP back out of MediaMTX gets no codec parameters and silently drops video, so the pushers read RTSP instead. And MediaMTX 1.18+ enables MoQ by default on ports bound to every interface, which got turned off along with every other listener the setup did not need
- **Chat wired into OBS, read-only first:** two docks beside the preview so reading and replying never meant leaving the stream. X chat turns out to need no login at all to read, the old Periscope chain is dead. YouTube's official chat API 404s on low-latency broadcasts, a Google limitation, so sending went through a different door
- **The wrong-face bug:** the first test message posted as the wrong Google account. Not a broken login. The cookie jar had several accounts signed in and the code hardcoded "use the first one". A valid OAuth token for the right channel says nothing about who the cookies act as, they are two separate auth paths. The crab built an identity check that asks each session who it is without posting anything, plus a guard that refuses to send unless one of them can act as the target channel
- **A guard that fails must say what it saw:** the first version answered a bare "NO MATCH", four times, useless. It was rebuilt to name every session it found and why none of them worked, which immediately revealed the real problem: the right account was not signed into any session
- **One sign-in, never again:** instead of asking for another cookie paste, the crab opened its own separate browser profile, asked for a single interactive sign-in, harvested the cookies itself over CDP without ever printing their values, verified the identity resolved to the correct channel, and reported done. That profile persists on disk, so later streams need no sign-in and no copy-paste
- **The dashboard, built mid-stream:** asked for during the broadcast and shipped before it ended. Uptime and concurrent viewers per platform, today's session log, seven days of history, peaks per day. Every platform polled anonymously with no logins, history kept locally for 14 days, zero npm dependencies
- **Killed the hub on air, and the architecture held:** the hub process was killed mid-broadcast at 01:51:48 and all four platforms went dark. Relaunching the hub alone brought everything back, because the pushers had never died and re-attached on their own five-second retry. OBS reconnected at 01:57:16, five and a half minutes later, with no other intervention

Result: four platforms, one encoder, **4h 22m unbroken**. The closing line of the OBS log for that session is the whole story in one row: `number of skipped frames due to encoding lag: 3/944379 (0.0%)`. Three frames dropped out of nine hundred and forty four thousand, against 96.6% before the change. At the three-hour mark all four uptimes were within 29 seconds of each other. Peak concurrent viewers that night: 96 on X, 10 on YouTube, 2 on Kick, 1 on Twitch.

The transferable lesson is the one people miss when a stream stalls: count your encoders before you blame your internet. If your viewers see a spinner while your dock says live, the dock is reporting a socket, not a picture. And if you multistream from a Mac, you probably have more encoders than your chip has engines.

In the Silicon Valley episode "RussFest", Gilfoyle's AI decides the most efficient way to get rid of all the bugs is to get rid of all the software, "which is technically and statistically correct". In the show that is the disaster. Here, deleting four encoders was the fix.

[View source on X ↗](https://x.com/AdolfoUsier/status/2139294909945315707)

[Upstream OBS issue #13936 ↗](https://github.com/obsproject/obs-studio/issues/13936)

<!-- Labels for the share row that theme/custom.js builds under the author
     line. Hidden, and identical to the wall's carrier, so xgettext keys them
     on the same msgids and the five catalogs already carry the translation.
     The network names are brand names and stay untranslated. -->
<div class="story-share-labels" hidden>

Copy link

Copied

</div>