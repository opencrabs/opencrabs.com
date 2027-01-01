// leptos_i18n 0.6.2: load_locales!/provide_i18n_context are deprecated in favor of
// build.rs codegen that is not published as a usable crate; these are the only
// file-based paths. Allowed until upstream ships the codegen crate.
#![allow(deprecated)]
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use serde::Deserialize;
use web_sys::window;

leptos_i18n::load_locales!();

use crate::i18n::{Locale, use_i18n};
use leptos_i18n::{t, t_string};

fn copy_inline(text: &'static str) {
    if let Some(w) = window() {
        let _ = w.navigator().clipboard().write_text(text);
    }
}

#[derive(Deserialize, Clone, Debug)]
struct GitHubRepo {
    stargazers_count: u32,
}

async fn fetch_star_count() -> Option<u32> {
    Request::get("https://api.github.com/repos/opencrabs/opencrabs")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .ok()?
        .json::<GitHubRepo>()
        .await
        .ok()
        .map(|r| r.stargazers_count)
}

/// The slice of the public stats snapshot the badge needs. The snapshot is
/// written by a timer on the host and served as static JSON, so this is a
/// read of an already aggregated file, never a call to the proxy.
#[derive(Deserialize, Clone, Debug, Default)]
struct StatsTotals {
    #[serde(default)]
    unique_ips: u64,
}

#[derive(Deserialize, Clone, Debug)]
struct StatsSnapshot {
    schema: u32,
    #[serde(default)]
    totals: StatsTotals,
}

/// Distinct callers of the inference endpoint, from the public snapshot.
///
/// None when the file is missing, unreadable, or older than schema 2, which
/// predates the caller counts. The badge hides on None instead of printing a
/// zero nobody measured.
async fn fetch_caller_count() -> Option<u64> {
    let snap = Request::get("/stats-data/public.json")
        .send()
        .await
        .ok()?
        .json::<StatsSnapshot>()
        .await
        .ok()?;
    if snap.schema < 2 || snap.totals.unique_ips == 0 {
        return None;
    }
    Some(snap.totals.unique_ips)
}

/// Drops the prerendered shell before the app mounts.
///
/// index.html carries a static copy of the page between the prerender markers
/// (scripts/prerender_landing.py writes it) so a crawler that never runs
/// JavaScript can read what the product is. `mount_to_body` appends to the
/// body, it does not clear it, so leaving the shell in place would paint the
/// whole page twice for every human.
fn remove_prerender_shell() {
    let shell = window()
        .and_then(|win| win.document())
        .and_then(|doc| doc.get_element_by_id("prerender-shell"));
    if let Some(shell) = shell {
        shell.remove();
    }
}

fn main() {
    remove_prerender_shell();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    // A language picked earlier, here or on a static page, is the one the
    // landing opens in. It goes in as the context's initial locale: the
    // context re-applies that value on the tick after mount, so a locale set
    // here once the context exists would be replaced by the browser language.
    let initial_locale = stored_locale().map(|locale| Signal::derive(move || locale));
    let i18n = leptos_i18n::context::init_i18n_subcontext::<Locale>(initial_locale);
    provide_context(i18n);

    listen_for_language_changes(i18n);
    sync_document_lang(i18n);

    let stars = LocalResource::new(fetch_star_count);
    let callers = LocalResource::new(fetch_caller_count);
    let counts = Signal::derive(move || chrome::Counts {
        stars: stars.get().flatten().unwrap_or(0),
        callers: callers.get().flatten().unwrap_or(0),
    });

    view! {
        <ChromeNav counts=counts />
        <Hero />
        <Workflow />
        <Features />
        <Integrations />
        <Testimonials />
        <QuickStart />
        <Closing />
        <ChromeFooter counts=counts />
    }
}

// ── Shared chrome ───────────────────────────────────────────────────────────
//
// The header and the footer are rendered by the `chrome` crate, the same one
// the download page and the stats dashboard use, so all of them are the same
// markup by construction. This app only supplies the translations and the two
// live numbers; the shape, the stylesheet and the behaviour are shared.

const LANG_OPTIONS: &[(&str, &str, &str)] = chrome::LANG_OPTIONS;

fn locale_code(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "en",
        Locale::pt_PT => "pt-PT",
        Locale::es => "es",
        Locale::fr => "fr",
        Locale::ru => "ru",
        Locale::id => "id",
    }
}

/// Writes the locale onto `<html lang>`. leptos_i18n only does that through
/// its directive, which this app does not use, so the attribute stayed "en"
/// under every language: screen readers got the wrong voice and no rule
/// could key on the language. The pt-PT and es headline sizes do.
fn set_document_lang(code: &str) {
    let html = window()
        .and_then(|win| win.document())
        .and_then(|doc| doc.document_element());
    if let Some(html) = html {
        let _ = html.set_attribute("lang", code);
    }
}

/// Keeps `<html lang>` on the context's locale: once before the first paint,
/// and again on every change.
fn sync_document_lang<S: leptos_i18n::Scope<Locale>>(i18n: leptos_i18n::I18nContext<Locale, S>) {
    set_document_lang(locale_code(i18n.get_locale_untracked()));
    Effect::new(move |_| set_document_lang(locale_code(i18n.get_locale())));
}

/// The language the visitor picked on any page of the site. The shared chrome
/// script saves it under `oc-lang`. The static pages have their copy in
/// English only, so they send the visitor to the landing, which reads it here.
fn stored_locale() -> Option<Locale> {
    let storage = window().and_then(|w| w.local_storage().ok().flatten())?;
    storage.get_item("oc-lang").ok().flatten()?.parse().ok()
}

