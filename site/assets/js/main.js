/* LV Studio site: theme toggle, tabs, copy buttons, version switcher, reveal on scroll. No dependencies. */
(function () {
  "use strict";
  var root = document.documentElement;
  var $ = function (s, c) { return (c || document).querySelector(s); };
  var $$ = function (s, c) { return Array.prototype.slice.call((c || document).querySelectorAll(s)); };

  /* ---------- theme ---------- */
  function currentTheme() {
    var t = root.getAttribute("data-theme");
    if (t) return t;
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  var themeBtn = $("#theme");
  if (themeBtn) themeBtn.addEventListener("click", function () {
    var next = currentTheme() === "light" ? "dark" : "light";
    root.setAttribute("data-theme", next);
    try { localStorage.setItem("lvs-theme", next); } catch (e) {}
    var meta = $('meta[name="theme-color"]');
    if (meta) meta.setAttribute("content", next === "light" ? "#fbfaf8" : "#0a0b0d");
  });

  /* ---------- nav shadow ---------- */
  var nav = $("#nav");
  function onScroll() { if (nav) nav.classList.toggle("scrolled", window.scrollY > 8); }
  window.addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  /* ---------- generic tablist (click + arrow keys) ---------- */
  function tabs(list, onSelect) {
    var items = $$('[role="tab"]', list);
    function select(tab, focus) {
      items.forEach(function (t) { t.setAttribute("aria-selected", t === tab ? "true" : "false"); t.tabIndex = t === tab ? 0 : -1; });
      if (focus) tab.focus();
      onSelect(tab);
    }
    items.forEach(function (t, i) {
      t.tabIndex = t.getAttribute("aria-selected") === "true" ? 0 : -1;
      t.addEventListener("click", function () { select(t, false); });
      t.addEventListener("keydown", function (e) {
        var vertical = list.classList.contains("tabs-v");
        var next = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
        if (e.key === "ArrowDown" || e.key === "ArrowUp") { if (!vertical) return; }
        if (next === undefined) return;
        e.preventDefault();
        select(items[(i + next + items.length) % items.length], true);
      });
    });
  }

  /* ---------- screens showcase ---------- */
  var showImg = $("#showImg"), showCap = $("#showCap"), showTabs = $("#showTabs");
  if (showImg && showCap && showTabs) {
    tabs(showTabs, function (tab) {
      var name = tab.getAttribute("data-img");
      showImg.classList.remove("fade-swap");
      void showImg.offsetWidth;
      showImg.src = "assets/img/" + name + ".webp";
      showImg.alt = "Forge X1 " + tab.querySelector("strong").textContent.toLowerCase() + " screen rendered by LVGL";
      showCap.textContent = tab.getAttribute("data-cap");
      showImg.classList.add("fade-swap");
    });
    // warm the cache so switching is instant
    $$("#showTabs [data-img]").forEach(function (t) { var i = new Image(); i.src = "assets/img/" + t.getAttribute("data-img") + ".webp"; });
  }

  /* ---------- OS tabs (start on the visitor's system) ---------- */
  var osTabs = $("#osTabs");
  if (osTabs) {
    var ua = (navigator.userAgent || "") + " " + (navigator.platform || "");
    var mine = /Android|iPhone|iPad/i.test(ua) ? "linux" : /Win/i.test(ua) ? "win" : /Mac/i.test(ua) ? "mac" : "linux";
    $$("#osTabs [data-os]").forEach(function (t) { t.setAttribute("aria-selected", t.getAttribute("data-os") === mine ? "true" : "false"); });
    $$(".panel[data-os]").forEach(function (p) { p.hidden = p.getAttribute("data-os") !== mine; });
    tabs(osTabs, function (tab) {
      var os = tab.getAttribute("data-os");
      $$(".panel[data-os]").forEach(function (p) { p.hidden = p.getAttribute("data-os") !== os; });
    });
  }

  /* ---------- exported-code switcher (real output of the thermostat example) ---------- */
  // Each entry is [text, changedComparedTo96]. Text comes verbatim from the exporter.
  var CODE = {
    "96": [
      ["/* ui.c */", 0],
      ["lv_subject_t * ui_var_target_temp;", 0],
      ["", 0],
      ["ui_var_target_temp = lv_subject_create(LV_SUBJECT_TYPE_INT);", 0],
      ["lv_subject_set_int(ui_var_target_temp, 21);", 0],
      ["", 0],
      ["/* screens/ui_home.c */", 0],
      ["lv_obj_set_scrollable(ui_top_bar, false);", 0],
      ["lv_label_bind_text(ui_temp_label, ui_var_target_temp, \"%d°\");", 0],
      ["lv_screen_load_anim(ui_settings, LV_SCREEN_LOAD_ANIM_MOVE_LEFT, 300, 0, false);", 0]
    ],
    "95": [
      ["/* ui.c */", 0],
      ["lv_subject_t ui_var_target_temp;", 1],
      ["", 0],
      ["lv_subject_init_int(&ui_var_target_temp, 21);", 1],
      ["", 0],
      ["", 0],
      ["/* screens/ui_home.c */", 0],
      ["lv_obj_remove_flag(ui_top_bar, LV_OBJ_FLAG_SCROLLABLE);", 1],
      ["lv_label_bind_text(ui_temp_label, &ui_var_target_temp, \"%d°\");", 1],
      ["lv_screen_load_anim(ui_settings, LV_SCREEN_LOAD_ANIM_MOVE_LEFT, 300, 0, false);", 0]
    ],
    "91": [
      ["/* ui.c */", 0],
      ["lv_subject_t ui_var_target_temp;", 1],
      ["", 0],
      ["lv_subject_init_int(&ui_var_target_temp, 21);", 1],
      ["", 0],
      ["", 0],
      ["/* screens/ui_home.c */", 0],
      ["lv_obj_remove_flag(ui_top_bar, LV_OBJ_FLAG_SCROLLABLE);", 1],
      ["lv_label_bind_text(ui_temp_label, &ui_var_target_temp, \"%d°\");", 1],
      ["lv_screen_load_anim(ui_settings, LV_SCR_LOAD_ANIM_MOVE_LEFT, 300, 0, false);", 1]
    ]
  };

  function esc(s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;"); }
  function highlight(line) {
    var m = line.match(/^(\s*)(\/\*.*\*\/)$/);
    if (m) return esc(m[1]) + '<span class="c-c">' + esc(m[2]) + "</span>";
    var out = "", re = /("(?:[^"\\]|\\.)*")|\b(lv_[a-z0-9_]+)\b|\b(LV_[A-Z0-9_]+)\b|\b(true|false|void|static|const|int32_t|uint32_t)\b|\b(\d+)\b/g, last = 0, x;
    while ((x = re.exec(line))) {
      out += esc(line.slice(last, x.index));
      var cls = x[1] ? "c-s" : x[2] ? "c-f" : x[3] ? "c-d" : x[4] ? "c-k" : "c-n";
      out += '<span class="' + cls + '">' + esc(x[0]) + "</span>";
      last = x.index + x[0].length;
    }
    return out + esc(line.slice(last));
  }
  var block = $("#codeBlock");
  function renderCode(v) {
    block.innerHTML = CODE[v].map(function (l) {
      return '<span class="ln' + (l[1] ? " chg" : "") + '">' + (highlight(l[0]) || "&nbsp;") + "</span>";
    }).join("");
  }
  var verTabs = $("#verTabs");
  if (block && verTabs) {
    renderCode("96");
    tabs(verTabs, function (tab) { renderCode(tab.getAttribute("data-v")); });
  }

  /* ---------- copy buttons ---------- */
  $$(".copy").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var pre = $("pre", btn.parentNode);
      var text = pre.innerText.replace(/\n$/, "");
      function done() {
        btn.classList.add("done");
        btn.innerHTML = '<svg><use href="#i-check"/></svg>';
        setTimeout(function () { btn.classList.remove("done"); btn.innerHTML = '<svg><use href="#i-copy"/></svg>'; }, 1600);
      }
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done, function () { fallback(text); done(); });
      } else { fallback(text); done(); }
    });
  });
  function fallback(text) {
    var ta = document.createElement("textarea");
    ta.value = text; ta.style.position = "fixed"; ta.style.opacity = "0";
    document.body.appendChild(ta); ta.select();
    try { document.execCommand("copy"); } catch (e) {}
    document.body.removeChild(ta);
  }

  /* ---------- reveal on scroll ---------- */
  var rv = $$(".rv");
  if ("IntersectionObserver" in window && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } });
    }, { rootMargin: "0px 0px -8% 0px", threshold: 0.05 });
    rv.forEach(function (el) { io.observe(el); });
  } else {
    rv.forEach(function (el) { el.classList.add("in"); });
  }
})();
