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

// The hero is the first screen. With the headline on two lines its content
// is 456px tall, so the section was 700px at every width from 1101px up: 65%
// of a 1910x1077 window, and it reached the fold only at 175% zoom. The
// section is at least one large viewport tall, the whole window, with no
// cap: the small viewport stopped 132px short on a 1920x1077 window, and an
// 1100px cap left the next section showing on a tall one. The copy is
// centered in it. vh is declared first for browsers without lvh.
#[test]
fn hero_fills_the_first_screen() {
    let hero = rule(BASE_CSS, ".hero {");
    assert!(
        hero.contains("display: grid;"),
        "the hero is a grid: {hero}"
    );
    assert!(
        hero.contains("align-content: center;"),
        "the copy sits in the middle of the first screen: {hero}"
    );
    assert!(
        hero.contains(concat!("min-height: 100vh;\n", "    min-height: 100lvh;")),
        "at least one large viewport tall: {hero}"
    );
    assert!(
        !hero.contains("1100px"),
        "no cap on the first screen: {hero}"
    );
}

// The header is fixed and the hero starts under it. The clearance used to be
// a constant, 148px, so it was right only while the bar was exactly its
// declared 104px. The bar publishes its measured height as --nav-h (chrome.js,
// nav_height_is_published_for_the_page) and every top padding that clears it
// reads that, with the declared height as the fallback. The gaps are the ones
// the constants already had: 44px on desktop, 50px at 800px, 36px at 560px.
#[test]
fn hero_clears_the_header_by_its_real_height() {
    assert!(
        rule(BASE_CSS, ".hero {").contains("padding: calc(var(--nav-h, 104px) + 44px) 0 96px;"),
        "the hero clears the measured bar: {}",
        rule(BASE_CSS, ".hero {")
    );
    assert!(
        media_block(SECTION_CSS, 800)
            .contains(".hero { padding: calc(var(--nav-h, 76px) + 50px) 0 76px; }"),
        "the stacked hero clears the compact bar: {}",
        media_block(SECTION_CSS, 800)
    );
    assert!(
        media_block(SECTION_CSS, 560)
            .contains(".hero { padding: calc(var(--nav-h, 76px) + 36px) 0 60px; }"),
        "the phone hero clears the compact bar: {}",
        media_block(SECTION_CSS, 560)
    );
    assert!(
        rule(BASE_CSS, "html {").contains("scroll-padding-top: calc(var(--nav-h, 104px) + 20px);"),
        "anchor jumps land under the measured bar"
    );
    assert!(
        media_block(BASE_CSS, 1100)
            .contains("html { scroll-padding-top: calc(var(--nav-h, 76px) + 20px); }"),
        "anchor jumps land under the compact bar"
    );
}

// --nav-h has to come from somewhere. The script measures the bar and writes
// the variable on the root once at start, again on resize, on load, after a
// locale change and once the fonts are in, and follows the bar with a
// ResizeObserver so a taller row is caught without a window event.
#[test]
fn nav_height_is_published_for_the_page() {
    let chrome_js = include_str!("../chrome/chrome.js");
    let at = chrome_js
        .find("function updateNavHeight()")
        .expect("the script measures the header");
    let body = &chrome_js[at..];
    let body = &body[..body.find("\n  }\n").expect("function end")];
    assert!(
        body.contains("document.querySelector(\".site-nav\")"),
        "it measures the header itself: {body}"
    );
    assert!(
        body.contains("nav.getBoundingClientRect().height"),
        "the measured height, not a constant: {body}"
    );
    assert!(
        body.contains("document.documentElement.style.setProperty(\"--nav-h\""),
        "published on the root, where every page rule can read it: {body}"
    );
    assert!(
        chrome_js.contains("new ResizeObserver(updateNavHeight)"),
        "a taller bar is caught without a window event"
    );
    assert!(
        chrome_js.contains("document.fonts.ready.then(updateNavHeight)"),
        "the height is read again when the fonts are in: a swap can change the row"
    );
    // Before any event: the script runs at the end of the body, where a
    // static page already has its header, so the first paint clears it.
    let boot_at = chrome_js
        .rfind("scheduleNavigation();")
        .expect("the script schedules its first navigation");
    let boot = &chrome_js[boot_at..];
    let boot = &boot[..boot.find("watchNavHeight();").expect("the bar is watched")];
    assert!(
        boot.contains("updateNavHeight();"),
        "the height is published once at start, not only on the next event: {boot}"
    );

    // A handler written inline holds semicolons of its own, so the statement
    // is cut at the first one outside its braces. Cut at the next closing
    // line instead, and a handler that lost its refresh borrowed the one
    // from the handler after it.
    for event in ["\"resize\"", "\"load\"", "\"oc-lang\""] {
        let at = chrome_js
            .find(&format!("window.addEventListener({event}"))
            .unwrap_or_else(|| panic!("no {event} handler"));
        let handler = statement_from(chrome_js, at);
        assert!(
            handler.contains("updateNavHeight()"),
            "the {event} handler refreshes --nav-h: {handler}"
        );
    }
}