/// The language picker lives in the shared script, which cannot reach into the
/// wasm app. It announces the choice on the window instead, and this is where
/// the app hears it.
fn listen_for_language_changes(i18n: leptos_i18n::I18nContext<Locale>) {
    let Some(win) = window() else { return };
    let handler = leptos::wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
        move |event: web_sys::Event| {
            let code = event
                .dyn_ref::<web_sys::CustomEvent>()
                .and_then(|custom| custom.detail().as_string());
            if let Some(locale) = code.and_then(|code| code.parse::<Locale>().ok()) {
                i18n.set_locale(locale);
            }
        },
    );
    let _ = win.add_event_listener_with_callback("oc-lang", handler.as_ref().unchecked_ref());
    handler.forget();
}

#[component]
fn ChromeNav(counts: Signal<chrome::Counts>) -> impl IntoView {
    let i18n = use_i18n();
    let markup = move || {
        let labels = chrome::NavLabels {
            docs: t_string!(i18n, nav_docs).to_string(),
            features: t_string!(i18n, nav_features).to_string(),
            integrations: t_string!(i18n, nav_integrations).to_string(),
            download: t_string!(i18n, nav_download).to_string(),
            github: t_string!(i18n, nav_github).to_string(),
            callers: t_string!(i18n, nav_callers).to_string(),
            features_href: "#features".to_string(),
            integrations_href: "#integrations".to_string(),
        };
        let picker = chrome::lang_switcher_compact(LANG_OPTIONS, locale_code(i18n.get_locale()));
        chrome::nav_html(&labels, &counts.get(), Some(&picker))
    };
    view! { <div class="chrome-nav-host" inner_html=markup></div> }
}

#[component]
fn ChromeFooter(counts: Signal<chrome::Counts>) -> impl IntoView {
    let i18n = use_i18n();
    let markup = move || {
        let current = counts.get();
        // The sentence carries a literal `{n}` marker instead of an i18n
        // interpolation, so the same string is both what the page shows now
        // and the template the shared script fills on a page that does not
        // know the count yet.
        let star_template = t_string!(i18n, footer_stars).to_string();
        let star_cta = if current.stars > 0 {
            star_template.replace("{n}", &chrome::thousands(u64::from(current.stars)))
        } else {
            t_string!(i18n, footer_star_zero).to_string()
        };
        let labels = chrome::FooterLabels {
            docs: t_string!(i18n, footer_docs).to_string(),
            stories: t_string!(i18n, footer_stories).to_string(),
            github: t_string!(i18n, footer_github).to_string(),
            changelog: t_string!(i18n, footer_changelog).to_string(),
            stats: t_string!(i18n, footer_stats).to_string(),
            community: t_string!(i18n, footer_community).to_string(),
            telegram: t_string!(i18n, footer_telegram).to_string(),
            discord: t_string!(i18n, footer_discord).to_string(),
            sponsor: t_string!(i18n, footer_sponsor).to_string(),
            coffee: t_string!(i18n, footer_coffee).to_string(),
            license: t_string!(i18n, footer_license).to_string(),
            download: t_string!(i18n, footer_download).to_string(),
            star_cta,
            star_cta_template: star_template,
            callers: t_string!(i18n, nav_callers).to_string(),
            built_by: t_string!(i18n, footer_built_by).to_string(),
            and_community: t_string!(i18n, footer_and_community).to_string(),
            pitch: t_string!(i18n, footer_pitch).to_string(),
            column_product: t_string!(i18n, footer_column_product).to_string(),
            column_resources: t_string!(i18n, footer_column_resources).to_string(),
        };
        chrome::footer_html(&labels, &current)
    };
    view! { <div class="chrome-footer-host" inner_html=markup></div> }
}

// ── Product-led landing ─────────────────────────────────────────────────────

// The Copy buttons hand out the whole command. The box shows it in two
// pieces: the pipe and "bash" stay together, so a wrapped line never ends
// in a bare "|".
const INSTALL_COMMAND: &str = "curl -fsSL https://opencrabs.com/install.sh | bash";
const INSTALL_HEAD: &str = "curl -fsSL https://opencrabs.com/install.sh";
const INSTALL_TAIL: &str = "| bash";

#[component]
fn InstallCommand() -> impl IntoView {
    let i18n = use_i18n();
    let (copied, set_copied) = signal(false);

    view! {
        <div class="install-command">
            <code><span class="install-prompt" aria-hidden="true">"$"</span>{INSTALL_HEAD}{" "}<span class="install-tail">{INSTALL_TAIL}</span></code>
            <button
                type="button"
                class="install-copy"
                on:click=move |_| {
                    copy_inline(INSTALL_COMMAND);
                    set_copied.set(true);
                }
                aria-label=move || t_string!(i18n, copy_install_aria).to_string()
            >
                {move || if copied.get() {
                    t_string!(i18n, copy_installed).to_string()
                } else {
                    t_string!(i18n, copy_install).to_string()
                }}
            </button>
        </div>
    }
}

