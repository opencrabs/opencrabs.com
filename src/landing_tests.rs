use std::collections::BTreeSet;

const SOURCE: &str = include_str!("main.rs");
const BASE_CSS: &str = include_str!("../style.css");
const SECTION_CSS: &str = include_str!("../sections.css");

fn landing_source() -> &'static str {
    SOURCE
        .split("#[cfg(test)]")
        .next()
        .expect("landing source precedes the test modules")
}

fn between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let tail = source
        .split_once(start)
        .unwrap_or_else(|| panic!("missing component start {start}"))
        .1;
    tail.split_once(end)
        .unwrap_or_else(|| panic!("missing component end {end}"))
        .0
}

#[test]
fn landing_sections_keep_the_product_story_order() {
    let source = landing_source();
    let app = between(source, "fn App() -> impl IntoView {", "// ── Shared chrome");
    let sections = [
        "<Hero />",
        "<Workflow />",
        "<Features />",
        "<Integrations />",
        "<Testimonials />",
        "<QuickStart />",
        "<Closing />",
    ];
    let positions: Vec<usize> = sections
        .iter()
        .map(|section| {
            app.find(section)
                .unwrap_or_else(|| panic!("landing is missing {section}"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "hero, workflow, capabilities, compatibility, proof, install and closing must stay in story order"
    );
}

#[test]
fn hero_is_product_led_with_real_actions() {
    let hero = between(
        landing_source(),
        "fn Hero() -> impl IntoView {",
        "#[component]\nfn Workflow()",
    );
    assert_eq!(hero.matches("<h1>").count(), 1, "one hero, one h1");
    assert!(hero.contains("class=\"container hero-layout\""));
    assert!(hero.contains("class=\"hero-copy\""));
    assert!(hero.contains("class=\"hero-product-shot\""));
    assert!(hero.contains("class=\"product-window\""));
    assert!(hero.contains("src=\"public/opencrabs-agent-at-work.png\""));
    assert!(hero.contains("hero_product_alt"));
    assert!(hero.contains("hero_product_caption"));
    assert!(hero.contains("href=\"/download/\""));
    assert!(hero.contains("href=\"#workflow\""));
    assert!(hero.contains("<InstallCommand />"));
    assert!(
        hero.find("class=\"hero-copy\"").expect("copy")
            < hero.find("class=\"hero-product-shot\"").expect("product"),
        "the copy and product media are sibling grid columns, not an inline pile"
    );
    for retired in ["release-note", "hero-badge", "hero-crab", "hero-tagline"] {
        assert!(
            !hero.contains(retired),
            "retired hero markup returned: {retired}"
        );
    }
}

// Every page carries the same language picker. The static pages save the
// choice and send the visitor to the landing, so the landing has to open in
// it. The saved language has to be the context's initial locale: the context
// re-applies that value on the tick after mount, which replaced the locale the
// boot code used to set with the browser language.
#[test]
fn landing_opens_in_the_saved_language() {
    let source = landing_source();
    let app = between(source, "fn App() -> impl IntoView {", "// ── Shared chrome");
    assert!(
        app.contains("stored_locale()") && app.contains("init_i18n_subcontext"),
        "the landing must hand the saved language to the context as its initial locale"
    );
    assert!(
        !app.contains("set_locale("),
        "a language set while booting is replaced by the browser language one tick later"
    );

    // Both halves of the hand-off must agree on the key, or the choice saved
    // on a static page is never read here.
    assert!(
        source.contains("get_item(\"oc-lang\")"),
        "the landing must read the key the picker saves under"
    );
    assert!(
        include_str!("../chrome/chrome.js").contains("localStorage.setItem(\"oc-lang\""),
        "the picker must keep saving under the key the landing reads"
    );
}

#[test]
fn workflow_and_capabilities_show_the_actual_product() {
    let source = landing_source();
    let workflow = between(
        source,
        "fn Workflow() -> impl IntoView {",
        "// ── Quick Start",
    );
    assert_eq!(workflow.matches("class=\"workflow-step\"").count(), 4);
    for key in [
        "workflow_ask_title",
        "workflow_work_title",
        "workflow_approve_title",
        "workflow_continue_title",
    ] {
        assert!(workflow.contains(key), "workflow lost {key}");
    }

    let capabilities = between(
        source,
        "fn Features() -> impl IntoView {",
        "// ── Integrations",
    );
    assert_eq!(capabilities.matches("class=\"capability-story").count(), 3);
    assert!(capabilities.contains("class=\"surface-map\""));
    assert!(capabilities.contains("class=\"control-list\""));
    assert!(capabilities.contains("src=\"public/opencrabs-sessions.png\""));
    assert!(capabilities.contains("capability_sessions_alt"));
    assert!(capabilities.contains("capability_sessions_caption"));
}

#[test]
fn install_command_and_ctas_stay_real() {
    let source = landing_source();
    assert!(source.contains(
        "const INSTALL_COMMAND: &str = \"curl -fsSL https://opencrabs.com/install.sh | bash\";"
    ));
    assert_eq!(source.matches("<InstallCommand />").count(), 2);
    assert!(
        source.contains("href=\"https://docs.opencrabs.com/getting-started/installation.html\"")
    );
    assert!(source.contains("href=\"https://github.com/opencrabs/opencrabs\""));
    assert!(
        !source.contains("href=\"#\""),
        "placeholder links are not CTAs"
    );
}

#[test]
fn landing_palette_uses_the_opencrabs_brand_pair() {
    for needle in [
        "--bg-primary: #101010;",
        "--accent: #d76414;",
        "--accent-soft: #fc7c20;",
        "--cyan: #5fbfbf;",
        "--cyan-ink: #1b7a7a;",
    ] {
        assert!(
            BASE_CSS.contains(needle),
            "landing palette is missing {needle}"
        );
    }
    assert!(rule(BASE_CSS, ".section-kicker {").contains("color: var(--cyan)"));
    assert!(BASE_CSS.contains(
        ".btn-secondary { background: var(--cyan-glow); border: 1px solid var(--cyan); color: var(--cyan); }"
    ));
    assert!(rule(SECTION_CSS, ".surface-map {").contains("background: var(--cyan)"));
    assert!(rule(SECTION_CSS, ".closing {").contains("background: var(--accent)"));
}

#[test]
fn responsive_rules_stack_every_two_column_story() {
    let hero = rule(BASE_CSS, ".hero-layout {");
    assert!(hero.contains("display: grid"));
    assert!(hero.contains("grid-template-columns: minmax(0, 0.92fr) minmax(0, 1.08fr)"));

    let tablet = media_block(SECTION_CSS, 800);
    for selector in [
        ".hero-layout { grid-template-columns: 1fr; }",
        ".capability-story { grid-template-columns: 1fr;",
        ".integrations-layout { grid-template-columns: 1fr; }",
        ".quickstart-layout { grid-template-columns: 1fr; }",
        ".closing-layout { align-items: start; grid-template-columns: 1fr; }",
    ] {
        assert!(
            tablet.contains(selector),
            "800px layout is missing {selector}"
        );
    }
    let mobile = media_block(SECTION_CSS, 560);
    assert!(mobile.contains(".workflow-steps { grid-template-columns: 1fr; }"));
    assert!(mobile.contains(".hero-cta { align-items: stretch; flex-direction: column; }"));
    assert!(SECTION_CSS.contains("@media (prefers-reduced-motion: reduce)"));
}

fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let at = css.find(selector).expect("CSS rule");
    let block = &css[at..];
    &block[..block.find('}').expect("rule end")]
}

fn media_block(css: &str, width: u32) -> String {
    let marker = format!("@media (max-width: {width}px)");
    let at = css.find(&marker).expect("responsive breakpoint");
    let tail = &css[at..];
    let next = tail[marker.len()..]
        .find("\n@media")
        .map(|offset| marker.len() + offset)
        .unwrap_or(tail.len());
    tail[..next].to_string()
}

#[test]
fn every_locale_has_exactly_the_keys_the_landing_uses() {
    let locales = [
        ("en", include_str!("../locales/en.json")),
        ("pt-PT", include_str!("../locales/pt-PT.json")),
        ("es", include_str!("../locales/es.json")),
        ("fr", include_str!("../locales/fr.json")),
        ("ru", include_str!("../locales/ru.json")),
        ("id", include_str!("../locales/id.json")),
    ];
    let mut sets = BTreeSet::new();
    for (locale, json) in locales {
        let value: serde_json::Value = serde_json::from_str(json).expect("valid locale JSON");
        let keys: BTreeSet<String> = value
            .as_object()
            .expect("locale root is an object")
            .keys()
            .cloned()
            .collect();
        sets.insert(keys.clone());
        assert!(!keys.is_empty(), "{locale}: empty locale");
    }
    assert_eq!(sets.len(), 1, "all six locales must have the same keys");
    let expected = sets.into_iter().next().expect("one shared key set");
    let source = landing_source();
    let mut used = BTreeSet::new();
    for prefix in ["t!(i18n, ", "t_string!(i18n, "] {
        let mut rest = source;
        while let Some(at) = rest.find(prefix) {
            let tail = &rest[at + prefix.len()..];
            let key: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            assert!(!key.is_empty(), "unreadable translation key near {tail}");
            used.insert(key);
            rest = tail;
        }
    }
    assert_eq!(used, expected, "locale keys and landing usage differ");
}
