/* The shared site chrome behaviour: one script for every page.
 *
 * It owns the header menu, the language picker
 * and the two live counts (GitHub stars and distinct callers). The markup
 * comes from the `chrome` crate, so this file only ever looks for the data
 * hooks that markup carries, never for a page.
 *
 * Everything is delegated from `document`, which means a page that re-renders
 * its header (the landing rebuilds it on a locale change) keeps working
 * without re-attaching anything.
 */
(function () {
  "use strict";

  var REPO = "opencrabs/opencrabs";
  // The switcher becomes a full-width panel when the complete navigation no
  // longer fits. Keep this query aligned with chrome.css.
  var PANEL_MAX = "(max-width: 1100px)";

  function num(n) {
    return Number(n).toLocaleString("en-US");
  }

  function isPanel() {
    return window.matchMedia(PANEL_MAX).matches;
  }

  function setMenu(open) {
    if (!isPanel()) return;
    var links = document.querySelector(".nav-links");
    var toggle = document.querySelector(".nav-toggle");
    if (links) links.classList.toggle("open", open);
    if (toggle) {
      toggle.classList.toggle("active", open);
      toggle.setAttribute("aria-expanded", open ? "true" : "false");
    }
  }

  function copy(text, button) {
    var was = button.textContent;
    var done = function () {
      button.textContent = "\u2713";
      setTimeout(function () { button.textContent = was; }, 1500);
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, function () {});
    }
  }

  document.addEventListener("click", function (ev) {
    var target = ev.target;
    if (!target || !target.closest) return;

    if (target.closest(".nav-toggle")) {
      ev.preventDefault();
      var links = document.querySelector(".nav-links");
      setMenu(!(links && links.classList.contains("open")));
      return;
    }

    if (target.closest(".nav-links a")) {
      setMenu(false);
      return;
    }

    var copyButton = target.closest("[data-chrome-copy]");
    if (copyButton) {
      ev.preventDefault();
      copy(copyButton.getAttribute("data-chrome-copy"), copyButton);
      return;
    }

    // The menu is a panel over the page, so a click outside it dismisses it.
    // There is no panel above the breakpoint, hence the guard.
    if (isPanel() && !target.closest(".site-nav")) setMenu(false);
  });

  // Escape closes the menu and returns focus to the hamburger.
  document.addEventListener("keydown", function (ev) {
    if (ev.key !== "Escape" && ev.key !== "Esc") return;
    var toggle = document.querySelector(".nav-toggle");
    if (!toggle || toggle.getAttribute("aria-expanded") !== "true") return;
    setMenu(false);
    toggle.focus();
  });

  // The language picker writes the choice and lets the page react. The landing
  // (marked data-oc-i18n on <html>) listens for the event and switches locale
  // without a reload. Static pages keep their body copy in English on
  // purpose, so their choice persists and takes the visitor to the landing,
  // which reads it from storage on load and applies it everywhere.
  document.addEventListener("change", function (ev) {
    var picker = ev.target;
    if (!picker || !picker.classList || !picker.classList.contains("lang-switcher")) return;
    try { localStorage.setItem("oc-lang", picker.value); } catch (e) {}
    window.dispatchEvent(new CustomEvent("oc-lang", { detail: picker.value }));
    if (!document.documentElement.hasAttribute("data-oc-i18n")) {
      window.location.href = "/";
    }
  });

  // The section switcher reflects the landing's scroll position. Other pages
  // keep those links neutral and mark Download when it is the current page.
  var navFrame = null;

  function updateNavigation() {
    navFrame = null;
    var onHome = window.location.pathname === "/" || window.location.pathname === "/index.html";
    var current = "";
    var marker = window.scrollY + Math.min(window.innerHeight * 0.38, 360);
    var links = document.querySelectorAll("[data-chrome-section]");

    if (onHome) {
      Array.prototype.forEach.call(links, function (link) {
        var section = document.getElementById(link.getAttribute("data-chrome-section"));
        if (section && section.offsetTop <= marker) {
          current = section.id;
        }
      });
    }

    Array.prototype.forEach.call(links, function (link) {
      var active = onHome && link.getAttribute("data-chrome-section") === current;
      link.classList.toggle("active", active);
      if (active) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    });

    var onDownload = window.location.pathname.indexOf("/download/") === 0;
    var downloads = document.querySelectorAll("[data-chrome-download]");
    Array.prototype.forEach.call(downloads, function (link) {
      link.classList.toggle("active", onDownload);
      if (onDownload) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    });
  }

  function scheduleNavigation() {
    if (navFrame !== null) return;
    navFrame = window.requestAnimationFrame(updateNavigation);
  }

  var navObserverForHeight = null;

  // The header is fixed, so the page has to start under it. It publishes its
  // real height as --nav-h and the page's top paddings read it: a bar whose
  // content is taller than its declared height, on another engine's fonts or
  // at another zoom, pushed itself onto the first section while the section
  // still cleared only the declared height. The fallback in the CSS is the
  // declared height, so nothing moves before this runs or without it.
  function updateNavHeight() {
    var nav = document.querySelector(".site-nav");
    if (!nav) return;
    var height = Math.round(nav.getBoundingClientRect().height * 100) / 100;
    if (height > 0) document.documentElement.style.setProperty("--nav-h", height + "px");
  }

  function watchNavHeight() {
    var nav = document.querySelector(".site-nav");
    if (!nav || typeof ResizeObserver === "undefined") return;
    // Leptos replaces the header on a locale change, so the observer is
    // re-attached from the oc-lang handler below.
    if (navObserverForHeight && navObserverForHeight.target === nav) return;
    if (navObserverForHeight) navObserverForHeight.disconnect();
    navObserverForHeight = new ResizeObserver(updateNavHeight);
    navObserverForHeight.target = nav;
    navObserverForHeight.observe(nav);
  }

  window.addEventListener("scroll", scheduleNavigation, { passive: true });
  window.addEventListener("resize", function () {
    scheduleNavigation();
    updateNavHeight();
  });
  window.addEventListener("load", function () {
    scheduleNavigation();
    updateNavHeight();
    watchNavHeight();
  });
  window.addEventListener("oc-lang", function () {
    // Leptos replaces the shared markup after this event. Query the new links
    // on the next frame; the delegated menu behaviour needs no rebinding.
    setTimeout(function () {
      scheduleNavigation();
      updateNavHeight();
      watchNavHeight();
    }, 0);
  });

  // The shared script can finish before the wasm landing mounts its chrome.
  // The landing also ships a prerendered shell so crawlers can read it, and
  // main.rs removes that shell just before it mounts: binding to the shell's
  // header would leave the height observer watching a detached node. Wait
  // until the navigation exists and the shell is gone, then disconnect.
  function chromeSettled() {
    return document.querySelector("[data-chrome-section]") && !document.getElementById("prerender-shell");
  }
  if (!chromeSettled()) {
    var navObserver = new MutationObserver(function () {
      if (!chromeSettled()) return;
      navObserver.disconnect();
      scheduleNavigation();
      updateNavHeight();
      watchNavHeight();
    });
    navObserver.observe(document.body, { childList: true, subtree: true });
  }
  scheduleNavigation();
  // Publish the height as soon as there is a header, and again when the fonts
  // are in: a swap can change the row after every other event has fired.
  updateNavHeight();
  watchNavHeight();
  if (document.fonts && document.fonts.ready) {
    document.fonts.ready.then(updateNavHeight);
  }

  // GitHub stars. The markup renders the count when the page already knows it,
  // so this only fills empty slots: the desktop pill and the panel button both
  // carry the hook.
  fetch("https://api.github.com/repos/" + REPO)
    .then(function (r) { return r.ok ? r.json() : null; })
    .then(function (d) {
      if (!d || typeof d.stargazers_count !== "number" || d.stargazers_count <= 0) return;
      var n = d.stargazers_count;
      var slots = document.querySelectorAll("[data-chrome-stars]");
      Array.prototype.forEach.call(slots, function (slot) {
        if (!slot.textContent.trim()) slot.textContent = " \u2605 " + num(n);
      });
      // The sentence comes from the page, so each locale keeps its own
      // wording; only the number is filled in here.
      var cta = document.querySelector("[data-chrome-star-cta]");
      if (cta && cta.getAttribute("data-filled") === "0") {
        var template = cta.getAttribute("data-chrome-star-count") || "";
        if (template) {
          cta.textContent = template.replace("{n}", num(n));
          cta.setAttribute("data-filled", "1");
        }
      }
    })
    .catch(function () {});

  // Distinct callers of the inference endpoint, from the same public snapshot
  // the stats page draws. A missing or stale file leaves the pill hidden
  // rather than printing a zero nobody measured.
  fetch("/stats-data/public.json")
    .then(function (r) { return r.ok ? r.json() : null; })
    .then(function (d) {
      if (!d || d.schema < 2 || !d.totals) return;
      var n = d.totals.unique_ips;
      if (typeof n !== "number" || n <= 0) return;
      var pills = document.querySelectorAll("[data-chrome-callers]");
      Array.prototype.forEach.call(pills, function (pill) {
        var slot = pill.querySelector("[data-chrome-callers-num]");
        if (slot && !slot.textContent.trim()) slot.textContent = num(n);
        pill.removeAttribute("hidden");
      });
    })
    .catch(function () {});


  // Static pages always render the picker as English. Sync it with the stored
  // choice so it does not claim a language it is not showing.
  (function () {
    var picker = document.querySelector(".lang-switcher");
    if (!picker) return;
    var saved;
    try { saved = localStorage.getItem("oc-lang"); } catch (e) { return; }
    if (!saved) return;
    for (var i = 0; i < picker.options.length; i++) {
      if (picker.options[i].value === saved) {
        picker.value = saved;
        return;
      }
    }
  })();
})();
