// Site-wide behaviour for the documentation (bundled to static/js/app.js).
// Progressive enhancement only: every page is fully readable without this file.

const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
const isMac = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

// The saved theme is read by the inline script in _includes/head.html (before
// first paint); this module only ever writes it.
function saveTheme(value) {
  try {
    localStorage.setItem("vfa-theme", value);
  } catch {
    // Storage blocked (private mode / strict settings): theme still works per page.
  }
}

// Search entries come from build-time JSON in the page, but a link must never
// become script: accept only in-page anchors and same-origin http(s) URLs.
function safeHref(raw) {
  const value = String(raw ?? "");
  if (/^#[\w.:-]*$/.test(value)) return value;
  try {
    const url = new URL(value, location.href);
    if ((url.protocol === "https:" || url.protocol === "http:") && url.origin === location.origin) {
      return url.pathname + url.search + url.hash;
    }
  } catch {
    // Malformed URL: fall through.
  }
  return null;
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.setAttribute("readonly", "");
    ta.style.cssText = "position:fixed;opacity:0";
    document.body.append(ta);
    ta.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch { ok = false; }
    ta.remove();
    return ok;
  }
}

function flashCopied(btn) {
  const label = btn.textContent;
  btn.textContent = "Copied";
  btn.setAttribute("data-copied", "");
  setTimeout(() => {
    btn.textContent = label;
    btn.removeAttribute("data-copied");
  }, 1600);
}

// ---- Theme ------------------------------------------------------------------
function initTheme() {
  $$("[data-theme-toggle]").forEach((btn) =>
    btn.addEventListener("click", () => {
      const next = document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      saveTheme(next);
    }),
  );
  if (!isMac) $$("[data-kbd-mod]").forEach((el) => (el.textContent = "Ctrl K"));
}

// ---- Mobile drawer --------------------------------------------------------------
function initDrawer() {
  const drawer = $("#nav-drawer");
  if (!drawer) return;
  $$("[data-drawer-open]").forEach((b) => b.addEventListener("click", () => drawer.showModal()));
  $$("[data-drawer-close]").forEach((b) => b.addEventListener("click", () => drawer.close()));
  drawer.addEventListener("click", (e) => {
    if (e.target === drawer || e.target.closest("a")) drawer.close();
  });
}

// ---- Rendered Markdown enhancements -------------------------------------------
const EMOJI_PREFIX = /^[\p{Extended_Pictographic}\u{FE0F}\u{200D}\s]+/u;

function enhanceContent() {
  const content = $("[data-content]");
  if (!content) return [];

  $$("table", content).forEach((table) => {
    if (table.parentElement.classList.contains("table-wrap")) return;
    const wrap = document.createElement("div");
    wrap.className = "table-wrap";
    table.replaceWith(wrap);
    wrap.append(table);
  });

  // Give bare <pre> blocks (languages rouge cannot lex) the same chrome.
  $$("pre", content).forEach((pre) => {
    if (pre.closest(".highlighter-rouge, figure.highlight") || pre.querySelector("code.language-mermaid")) return;
    const wrap = document.createElement("div");
    const lang = pre.querySelector("code[class*='language-']")?.className.match(/language-(\S+)/)?.[1];
    wrap.className = `highlighter-rouge${lang ? ` language-${lang}` : ""}`;
    pre.replaceWith(wrap);
    wrap.append(pre);
  });

  $$("div.highlighter-rouge:not(.language-mermaid)", content).forEach((block) => {
    const lang = [...block.classList].find((c) => c.startsWith("language-"))?.slice(9);
    if (lang && lang !== "plaintext") {
      const tag = document.createElement("span");
      tag.className = "code-lang";
      tag.textContent = lang;
      block.prepend(tag);
    }
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "copy-btn";
    btn.textContent = "Copy";
    btn.setAttribute("aria-label", "Copy code to clipboard");
    btn.addEventListener("click", async () => {
      const code = $("pre", block)?.innerText ?? "";
      if (await copyText(code.replace(/\n$/, ""))) flashCopied(btn);
    });
    block.append(btn);
  });

  $$("a[href^='http']", content).forEach((a) => {
    if (a.host !== location.host) a.setAttribute("rel", "noopener");
  });

  const headings = $$("h2[id], h3[id], h4[id]", content);
  headings.forEach((h) => {
    const a = document.createElement("a");
    a.className = "heading-anchor";
    a.href = `#${h.id}`;
    a.setAttribute("aria-label", `Link to section: ${h.textContent.trim()}`);
    a.textContent = "#";
    h.prepend(a);
  });
  return headings;
}

