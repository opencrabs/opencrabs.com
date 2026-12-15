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

// The kicker logo is a 397x235 PNG. A square 32px box squeezed it to 59% of
// its width, so the crab in the hero was crushed next to the ones in the
// header and the footer. The height is set and the width follows the image,
// at every breakpoint.
#[test]
fn hero_kicker_logo_keeps_its_aspect_ratio() {
    let mut logos = 0;
    for (name, css) in [("style.css", BASE_CSS), ("sections.css", SECTION_CSS)] {
        for (at, _) in css.match_indices(".hero-kicker img {") {
            logos += 1;
            let logo = rule(&css[at..], ".hero-kicker img {");
            assert!(
                logo.contains("width: auto"),
                "{name}: the logo is pinned to a width: {logo}"
            );
        }
    }
    assert!(logos >= 2, "the kicker logo rule is gone");
    assert!(rule(BASE_CSS, ".hero-kicker img {").contains("height: 32px"));

    // In the mobile row the logo is a flex item: a flex-basis sets the width
    // of a flex item, whatever `width` says.
    let mobile = media_block(SECTION_CSS, 560);
    let logo = rule(&mobile, ".hero-kicker img {");
    assert!(logo.contains("height: 28px"), "{logo}");
    assert!(
        logo.contains("flex: 0 0 auto"),
        "a flex-basis on the logo squeezes it: {logo}"
    );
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
    assert!(hero.contains("grid-template-columns: minmax(0, 1.05fr) minmax(0, 0.95fr)"));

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

// The headline is two spans and each has to hold on one line wherever the
// hero is two columns. The wider one is the orange "Already at work.", 7.24em
// in Inter 800 at the hero's letter spacing (measured in Chrome); the test
// budgets 7.6em so a wider fallback font still holds the line. At the old
// 4.9rem cap it needed 587px in a 458px column and the title stacked four
// lines. The column and the size are computed from the rules, so a larger
// clamp or a different split has to keep paying for the line it wraps.
#[test]
fn hero_headline_fits_the_copy_column() {
    const WIDEST_LINE_EM: f32 = 7.6;

    fn number(css: &str, declaration: &str) -> f32 {
        let at = css
            .find(declaration)
            .unwrap_or_else(|| panic!("no {declaration} in {css}"));
        let digits: String = css[at + declaration.len()..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        digits
            .parse()
            .unwrap_or_else(|_| panic!("unreadable {declaration} in {css}"))
    }

    // rem is read at the 16px the page pins on html.
    let root = number(rule(BASE_CSS, "html {"), "font-size: ");
    assert!(rule(BASE_CSS, "html {").contains("font-size: 16px"));

    let layout = rule(BASE_CSS, ".hero-layout {");
    let columns: Vec<f32> = layout
        .match_indices("minmax(0, ")
        .map(|(at, _)| number(&layout[at..], "minmax(0, "))
        .collect();
    assert_eq!(columns.len(), 2, "the hero is two columns: {layout}");
    let copy_share = columns[0] / (columns[0] + columns[1]);
    let wide_gap = number(layout, "gap: ");

    let h1 = rule(BASE_CSS, ".hero h1 {");
    // The clamp is <rem>, <vw>, <rem>. Read as bare numbers it compares rem
    // with pixels and every clamp fits, so each part carries its unit.
    let parts: Vec<&str> = h1
        .split("clamp(")
        .nth(1)
        .expect("the headline size is a clamp")
        .split(')')
        .next()
        .expect("the clamp closes")
        .split(',')
        .map(str::trim)
        .collect();
    assert_eq!(parts.len(), 3, "floor, viewport term and cap: {h1}");
    let sized = |part: &str, unit: &str| -> f32 {
        part.strip_suffix(unit)
            .and_then(|digits| digits.parse().ok())
            .unwrap_or_else(|| panic!("{part} is not in {unit}: {h1}"))
    };
    let [min, vw, max] = [
        sized(parts[0], "rem") * root,
        sized(parts[1], "vw"),
        sized(parts[2], "rem") * root,
    ];

    let container = rule(BASE_CSS, ".container {");
    let cap = number(container, "max-width: ") as u32;
    let side = number(container, "padding: 0 ");

    // Above 800px the hero is two columns, and below 1000px the two sit
    // closer together. The base clamp is already at its 48px floor at 1001px,
    // so a larger size in the 1000px block would shrink the title as the
    // viewport grows.
    let stacked = media_block(SECTION_CSS, 800);
    assert!(stacked.contains(".hero-layout { grid-template-columns: 1fr; }"));
    let closer = media_block(SECTION_CSS, 1000);
    assert!(
        !closer.contains(".hero h1"),
        "the 1000px block sizes the headline: the base clamp is 48px at 1001px"
    );
    let narrow_gap = number(&closer, ".hero-layout { gap: ");

    for viewport in [801, 900, 1000, 1001, 1280, 1440, 1920, 2560] {
        let page = viewport.min(cap) as f32 - 2.0 * side;
        let gap = if viewport <= 1000 {
            narrow_gap
        } else {
            wide_gap
        };
        let column = (page - gap) * copy_share;
        let font = (viewport as f32 * vw / 100.0).clamp(min, max);
        let line = font * WIDEST_LINE_EM;
        assert!(
            column >= line,
            "at {viewport}px the copy column is {column:.0}px and the widest \
             headline line needs {line:.0}px"
        );
    }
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