#[component]
fn Hero() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section class="hero hero-product">
            <div class="container hero-layout">
                <div class="hero-copy">
                    <p class="hero-kicker">
                        <img src="public/opencrabs-logo.png" alt="" />
                        <span>{move || t!(i18n, hero_kicker)}</span>
                    </p>
                    <h1>
                        <span>{move || t!(i18n, hero_title)}</span>
                        <span class="hero-title-accent">{move || t!(i18n, hero_title_accent)}</span>
                    </h1>
                    <p class="hero-description">{move || t!(i18n, hero_description)}</p>
                    <div class="hero-cta">
                        <a href="/download/" class="btn-primary">{move || t!(i18n, cta_get_started)}</a>
                        <a href="#workflow" class="btn-secondary">{move || t!(i18n, cta_workflow)}</a>
                    </div>
                    <InstallCommand />
                    <p class="hero-note">{move || t!(i18n, hero_note)}</p>
                </div>

                <figure class="hero-product-shot">
                    <div class="product-window">
                        <div class="product-window-bar">
                            <span class="window-dots" aria-hidden="true"><i></i><i></i><i></i></span>
                            <span class="product-window-title">"OpenCrabs / agent session"</span>
                            <span class="product-local">{move || t!(i18n, product_local)}</span>
                        </div>
                        <img
                            src="public/opencrabs-agent-at-work.png"
                            alt=move || t_string!(i18n, hero_product_alt).to_string()
                            width="1600"
                            height="801"
                        />
                    </div>
                    <figcaption>
                        <span>{move || t!(i18n, hero_product_label)}</span>
                        <p>{move || t!(i18n, hero_product_caption)}</p>
                    </figcaption>
                </figure>
            </div>
        </section>
    }
}

#[component]
fn Workflow() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section id="workflow" class="workflow">
            <div class="container">
                <header class="section-heading">
                    <p class="section-kicker">{move || t!(i18n, workflow_kicker)}</p>
                    <h2>{move || t!(i18n, workflow_title)}</h2>
                    <p>{move || t!(i18n, workflow_lead)}</p>
                </header>
                <div class="workflow-steps">
                    <article class="workflow-step">
                        <span class="step-number">"01"</span>
                        <h3>{move || t!(i18n, workflow_ask_title)}</h3>
                        <p>{move || t!(i18n, workflow_ask_body)}</p>
                    </article>
                    <article class="workflow-step">
                        <span class="step-number">"02"</span>
                        <h3>{move || t!(i18n, workflow_work_title)}</h3>
                        <p>{move || t!(i18n, workflow_work_body)}</p>
                    </article>
                    <article class="workflow-step">
                        <span class="step-number">"03"</span>
                        <h3>{move || t!(i18n, workflow_approve_title)}</h3>
                        <p>{move || t!(i18n, workflow_approve_body)}</p>
                    </article>
                    <article class="workflow-step">
                        <span class="step-number">"04"</span>
                        <h3>{move || t!(i18n, workflow_continue_title)}</h3>
                        <p>{move || t!(i18n, workflow_continue_body)}</p>
                    </article>
                </div>
            </div>
        </section>
    }
}

// ── Quick Start ─────────────────────────────────────────────────────────────

#[component]
fn QuickStart() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section id="quickstart" class="quickstart">
            <div class="container quickstart-layout">
                <div class="quickstart-copy">
                    <p class="section-kicker">{move || t!(i18n, install_kicker)}</p>
                    <h2>{move || t!(i18n, install_title)}</h2>
                    <p>{move || t!(i18n, install_body)}</p>
                </div>
                <div class="quickstart-action">
                    <InstallCommand />
                    <p class="quickstart-platform">{move || t!(i18n, qs_platform)}</p>
                    <div class="quickstart-links">
                        <a href="/download/" class="btn-primary">{move || t!(i18n, cta_get_started)}</a>
                        <a href="https://docs.opencrabs.com/getting-started/installation.html" target="_blank" rel="noopener" class="text-link">
                            {move || t!(i18n, install_options)}<span aria-hidden="true">" ↗"</span>
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}

// ── Features ────────────────────────────────────────────────────────────────

#[component]
fn Features() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section id="features" class="capabilities">
            <div class="container">
                <header class="section-heading section-heading-wide">
                    <p class="section-kicker">{move || t!(i18n, capabilities_kicker)}</p>
                    <h2>{move || t!(i18n, capabilities_title)}</h2>
                    <p>{move || t!(i18n, capabilities_lead)}</p>
                </header>

                <article class="capability-story">
                    <div class="capability-copy">
                        <span class="capability-number">"01"</span>
                        <h3>{move || t!(i18n, capability_surfaces_title)}</h3>
                        <p>{move || t!(i18n, capability_surfaces_body)}</p>
                    </div>
                    <div class="surface-map" aria-label=move || t_string!(i18n, surfaces_map_label).to_string()>
                        <span>"TERMINAL"</span>
                        <span>"DESKTOP"</span>
                        <span>"CHAT"</span>
                        <small>{move || t!(i18n, surfaces_map_note)}</small>
                    </div>
                </article>

                <article class="capability-story capability-reverse">
                    <figure class="capability-screenshot">
                        <img
                            src="public/opencrabs-sessions.png"
                            alt=move || t_string!(i18n, capability_sessions_alt).to_string()
                            width="1400"
                            height="684"
                            loading="lazy"
                        />
                        <figcaption>{move || t!(i18n, capability_sessions_caption)}</figcaption>
                    </figure>
                    <div class="capability-copy">
                        <span class="capability-number">"02"</span>
                        <h3>{move || t!(i18n, capability_work_title)}</h3>
                        <p>{move || t!(i18n, capability_work_body)}</p>
                    </div>
                </article>

                <article class="capability-story capability-control">
                    <div class="capability-copy">
                        <span class="capability-number">"03"</span>
                        <h3>{move || t!(i18n, capability_control_title)}</h3>
                        <p>{move || t!(i18n, capability_control_body)}</p>
                    </div>
                    <div class="control-list">
                        <div>
                            <span>{move || t!(i18n, control_local_label)}</span>
                            <strong>{move || t!(i18n, control_local_value)}</strong>
                        </div>
                        <div>
                            <span>{move || t!(i18n, control_provider_label)}</span>
                            <strong>{move || t!(i18n, control_provider_value)}</strong>
                        </div>
                        <div>
                            <span>{move || t!(i18n, control_approval_label)}</span>
                            <strong>{move || t!(i18n, control_approval_value)}</strong>
                        </div>
                    </div>
                </article>
            </div>
        </section>
    }
}