function headingText(h) {
  const clone = h.cloneNode(true);
  clone.querySelector(".heading-anchor")?.remove();
  return clone.textContent.replace(EMOJI_PREFIX, "").trim();
}

// ---- Table of contents + scrollspy ----------------------------------------------
function initToc(headings) {
  const wrap = $("#toc-wrap");
  const list = $("#toc");
  const items = headings.filter((h) => h.tagName !== "H4");
  if (!wrap || !list || items.length < 2) return;

  const links = new Map();
  items.forEach((h) => {
    const li = document.createElement("li");
    const a = document.createElement("a");
    a.href = `#${h.id}`;
    a.textContent = headingText(h);
    a.className = `toc-link -ml-px block border-l border-transparent py-1 text-subtle transition-colors hover:text-fg ${h.tagName === "H3" ? "pl-6" : "pl-3"}`;
    li.append(a);
    list.append(li);
    links.set(h, a);
  });
  wrap.hidden = false;

  const visible = new Set();
  const io = new IntersectionObserver(
    (entries) => {
      entries.forEach((e) => (e.isIntersecting ? visible.add(e.target) : visible.delete(e.target)));
      const active = items.find((h) => visible.has(h)) ?? null;
      if (!active) return;
      links.forEach((a, h) => a.classList.toggle("is-active", h === active));
    },
    { rootMargin: "-80px 0px -65% 0px" },
  );
  items.forEach((h) => io.observe(h));
}

// ---- Command palette -------------------------------------------------------------
function initPalette(headings) {
  const dialog = $("#cmdk");
  const input = $("#cmdk-input");
  const list = $("#cmdk-list");
  if (!dialog || !input || !list) return;

  let pages = [];
  try {
    pages = JSON.parse($("#nav-data")?.textContent || "[]");
  } catch {
    pages = [];
  }
  const sections = headings.map((h) => ({
    title: headingText(h),
    section: "On this page",
    url: `#${h.id}`,
  }));
  const all = [...pages, ...sections]
    .map((item) => ({ ...item, url: safeHref(item.url) }))
    .filter((item) => item.url !== null);
  let results = [];
  let active = 0;

  const score = (item, q) => {
    if (!q) return 1;
    const hay = `${item.title} ${item.section} ${item.desc || ""}`.toLowerCase();
    const tokens = q.toLowerCase().split(/\s+/).filter(Boolean);
    if (!tokens.every((t) => hay.includes(t))) return 0;
    const t = item.title.toLowerCase();
    return (t.startsWith(tokens[0]) ? 3 : 0) + (t.includes(tokens[0]) ? 2 : 0) + 1;
  };

  const render = () => {
    const q = input.value.trim();
    results = all
      .map((item) => ({ item, s: score(item, q) }))
      .filter((r) => r.s > 0)
      .sort((a, b) => b.s - a.s)
      .slice(0, 40)
      .map((r) => r.item);
    active = Math.min(active, Math.max(results.length - 1, 0));
    list.replaceChildren();
    if (!results.length) {
      const li = document.createElement("li");
      li.className = "px-3 py-10 text-center text-sm text-subtle";
      li.textContent = `No results for “${q}”`;
      list.append(li);
      return;
    }
    results.forEach((item, i) => {
      const li = document.createElement("li");
      li.setAttribute("role", "option");
      li.id = `cmdk-opt-${i}`;
      li.setAttribute("aria-selected", String(i === active));
      const a = document.createElement("a");
      a.href = item.url;
      a.className = "flex items-center justify-between gap-4 rounded-xl px-3 py-2.5 text-sm text-muted aria-selected:bg-sunk";
      if (i === active) a.className += " bg-sunk text-fg";
      const title = document.createElement("span");
      title.className = "truncate font-medium";
      title.textContent = item.title;
      const sec = document.createElement("span");
      sec.className = "shrink-0 text-xs text-subtle";
      sec.textContent = item.section;
      a.append(title, sec);
      a.addEventListener("mousemove", () => {
        if (active !== i) {
          active = i;
          render();
        }
      });
      li.append(a);
      list.append(li);
    });
    input.setAttribute("aria-activedescendant", `cmdk-opt-${active}`);
    $(`#cmdk-opt-${active}`)?.scrollIntoView({ block: "nearest" });
  };

  const open = () => {
    if (dialog.open) return;
    input.value = "";
    active = 0;
    render();
    dialog.showModal();
    input.focus();
  };

  $$("[data-cmdk-open]").forEach((b) => b.addEventListener("click", open));
  input.addEventListener("input", () => {
    active = 0;
    render();
  });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      // type="search" would otherwise spend the first Esc clearing the field.
      e.preventDefault();
      dialog.close();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const n = results.length || 1;
      active = (active + (e.key === "ArrowDown" ? 1 : -1) + n) % n;
      render();
    } else if (e.key === "Enter" && results[active]) {
      e.preventDefault();
      dialog.close();
      location.href = results[active].url;
    }
  });
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog || e.target.closest("a")) dialog.close();
  });
  document.addEventListener("keydown", (e) => {
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName) || document.activeElement?.isContentEditable;
    if ((e.key === "k" || e.key === "K") && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      dialog.open ? dialog.close() : open();
    } else if (e.key === "/" && !typing && !dialog.open) {
      e.preventDefault();
      open();
    }
  });
}