// The statement that starts at `at`: up to the first semicolon outside every
// brace it opened.
fn statement_from(src: &str, at: usize) -> &str {
    let mut depth = 0usize;
    for (i, c) in src[at..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => return &src[at..at + i + 1],
            _ => {}
        }
    }
    &src[at..]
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

// The command was one line that could not break, inside a box that scrolls
// sideways. On a phone the box had 110 to 269px for a line of 293px in
// the hero and 336px in the quick start, so "| bash" was hidden until the
// visitor swiped, in every language, and the hero box was cut the same
// way from 801 to 900. The command wraps now.
// The "$" opens the command inside the code, so it stays on the first line.
// Its line box is held to its own size, or its bigger font makes the first
// line taller than the rest. The pipe and "bash" are one piece, so a line
// never ends in a bare "|".
#[test]
fn install_command_wraps_inside_the_box() {
    // No breakpoint may bring the one-line box back.
    let mut rules = 0;
    for (name, css) in [("style.css", BASE_CSS), ("sections.css", SECTION_CSS)] {
        for (at, _) in css.match_indices(".install-command code {") {
            rules += 1;
            let code = rule(&css[at..], ".install-command code {");
            for retired in [
                "white-space: nowrap",
                "overflow-x:",
                "overflow-wrap: normal",
            ] {
                assert!(
                    !code.contains(retired),
                    "{name}: the command would stop wrapping again: {code}"
                );
            }
        }
    }
    assert!(
        rules >= 2,
        "the code rule and its breakpoint overrides are gone"
    );

    let code = rule(BASE_CSS, ".install-command code {");
    for wanted in [
        "overflow-wrap: break-word;",
        "white-space: normal;",
        "padding: 14px 10px 14px 14px;",
    ] {
        assert!(
            code.contains(wanted),
            "the command's rule lost {wanted}: {code}"
        );
    }

    let prompt = rule(BASE_CSS, ".install-prompt {");
    assert!(
        prompt.contains("line-height: 1;"),
        "a prompt taller than its own font lifts the first line: {prompt}"
    );
    assert!(
        prompt.contains("margin-right: 10px;"),
        "the gap between the prompt and the command is gone: {prompt}"
    );
    for retired in ["flex:", "padding-left"] {
        assert!(
            !prompt.contains(retired),
            "the prompt is no longer a box beside the command: {prompt}"
        );
    }
    assert_eq!(
        rule(BASE_CSS, ".install-tail {"),
        ".install-tail { white-space: nowrap; "
    );

    let source = landing_source();
    let install = between(
        source,
        "fn InstallCommand() -> impl IntoView {",
        "#[component]\nfn Hero()",
    );
    assert!(
        install.contains(
            "<code><span class=\"install-prompt\" aria-hidden=\"true\">\"$\"</span>{INSTALL_HEAD}{\" \"}<span class=\"install-tail\">{INSTALL_TAIL}</span></code>"
        ),
        "the prompt has to open the command inside the code: {install}"
    );
    assert!(
        install.contains("copy_inline(INSTALL_COMMAND);"),
        "the button copies the whole command, prompt excluded: {install}"
    );

    // What the box shows is what the button copies.
    let literal = |name: &str| between(source, &format!("const {name}: &str = \""), "\";\n");
    assert_eq!(
        format!("{} {}", literal("INSTALL_HEAD"), literal("INSTALL_TAIL")),
        literal("INSTALL_COMMAND"),
        "the box and the button must agree on the command"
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

// One headline size. The clamp is <rem>, <vw>, <rem>: read as bare numbers it
// compares rem with pixels and every clamp fits, so each part carries its
// unit. rem is read at the 16px the page pins on html.
struct Headline {
    min: f32,
    vw: f32,
    max: f32,
}

impl Headline {
    fn at(&self, viewport: u32) -> f32 {
        (viewport as f32 * self.vw / 100.0).clamp(self.min, self.max)
    }
}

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

fn headline_size(rule_text: &str) -> Headline {
    let html = rule(BASE_CSS, "html {");
    assert!(html.contains("font-size: 16px"));
    let root = number(html, "font-size: ");
    let parts: Vec<&str> = rule_text
        .split("clamp(")
        .nth(1)
        .expect("the headline size is a clamp")
        .split(')')
        .next()
        .expect("the clamp closes")
        .split(',')
        .map(str::trim)
        .collect();
    assert_eq!(parts.len(), 3, "floor, viewport term and cap: {rule_text}");
    let sized = |part: &str, unit: &str| -> f32 {
        part.strip_suffix(unit)
            .and_then(|digits| digits.parse().ok())
            .unwrap_or_else(|| panic!("{part} is not in {unit}: {rule_text}"))
    };
    Headline {
        min: sized(parts[0], "rem") * root,
        vw: sized(parts[1], "vw"),
        max: sized(parts[2], "rem") * root,
    }
}

// The copy column of the hero at a viewport, from the grid and the container
// rules. Above 800px the hero is two columns, and below 1000px the two sit
// closer together. The 1000px block must not size the headline: every clamp
// is at its floor at 1001px, so a larger size there would shrink the title
// as the viewport grows.
fn copy_column_at(viewport: u32) -> f32 {
    let layout = rule(BASE_CSS, ".hero-layout {");
    let columns: Vec<f32> = layout
        .match_indices("minmax(0, ")
        .map(|(at, _)| number(&layout[at..], "minmax(0, "))
        .collect();
    assert_eq!(columns.len(), 2, "the hero is two columns: {layout}");
    let copy_share = columns[0] / (columns[0] + columns[1]);

    let stacked = media_block(SECTION_CSS, 800);
    assert!(stacked.contains(".hero-layout { grid-template-columns: 1fr; }"));
    let closer = media_block(SECTION_CSS, 1000);
    assert!(
        !closer.contains(".hero h1"),
        "the 1000px block sizes the headline: the clamps are at their floors at 1001px"
    );

    let container = rule(BASE_CSS, ".container {");
    let cap = number(container, "max-width: ") as u32;
    let side = number(container, "padding: 0 ");
    let page = viewport.min(cap) as f32 - 2.0 * side;
    let gap = if viewport <= 1000 {
        number(&closer, ".hero-layout { gap: ")
    } else {
        number(layout, "gap: ")
    };
    (page - gap) * copy_share
}

// The headline is two spans and each has to hold on one line wherever the
// hero is two columns. The column and the size are computed from the rules,
// so a larger clamp or a different split has to keep paying for the line it
// wraps. The wider English line is the orange "Already at work.", 7.24em in
// Inter 800 at the hero's letter spacing (measured in Chrome); 7.6em is
// budgeted so a wider fallback font still holds the line. At the old 4.9rem
// cap it needed 587px in a 458px column and the title stacked four lines.
#[test]
fn hero_headline_fits_the_copy_column() {
    let size = headline_size(rule(BASE_CSS, ".hero h1 {"));
    for viewport in [801, 900, 1000, 1001, 1280, 1440, 1920, 2560] {
        let column = copy_column_at(viewport);
        let line = size.at(viewport) * 7.6;
        assert!(
            column >= line,
            "at {viewport}px the copy column is {column:.0}px and the widest \
             headline line needs {line:.0}px"
        );
    }
}

// At 800px and under the hero stacks and the headline takes the page
// column, so there each English line has to hold on one line too: the two
// spans are the title, and a third line pushes the rest of the copy down
// the first screen. At 320px the phone clamp's floor sat above its
// viewport term, 40.8px against 38.4px, so the clamp could not shrink
// enough and "Already at work." took 295px of a 280px column. The column
// and both sizes come from the rules, the narrower block winning as in
// the cascade.
#[test]
fn stacked_hero_headline_holds_two_lines() {
    // The wider English line in Inter 800 in Chrome, measured. The phone
    // sizes never budgeted more: at 360px the line keeps 2% of the column.
    const WIDEST_LINE_EM: f32 = 7.24;

    let wide_at = SECTION_CSS
        .find("@media (max-width: 800px)")
        .expect("800px block");
    let narrow_at = SECTION_CSS
        .find("@media (max-width: 560px)")
        .expect("560px block");
    assert!(
        narrow_at > wide_at,
        "the 560px block comes last, so its headline size wins on a phone"
    );
    let stacked = media_block(SECTION_CSS, 800);
    let narrow = media_block(SECTION_CSS, 560);
    let tablet = headline_size(rule(&stacked, ".hero h1 {"));
    let phone = headline_size(rule(&narrow, ".hero h1 {"));

    let container = rule(BASE_CSS, ".container {");
    let cap = number(container, "max-width: ");
    let side = number(container, "padding: 0 ");
    let narrow_side = number(&narrow, ".container { padding: 0 ");
    let copy_cap = number(&stacked, ".hero-copy { max-width: ");

    for viewport in [320, 360, 375, 390, 480, 560, 561, 600, 768, 800] {
        let (size, padding) = if viewport <= 560 {
            (phone.at(viewport), narrow_side)
        } else {
            (tablet.at(viewport), side)
        };
        let column = (viewport as f32).min(cap) - 2.0 * padding;
        let column = column.min(copy_cap);
        let line = size * WIDEST_LINE_EM;
        assert!(
            column >= line,
            "at {viewport}px the stacked column is {column:.0}px and the widest \
             headline line needs {line:.0}px"
        );
    }
}

// pt-PT and es say more in the same two lines: "Já está a trabalhar." is
// 8.24em and "Ya está trabajando." 8.43em, so at the English size the title
// stacked four and three lines from about 1320px up. They get the English
// clamp scaled to their line, never larger than it. The rule keys on the
// locale, so the app has to write it to <html lang>.
#[test]
fn pt_and_es_headline_hold_two_lines() {
    // Widest lines in Inter 800 in Chrome, and the room each line is given.
    const WIDEST_LINE_EM: [f32; 2] = [8.24, 8.43];
    const ENGLISH_WIDEST_LINE_EM: f32 = 7.24;
    const ROOM: f32 = 1.05;
    let selector = "html[lang=\"pt-PT\"] .hero h1,";
    let at = BASE_CSS
        .find(selector)
        .expect("pt-PT has its own headline size");
    let media = BASE_CSS[..at]
        .rfind("@media")
        .expect("the size sits in a media block");
    assert!(
        BASE_CSS[media..].starts_with("@media (min-width: 801px) {"),
        "below 800px the hero stacks and every language takes the mobile sizes"
    );
    let block = rule(BASE_CSS, selector);
    let selectors = block.split('{').next().expect("selectors");
    assert!(
        selectors.contains("html[lang=\"es\"] .hero h1"),
        "es says as much as pt-PT: {block}"
    );
    assert_eq!(
        selectors.matches("html[lang=").count(),
        2,
        "only the two long locales: {block}"
    );

    // Each part is the English part scaled to the longer line, within 5%.
    // The fit alone cannot tell a rescaled clamp from a bigger one: a larger
    // viewport term still holds two lines under the cap.
    let size = headline_size(block);
    let english = headline_size(rule(BASE_CSS, ".hero h1 {"));
    let scale = ENGLISH_WIDEST_LINE_EM / WIDEST_LINE_EM[1];
    for (part, ratio) in [
        ("floor", size.min / english.min),
        ("viewport term", size.vw / english.vw),
        ("cap", size.max / english.max),
    ] {
        assert!(
            (ratio / scale - 1.0).abs() <= 0.05,
            "the {part} is the English one scaled to the longer line, never \
             larger: {ratio:.3} against {scale:.3}"
        );
    }
    for viewport in [801, 900, 1000, 1001, 1101, 1280, 1440, 1920, 2560] {
        let column = copy_column_at(viewport);
        for em in WIDEST_LINE_EM {
            let line = size.at(viewport) * em * ROOM;
            assert!(
                column >= line,
                "at {viewport}px the copy column is {column:.0}px and a {em}em \
                 headline line needs {line:.0}px"
            );
        }
    }

    let source = landing_source();
    let app = between(source, "fn App() -> impl IntoView {", "// ── Shared chrome");
    assert!(
        app.contains("sync_document_lang(i18n);"),
        "the app has to mirror the locale onto <html lang> for the rule to match"
    );
    let sync = between(source, "fn set_document_lang", "fn stored_locale");
    assert!(
        sync.contains("set_attribute(\"lang\"") && sync.contains("Effect::new"),
        "the locale is written once and again on every change: {sync}"
    );
    assert!(
        include_str!("../index.html").contains("<html lang=\"en\" data-oc-i18n>"),
        "the landing opens marked as English"
    );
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

// ── Prerendered shell ───────────────────────────────────────────────────────
//
// The landing is a CSR wasm app: a crawler that never runs JavaScript used to
// read a title and an empty body. scripts/prerender_landing.py writes a static
// shell between the prerender markers, and main.rs removes it before it mounts
// so a human still gets one page. These pin the shell to the copy the
// components render, so the crawlable text cannot drift from the live text.

const INDEX: &str = include_str!("../index.html");
const PRERENDER_START: &str = "<!-- prerender:start -->";
const PRERENDER_END: &str = "<!-- prerender:end -->";
const SHELL_ID: &str = "prerender-shell";

fn prerender_shell() -> &'static str {
    between(INDEX, PRERENDER_START, PRERENDER_END)
}

/// The escaping the generator applies (Python `html.escape(quote=True)`), so a
/// copy assertion compares the same bytes the shell carries.
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// A marked block, markers included, the way the chrome crate writes it.
fn marked_block(page: &str, start: &str, end: &str) -> String {
    format!("{start}{}{end}", between(page, start, end))
}

/// The text a reader sees: no script bodies, no tags, no attributes.
fn visible_text(markup: &str) -> String {
    let mut without_scripts = String::new();
    let mut rest = markup;
    while let Some(at) = rest.find("<script") {
        without_scripts.push_str(&rest[..at]);
        let tail = &rest[at..];
        match tail.find("</script>") {
            Some(end) => rest = &tail[end + "</script>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    without_scripts.push_str(rest);

    let mut text = String::new();
    let mut in_tag = false;
    for c in without_scripts.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text
}

#[test]
fn prerendered_shell_carries_the_copy_the_components_render() {
    let source = landing_source();
    let sections = source
        .split_once("// ── Product-led landing")
        .expect("the section components follow the product-led marker")
        .1;
    let english: serde_json::Value =
        serde_json::from_str(include_str!("../locales/en.json")).expect("valid en locale");
    let shell = prerender_shell();

    let mut keys = BTreeSet::new();
    for prefix in ["t!(i18n, ", "t_string!(i18n, "] {
        let mut rest = sections;
        while let Some(at) = rest.find(prefix) {
            let tail = &rest[at + prefix.len()..];
            let key: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            assert!(!key.is_empty(), "unreadable translation key near {tail}");
            keys.insert(key);
            rest = tail;
        }
    }
    assert!(keys.len() > 50, "the section copy is more than a handful of keys");

    for key in keys {
        let value = english[key.as_str()]
            .as_str()
            .unwrap_or_else(|| panic!("en locale has no string for {key}"));
        assert!(
            shell.contains(&escape_html(value)),
            "the prerendered shell is missing the English copy for {key}: {value:?}. \
             Run: python3 scripts/prerender_landing.py"
        );
    }
}

#[test]
fn prerendered_shell_is_removed_before_the_app_mounts() {
    let main = between(landing_source(), "fn main() {", "\n}");
    let remove = main
        .find("remove_prerender_shell();")
        .expect("main must drop the static shell");
    let mount = main
        .find("mount_to_body(App);")
        .expect("main must mount the app");
    assert!(
        remove < mount,
        "mount_to_body appends to the body, it does not clear it: the shell has \
         to go first or every human reads the page twice"
    );
    assert!(
        landing_source().contains(&format!("get_element_by_id(\"{SHELL_ID}\")")),
        "the removal must target the id the generator writes"
    );
    assert!(
        prerender_shell().contains(&format!("id=\"{SHELL_ID}\"")),
        "the shell must carry the id main.rs removes"
    );
}

#[test]
fn prerendered_shell_reuses_the_generated_chrome() {
    let download = include_str!("root-files/download/index.html");
    let shell = prerender_shell();
    for (start, end) in [
        (chrome::NAV_START, chrome::NAV_END),
        (chrome::FOOTER_START, chrome::FOOTER_END),
    ] {
        assert_eq!(
            marked_block(shell, start, end),
            marked_block(download, start, end),
            "the shell must carry the generated chrome byte for byte, not a hand copy"
        );
    }
}

#[test]
fn prerendered_shell_answers_the_faq_markup() {
    let shell = prerender_shell();
    let mut faqs = 0;
    let mut rest = INDEX;
    let open = "<script type=\"application/ld+json\">";
    while let Some(at) = rest.find(open) {
        let tail = &rest[at + open.len()..];
        let (raw, after) = tail.split_once("</script>").expect("closed JSON-LD block");
        rest = after;
        let data: serde_json::Value = serde_json::from_str(raw).expect("valid JSON-LD");
        if data["@type"] != "FAQPage" {
            continue;
        }
        faqs += 1;
        let questions = data["mainEntity"]
            .as_array()
            .expect("FAQPage carries mainEntity");
        assert!(!questions.is_empty(), "an empty FAQPage answers nothing");
        for question in questions {
            for text in [
                question["name"].as_str().expect("question name"),
                question["acceptedAnswer"]["text"]
                    .as_str()
                    .expect("answer text"),
            ] {
                assert!(
                    shell.contains(&escape_html(text)),
                    "the structured data claims an answer the page never shows: {text:?}"
                );
            }
        }
    }
    assert_eq!(faqs, 1, "the landing carries one FAQPage block");
}

#[test]
fn prerendered_shell_is_a_readable_page() {
    let shell = prerender_shell();
    assert_eq!(shell.matches("<h1>").count(), 1, "one page, one h1");
    for id in [
        "workflow",
        "features",
        "integrations",
        "testimonials",
        "quickstart",
        "faq",
        "community",
    ] {
        assert!(
            shell.contains(&format!("id=\"{id}\"")),
            "the shell is missing the #{id} section the nav links to"
        );
    }
    assert!(
        shell.contains("curl -fsSL https://opencrabs.com/install.sh | bash"),
        "the install command is the one thing a crawler must not miss"
    );
    let words = visible_text(shell).split_whitespace().count();
    assert!(
        words >= 400,
        "the shell carries only {words} words: an empty body is the bug this fixes"
    );
}

#[test]
fn chrome_waits_for_the_shell_to_go_before_it_binds() {
    let script = include_str!("../chrome/chrome.js");
    assert!(
        script.contains("!document.getElementById(\"prerender-shell\")"),
        "chrome.js must not settle on the prerendered header: main.rs removes it, \
         and the height observer would watch a detached node"
    );
    let settled = between(script, "function chromeSettled() {", "\n  }");
    assert!(
        settled.contains("data-chrome-section"),
        "the settled check still has to wait for the wasm navigation to exist"
    );
    assert!(
        script.contains("if (!chromeSettled()) {"),
        "the observer is installed from the settled check, not from a bare query"
    );
}