// ── Integrations ────────────────────────────────────────────────────────────

#[component]
fn Integrations() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section id="integrations" class="integrations">
            <div class="container integrations-layout">
                <header class="section-heading">
                    <p class="section-kicker">{move || t!(i18n, integrations_kicker)}</p>
                    <h2>{move || t!(i18n, integrations_title)}</h2>
                    <p>{move || t!(i18n, integrations_lead)}</p>
                    <a href="https://docs.opencrabs.com/channels/overview.html" target="_blank" rel="noopener" class="text-link">
                        {move || t!(i18n, view_integrations)}<span aria-hidden="true">" ↗"</span>
                    </a>
                </header>
                <div class="integration-index">
                    <div class="integration-group">
                        <h3>{move || t!(i18n, integration_channels)}</h3>
                        <p>"Telegram · Discord · Slack · WhatsApp · Trello"</p>
                    </div>
                    <div class="integration-group">
                        <h3>{move || t!(i18n, integration_models)}</h3>
                        <p>"Anthropic · OpenAI · Gemini · OpenRouter · GitHub Copilot · Xiaomi MiMo · z.ai GLM · Ollama · LM Studio · MiniMax · Claude CLI · OpenCode CLI · Codex CLI"</p>
                    </div>
                    <div class="integration-group">
                        <h3>{move || t!(i18n, integration_tools)}</h3>
                        <p>"GitHub CLI · Gmail · Calendar · Twitter/X · Instagram · LinkedIn · Brave Search · Local STT/TTS · Docker · Browser (CDP)"</p>
                    </div>
                </div>
            </div>
        </section>
    }
}

// ── Testimonials ────────────────────────────────────────────────────────────

#[component]
fn Testimonials() -> impl IntoView {
    let i18n = use_i18n();
    // Quotes stay verbatim and linked to their source in every locale.
    let quotes = [
        (
            "I've been an openclaw user since launch (still am), but opencrabs definitely feels polished, lightweight, and stable. It treats Telegram as a first-class channel: TG support means I am using my agent on every device I have.",
            "@arfonzo",
            "https://x.com/arfonzo/status/2094934506796916828",
        ),
        (
            "I tested OpenCrabs with OpenRouter and a random Nvidia free model, and right off the bat I like it more than the alternatives. Setup was a lot easier.",
            "@mariodian",
            "https://x.com/mariodian/status/2031545206559170847",
        ),
        (
            "Outperforms Hermes because it's in Rust and very tight use case wise. Reminds me of what I hoped OpenClaw would be.",
            "@5fakb48",
            "https://x.com/5fakb48/status/2069564004104561125",
        ),
    ];

    view! {
        <section id="testimonials" class="testimonials proof">
            <div class="container">
                <header class="section-heading proof-heading">
                    <div>
                        <p class="section-kicker">{move || t!(i18n, proof_kicker)}</p>
                        <h2>{move || t!(i18n, sec_testimonials)}</h2>
                    </div>
                    <a href="https://docs.opencrabs.com/user-stories.html" target="_blank" rel="noopener" class="text-link">
                        {move || t!(i18n, stories_cta)}<span aria-hidden="true">" ↗"</span>
                    </a>
                </header>
                <div class="testimonials-grid">
                    {quotes.into_iter().map(|(quote, author, link)| view! {
                        <blockquote class="testimonial-card">
                            <p>"“"{quote}"”"</p>
                            <footer>
                                <a class="testimonial-author" href=link target="_blank" rel="noopener">{author}</a>
                            </footer>
                        </blockquote>
                    }).collect::<Vec<_>>()}
                </div>
            </div>
        </section>
    }
}

// ── Community ───────────────────────────────────────────────────────────────

#[component]
fn Closing() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <section id="community" class="closing">
            <div class="container closing-layout">
                <div class="closing-copy">
                    <p class="section-kicker">{move || t!(i18n, sec_community)}</p>
                    <h2>{move || t!(i18n, closing_title)}</h2>
                    <p>{move || t!(i18n, closing_body)}</p>
                </div>
                <div class="closing-actions">
                    <a href="/download/" class="btn-primary">{move || t!(i18n, cta_get_started)}</a>
                    <nav class="closing-links" aria-label=move || t_string!(i18n, sec_community).to_string()>
                        <a href="https://github.com/opencrabs/opencrabs" target="_blank" rel="noopener">{move || t!(i18n, footer_github)}</a>
                        <a href="https://docs.opencrabs.com" target="_blank" rel="noopener">{move || t!(i18n, footer_docs)}</a>
                        <a href="https://t.me/opencrabs" target="_blank" rel="noopener">{move || t!(i18n, footer_telegram)}</a>
                        <a href="https://discord.gg/dJwCRawb6h" target="_blank" rel="noopener">{move || t!(i18n, footer_discord)}</a>
                    </nav>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod landing_tests;

#[cfg(test)]
mod tests {
    use chrome::{Counts, FOOTER_START, FooterLabels, NAV_START, NavLabels, inject_page};

    /// The one stylesheet that styles the header and the footer. Every page
    /// loads it, so every rule about the chrome is pinned here and nowhere
    /// else.
    const CHROME_CSS: &str = include_str!("../chrome/chrome.css");