// ---- Tabs + copy buttons (home page) ------------------------------------------------
function initTabs() {
  $$("[data-tabs]").forEach((root) => {
    const tabs = $$("[role=tab]", root);
    const select = (tab) => {
      tabs.forEach((t) => {
        const on = t === tab;
        t.setAttribute("aria-selected", String(on));
        t.tabIndex = on ? 0 : -1;
        const panel = document.getElementById(t.getAttribute("aria-controls"));
        if (panel) panel.hidden = !on;
      });
    };
    tabs.forEach((t, i) => {
      t.addEventListener("click", () => select(t));
      t.addEventListener("keydown", (e) => {
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
        const next = tabs[(i + (e.key === "ArrowRight" ? 1 : -1) + tabs.length) % tabs.length];
        select(next);
        next.focus();
      });
    });
  });
  $$("[data-copy]").forEach((btn) =>
    btn.addEventListener("click", async () => {
      if (await copyText(btn.getAttribute("data-copy"))) flashCopied(btn);
    }),
  );
}

// ---- Animated stat counters ------------------------------------------------------------
function initCounters() {
  const els = $$("[data-count]");
  if (!els.length || reduceMotion) return;
  const io = new IntersectionObserver((entries) => {
    entries.forEach((entry) => {
      if (!entry.isIntersecting) return;
      io.unobserve(entry.target);
      const el = entry.target;
      const target = Number.parseInt(el.getAttribute("data-count"), 10);
      if (!Number.isFinite(target)) return;
      const start = performance.now();
      const dur = 1400;
      const tick = (now) => {
        const p = Math.min((now - start) / dur, 1);
        el.textContent = String(Math.round(target * (1 - Math.pow(1 - p, 4))));
        if (p < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
  });
  els.forEach((el) => io.observe(el));
}

initTheme();
initDrawer();
const headings = enhanceContent();
initToc(headings);
initPalette(headings);
initTabs();
initCounters();

// Rouge has no Mermaid lexer, so these arrive as a bare <pre><code class="language-mermaid">.
const diagrams = $$("[data-content] code.language-mermaid").map((code) => code.closest(".highlighter-rouge") || code.parentElement);
if (diagrams.length) {
  import("./diagrams.js")
    .then((m) => m.renderDiagrams(diagrams))
    .catch(() => {
      // Leave the Mermaid source visible if the renderer fails to load.
    });
}