    /// The behaviour: the menu, the footer community popover, the language
    /// picker and both live counters. Also the only script the chrome needs.
    const CHROME_JS: &str = include_str!("../chrome/chrome.js");

    /// The markup itself, for the two wasm pages that call the builders.
    const CHROME_LIB: &str = include_str!("../chrome/src/lib.rs");

    /// Every page on the site. The two static ones are stamped by
    /// `chrome-static`; the two Leptos ones call the builders directly. All
    /// four have to end up with the same header and the same footer.
    const PAGES: [(&str, &str); 4] = [
        ("landing", include_str!("../index.html")),
        ("stats", include_str!("../stats/index.html")),
        ("download", include_str!("root-files/download/index.html")),
        ("404", include_str!("root-files/404.html")),
    ];

    /// The declarations of the first rule whose selector starts a line with
    /// `selector`, up to its closing brace.
    fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
        let at = css
            .find(selector)
            .unwrap_or_else(|| panic!("no {selector} rule"));
        let block = &css[at..];
        &block[..block.find('}').expect("rule end")]
    }

    /// Every `@media (max-width: Npx)` block, as (width, block text).
    fn media_blocks(css: &str) -> Vec<(u32, String)> {
        let mut out = Vec::new();
        let mut rest = css;
        while let Some(at) = rest.find("@media (max-width: ") {
            let after = &rest[at + "@media (max-width: ".len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            let width: u32 = digits.parse().expect("media width");
            let open = rest[at..].find('{').expect("media block opens");
            let mut depth = 0usize;
            let mut end = rest.len();
            for (idx, ch) in rest[at + open..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = at + open + idx;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            out.push((width, rest[at..end].to_string()));
            rest = &rest[end..];
        }
        out
    }

    // The desktop switcher contains Features, Integrations and Docs. Download
    // is an action, not a fourth section. Only the 1100px block may collapse
    // the switcher; the narrower desktop tuning and reduced-motion rules do
    // not own any row-to-panel geometry.
    #[test]
    fn nav_row_is_visible_on_desktop() {
        let links = rule(CHROME_CSS, ".nav-links {");
        assert!(links.contains("display: flex"));
        assert!(links.contains("justify-self: center"));
        assert!(links.contains("border: 1px solid var(--border)"));

        let toggle = rule(CHROME_CSS, ".nav-toggle {");
        assert!(toggle.contains("display: none"));

        let panel_only = rule(CHROME_CSS, ".nav-links li.nav-panel-only {");
        assert!(panel_only.contains("display: none"));
        assert!(panel_only.matches('.').count() >= 2);

        let collapse_blocks: Vec<(u32, String)> = media_blocks(CHROME_CSS)
            .into_iter()
            .filter(|(_, block)| block.contains(".nav-links {") || block.contains(".nav-toggle {"))
            .collect();
        assert_eq!(collapse_blocks.len(), 1);
        let (width, block) = &collapse_blocks[0];
        assert_eq!(*width, 1100);
        assert!(block.contains(".nav-toggle {") && block.contains("display: flex"));
        assert!(block.contains(".nav-actions .nav-desktop {") && block.contains("display: none"));
    }

    // Mobile uses a full-width menu, not the retired floating pill panel.
    #[test]
    fn nav_panel_is_a_full_width_mobile_menu() {
        let links = rule(CHROME_CSS, ".nav-links {");
        assert!(!links.contains("position: absolute"));

        let (width, block) = media_blocks(CHROME_CSS)
            .into_iter()
            .find(|(_, b)| b.contains(".nav-links {"))
            .expect("the collapse block restyles .nav-links");
        assert_eq!(width, 1100);

        for needle in [
            "display: none",
            "position: absolute",
            "top: 100%",
            "right: 0",
            "left: 0",
            "width: 100%",
            "max-width: none",
            "max-height: calc(100dvh - 76px)",
            "flex-direction: column",
            "border-radius: 0",
        ] {
            assert!(block.contains(needle), "the panel is missing {needle}");
        }
        assert!(block.contains(".nav-links.open"));
        assert!(block.contains(".nav-links li.nav-panel-only {"));
        assert!(block.contains(".nav-links .nav-panel-download {"));
        assert!(block.contains(".nav-links .nav-callers[hidden] {"));
    }

    #[test]
    fn nav_uses_distinct_brand_switcher_and_action_zones() {
        let container = rule(CHROME_CSS, ".site-nav .container {");
        assert!(container.contains("max-width: 1100px"));
        assert!(container.contains("grid-template-columns: auto minmax(0, 1fr) auto"));
        assert!(CHROME_LIB.contains("<nav class=\"site-nav\">"));
        assert!(!CHROME_CSS.contains("\nnav {"));
        assert!(CHROME_LIB.contains("class=\"container nav-shell\""));
        assert!(CHROME_LIB.contains("data-chrome-section=\"features\""));
        assert!(CHROME_LIB.contains("data-chrome-section=\"integrations\""));
    }

    // The header, the sections and the footer sit on one column. The bar was
    // capped at 1280px with 32px sides while the page and the footer were
    // capped at 1100px with 28px, so it stood 86px outside both edges of
    // everything under it. The three containers are pinned to one pair of
    // values, and no breakpoint moves the bar's edge on its own.
    #[test]
    fn nav_footer_and_page_share_one_column() {
        const PAGE_CSS: &str = include_str!("../style.css");
        for (name, container) in [
            ("nav", rule(CHROME_CSS, ".site-nav .container {")),
            ("footer", rule(CHROME_CSS, "footer > .container {")),
            ("page", rule(PAGE_CSS, ".container {")),
        ] {
            assert!(
                container.contains("max-width: 1100px"),
                "{name} container is not capped at the page width"
            );
            assert!(
                container.contains("padding: 0 28px"),
                "{name} container does not sit 28px from the column edge"
            );
        }

        // Between the menu breakpoint and the old 1280px cap the bar only
        // tightens its gaps. A slimmer side padding there slid its content
        // 4px off the column the page below it was on.
        let compact = media_blocks(CHROME_CSS)
            .into_iter()
            .find(|(width, block)| *width == 1279 && block.contains(".site-nav .container {"))
            .map(|(_, block)| block)
            .expect("the narrower desktop block restyles the nav container");
        assert!(
            !rule(&compact, ".site-nav .container {").contains("padding"),
            "a side padding in the 1279px block moves the bar off the page column"
        );
    }

    // Below 1100px the bar is the menu button row, and it stays on the page
    // column there too. It dropped to 20px at 1100px and to 16px at 360px
    // on its own, while the page and the footer kept 28px until 560px: the
    // brand sat 8px outside the hero and the footer edges, 4px on a small
    // phone. The bar narrows at the page's own 560px breakpoint, to the same
    // value, and nowhere else.
    #[test]
    fn nav_side_padding_narrows_where_the_page_narrows() {
        const SECTION_CSS: &str = include_str!("../sections.css");

        fn side_padding(rule: &str) -> Option<u32> {
            let at = rule.find("padding: 0 ")?;
            let digits: String = rule[at + "padding: 0 ".len()..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            digits.parse().ok()
        }

        let footer_narrow = media_blocks(CHROME_CSS)
            .into_iter()
            .find(|(width, block)| *width == 560 && block.contains("footer > .container {"))
            .map(|(_, block)| block)
            .expect("the 560px block narrows the footer container");
        let footer_padding = side_padding(rule(&footer_narrow, "footer > .container {"))
            .expect("the narrow footer rule sets a side padding");
        let page_narrow = media_blocks(SECTION_CSS)
            .into_iter()
            .find(|(width, block)| *width == 560 && block.contains("\n    .container {"))
            .map(|(_, block)| block)
            .expect("the 560px block narrows the page container");
        let page_padding = side_padding(rule(&page_narrow, "\n    .container {"))
            .expect("the narrow page rule sets a side padding");

        let mut narrow_bars = 0;
        for (width, block) in media_blocks(CHROME_CSS) {
            let Some(at) = block.find(".site-nav .container {") else {
                continue;
            };
            let Some(padding) = side_padding(rule(&block[at..], ".site-nav .container {")) else {
                continue;
            };
            narrow_bars += 1;
            assert_eq!(width, 560, "the bar sets its own side padding at {width}px");
            assert_eq!(
                padding, footer_padding,
                "the bar and the footer narrow by different amounts"
            );
            assert_eq!(
                padding, page_padding,
                "the bar and the page narrow by different amounts"
            );
        }
        assert!(
            narrow_bars > 0,
            "the bar never narrows: at 560px it sits outside the page column"
        );
    }

    #[test]
    fn nav_labels_stay_short_instead_of_recycling_section_headlines() {
        // The switcher sits between the brand and the utilities, so a section
        // headline such as "Works With Everything" stretches the pill and
        // squeezes both neighbours. It needs its own short key.
        let source = include_str!("main.rs");
        assert!(source.contains("integrations: t_string!(i18n, nav_integrations)"));
        for (locale, json) in [
            ("en", include_str!("../locales/en.json")),
            ("pt-PT", include_str!("../locales/pt-PT.json")),
            ("es", include_str!("../locales/es.json")),
            ("fr", include_str!("../locales/fr.json")),
            ("ru", include_str!("../locales/ru.json")),
            ("id", include_str!("../locales/id.json")),
        ] {
            let value: serde_json::Value = serde_json::from_str(json).expect("valid locale JSON");
            assert!(
                value.get("sec_integrations").is_none(),
                "{locale}: the retired section headline key is still present"
            );
            for key in ["nav_features", "nav_integrations", "nav_docs"] {
                let label = value[key]
                    .as_str()
                    .unwrap_or_else(|| panic!("{locale}: missing {key}"));
                assert!(
                    label.chars().count() <= 16,
                    "{locale}: {key} is a headline, not a nav label: {label}"
                );
            }
        }
    }

    #[test]
    fn desktop_nav_is_taller_and_mobile_stays_compact() {
        let nav = rule(CHROME_CSS, ".site-nav {");
        for needle in [
            "box-sizing: border-box",
            "height: 104px",
            "padding: 0",
            "--accent: #d76414",
            "--cyan: #5fbfbf",
        ] {
            assert!(nav.contains(needle), "the desktop bar is missing {needle}");
        }
        assert!(rule(CHROME_CSS, ".site-nav .container {").contains("height: 100%"));
        assert!(rule(CHROME_CSS, ".nav-links a {").contains("min-height: 40px"));
        assert!(rule(CHROME_CSS, ".nav-download {").contains("min-height: 46px"));

        let (width, block) = media_blocks(CHROME_CSS)
            .into_iter()
            .find(|(width, block)| *width == 1100 && block.contains(".site-nav {"))
            .expect("the compact header shares the menu breakpoint");
        assert_eq!(width, 1100);
        assert!(block.contains("height: 76px"));
    }

    #[test]
    fn navigation_has_scroll_and_current_page_states() {
        for needle in [
            "data-chrome-section",
            "aria-current\", \"location",
            "aria-current\", \"page",
            "window.addEventListener(\"scroll\"",
            "window.addEventListener(\"oc-lang\"",
        ] {
            assert!(CHROME_JS.contains(needle), "chrome.js is missing {needle}");
        }
        let active = rule(CHROME_CSS, ".nav-links .nav-row a.active {");
        assert!(active.contains("border-color: var(--cyan)"));
        assert!(active.contains("color: var(--cyan)"));
        assert!(CHROME_CSS.contains(".nav-download.active"));
    }

    /// The version on the chrome URLs: ten hex digits of SHA-256 over
    /// `chrome.css` then `chrome.js`, the digest `scripts/stamp_chrome.py`
    /// writes onto every reference. Change one, change both.
    fn chrome_version() -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest([CHROME_CSS.as_bytes(), CHROME_JS.as_bytes()].concat());
        let mut version = String::with_capacity(10);
        for byte in digest.iter().take(5) {
            version.push_str(&format!("{byte:02x}"));
        }
        version
    }

    // Every page loads the same two files, at the version their content is.
    // A page that links its own copy of the chrome is exactly the drift this
    // module exists to stop, so the link and the script are pinned on all
    // five. The URLs are fixed, and the stamp is what makes them new: the
    // revamp shipped without one, so a browser could render the new pages
    // with the `chrome.css` it had cached from the old ones.
    #[test]
    fn every_page_loads_the_shared_chrome() {
        let version = chrome_version();
        let sheet = format!("href=\"/chrome.css?v={version}\"");
        let script = format!("src=\"/chrome.js?v={version}\"");
        let mut pages: Vec<(&str, &str)> = PAGES.to_vec();
        pages.push((
            "prerelease",
            include_str!("../scripts/upload-prerelease.sh"),
        ));
        for (name, page) in &pages {
            let fix = "run: python3 scripts/stamp_chrome.py";
            assert!(
                page.contains(&sheet),
                "{name}: does not load /chrome.css at {version}, {fix}"
            );
            assert!(
                page.contains(&script),
                "{name}: does not load /chrome.js at {version}, {fix}"
            );
        }
        // The bare URL is the copy a browser cached before the stamp existed.
        // No page may fall back to it.
        for (name, page) in &pages {
            assert!(
                !page.contains("href=\"/chrome.css\""),
                "{name}: loads /chrome.css without its version stamp"
            );
            assert!(
                !page.contains("src=\"/chrome.js\""),
                "{name}: loads /chrome.js without its version stamp"
            );
        }
    }

    // The static pages carry generated markup, so they can go stale. This
    // re-runs the generator in memory: if a checked-in page differs by a byte,
    // someone edited the header and forgot `chrome-static --write`.
    #[test]
    fn static_pages_carry_the_generated_chrome() {
        // The generator ships the compact picker on static pages (the control
        // persists the choice and hands over to the landing), so this pin has
        // to render with exactly what chrome_static writes, or the byte
        // compare fails by construction.
        let picker = chrome::lang_switcher_compact(chrome::LANG_OPTIONS, "en");
        let nav = chrome::nav_html(&NavLabels::english(), &Counts::default(), Some(&picker));
        let footer = chrome::footer_html(&FooterLabels::english(), &Counts::default());

        for (name, page) in [("download", PAGES[2].1), ("404", PAGES[3].1)] {
            assert!(
                page.contains(NAV_START) && page.contains(FOOTER_START),
                "{name}: carries no chrome markers, so nothing can regenerate it"
            );
            let rendered =
                inject_page(page, &nav, &footer).unwrap_or_else(|err| panic!("{name}: {err}"));
            assert_eq!(
                rendered, page,
                "{name}: the checked-in header or footer is stale, run \
                 `cargo run -p chrome --bin chrome-static -- --write src/root-files`"
            );
        }
    }

    // One stylesheet owns the chrome. The page sheets used to repeat it: the
    // download page had its own copy of every nav and footer rule, and the
    // landing carried the whole thing twice. Anything chrome-shaped found in a
    // page sheet is that copy growing back.
    #[test]
    fn page_sheets_do_not_duplicate_the_chrome() {
        let page_sheets = [
            ("landing style.css", include_str!("../style.css")),
            ("landing sections.css", include_str!("../sections.css")),
            ("stats.css", include_str!("../stats/stats.css")),
            (
                "download inline CSS",
                include_str!("root-files/download/index.html"),
            ),
        ];
        let chrome_selectors = [
            "\nnav {",
            "\nnav .container {",
            "\n.nav-links",
            "\n.nav-toggle",
            "\n.nav-logo",
            "\n.nav-actions",
            "\n.footer-",
            "@media (max-width: 1200px)",
        ];
        for (name, css) in page_sheets {
            for needle in chrome_selectors {
                assert!(
                    !css.contains(needle),
                    "{name}: still styles {needle}, which belongs to chrome.css"
                );
            }
        }
    }

    // The shared chrome speaks the desktop/TUI brand pair: orange for the one
    // action it asks for, cyan for everything that moves. The old yellow star
    // is gone from both ends of the page.
    #[test]
    fn chrome_speaks_the_brand_pair() {
        assert!(
            !CHROME_CSS.contains("#f0c040"),
            "the chrome still paints something with the old yellow"
        );
        for needle in [
            "--accent: #d76414;",
            "--accent-soft: #fc7c20;",
            "--cyan: #5fbfbf;",
            ".footer-brand-mark",
            ".footer-star-cta",
        ] {
            assert!(
                CHROME_CSS.contains(needle),
                "the chrome is missing {needle}"
            );
        }
    }

    // The fixed header is 104px on desktop and 76px at the 1100px compact
    // breakpoint. The base padding must clear the desktop bar, while every
    // override must at least clear the compact one.
    #[test]
    fn pages_clear_the_fixed_header() {
        const DESKTOP_HEADER_H: u32 = 104;
        const COMPACT_HEADER_H: u32 = 76;
        let stats_css = include_str!("../stats/stats.css");
        let download = include_str!("root-files/download/index.html");
        let not_found = include_str!("root-files/404.html");

        for (name, css, selector) in [
            ("stats", stats_css, ".stats-wrap {"),
            ("download", download, "body {"),
            ("404", not_found, "body {"),
        ] {
            let mut tops = Vec::new();
            for (idx, _) in css.match_indices(selector) {
                let block = &css[idx..];
                let block = &block[..block.find('}').expect("rule end")];
                let pad_at = match block.find("padding") {
                    Some(v) => v,
                    None => continue,
                };
                let value = &block[pad_at..];
                let digits: String = value
                    .chars()
                    .skip_while(|c| !c.is_ascii_digit())
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                let top: u32 = digits
                    .parse()
                    .unwrap_or_else(|_| panic!("{name}: unreadable padding {value:?}"));
                tops.push(top);
            }
            let desktop = *tops
                .first()
                .unwrap_or_else(|| panic!("{name}: no {selector} rule sets a padding"));
            assert!(
                desktop >= DESKTOP_HEADER_H,
                "{name}: the base {selector} rule starts {desktop}px down, under the {DESKTOP_HEADER_H}px desktop header"
            );
            let smallest = *tops.iter().min().expect("at least one padding");
            assert!(
                smallest >= COMPACT_HEADER_H,
                "{name}: a {selector} override starts {smallest}px down, under the {COMPACT_HEADER_H}px compact header"
            );
        }
    }

    // /download/ pads the body on each side and centres its children, so the
    // footer came out 20px in from the screen edge and its text sat 20px off
    // the nav's column (48px against 28px at 1101px). It stretches back out
    // through that padding. Width has to be auto: the shared rule's 100% is
    // the padded width, and negative margins alone only re-centre it.
    #[test]
    fn download_footer_spans_the_full_width() {
        let download = include_str!("root-files/download/index.html");
        let body = rule(download, "body {");
        assert!(
            body.contains("--page-side: 20px;")
                && body.contains("padding: 128px var(--page-side) 48px;"),
            "the body pads both sides by one named value: {body}"
        );
        let footer = rule(download, "body > footer {");
        for declaration in [
            "align-self: stretch;",
            "width: auto;",
            "margin: 0 calc(-1 * var(--page-side));",
        ] {
            assert!(
                footer.contains(declaration),
                "the footer needs {declaration}: {footer}"
            );
        }
    }

    // The socials live in the panel, not on the desktop bar: the owner retired
    // the Telegram and Discord icons from the row, so they must sit inside a
    // panel-only list item. The 380px patch block of the old design is gone
    // with them, and the compact picker is the width guard that replaced it.
    #[test]
    fn socials_live_in_the_footer_only() {
        // Telegram/Discord must NOT appear in the nav markup (bar or panel).
        // Check for the class attribute pattern, not the bare word (which
        // also appears in the chrome crate's own test assertion).
        assert!(
            !CHROME_LIB.contains("class=\"nav-social"),
            "socials must not appear in the nav markup"
        );
        // They DO appear in the footer.
        assert!(
            CHROME_LIB.contains("telegram"),
            "telegram should be in the footer"
        );

        let widths: Vec<u32> = media_blocks(CHROME_CSS)
            .into_iter()
            .map(|(w, _)| w)
            .collect();
        assert!(
            !widths.contains(&380),
            "the 380px patch block is retired; width guards are the compact picker and the 1100px collapse now"
        );
        let compact = rule(CHROME_CSS, ".lang-switcher-compact {");
        assert!(
            compact.contains("width: 66px") && compact.contains("max-width: 66px"),
            "the compact picker is capped at 66px so six locales can never widen the bar"
        );
    }

    // The public stats page is reachable from the site chrome, and the caller
    // count rides in the nav and in the footer. Both are easy to lose in a
    // redesign, so pin the link and the badge in the module every page uses.
    #[test]
    fn stats_links_and_caller_badge() {
        // The assertions below read files that contain the same strings, so the
        // needles are built at runtime. Written as literals they would match
        // themselves and pass even after the markup was deleted.
        let stats_link = format!("href=\"{}\"", "/stats/");
        let nav_badge = format!("class=\"{}\"", "nav-callers");
        let footer_badge = format!("class=\"{}\"", "footer-callers");

        assert!(
            CHROME_LIB.contains(&stats_link),
            "the footer must link to /stats/"
        );
        assert!(
            CHROME_LIB.contains(&nav_badge),
            "the nav must render the caller badge"
        );
        assert!(
            CHROME_LIB.contains(&footer_badge),
            "the footer repeats the badge beside the star button"
        );

        // The pill styling has to exist or the badge renders as bare text.
        for selector in [
            ".nav-callers {",
            ".nav-callers::before",
            ".footer-callers {",
        ] {
            assert!(
                CHROME_CSS.contains(selector),
                "chrome.css is missing {selector}"
            );
        }

        // Both numbers are filled in by the shared script, from the public
        // snapshot and from GitHub. No page fetches them itself any more.
        assert!(
            CHROME_JS.contains("/stats-data/public.json"),
            "chrome.js must read the public snapshot for the caller pill"
        );
        // The script builds the star URL from its own REPO constant, so pin
        // both halves rather than the joined string it never contains.
        assert!(
            CHROME_JS.contains("api.github.com/repos/")
                && CHROME_JS.contains("opencrabs/opencrabs"),
            "chrome.js must read the star count from GitHub"
        );
    }
}
