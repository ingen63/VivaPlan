// VivaPlan user interface: narrow windows and operation with the finger (#499; styles in small.css; order of loading in index.html).
"use strict";

// ---------- Narrow windows: under 1100 px the preview lies over the content, under 700 px there is one view at a time ----------
const SMALL_QUERY = matchMedia("(max-width: 1099.98px)"), PHONE_QUERY = matchMedia("(max-width: 699.98px)"), TOUCH_QUERY = matchMedia("(pointer: coarse)");
const smallWindow = () => SMALL_QUERY.matches, phoneWindow = () => PHONE_QUERY.matches, touchDevice = () => TOUCH_QUERY.matches;
/** View of a window under 700 px («inputs» or «preview»; the results lie over both) and the scroll position of each. */
let phoneView = "inputs";
const viewScroll = { inputs: 0, preview: 0 };
/** Element that scrolls the editor: under 700 px sections and inputs scroll together. */
const editorScroller = () => phoneWindow() ? $(".layout") : $("#main");
/** #499/AK3: button in the navigation that folds it to numbers and counters (only shown from 700 to 1099 px). */
const navToggle = () => `<button type="button" class="btn ghost small" id="navToggle" data-action="nav-toggle"></button>`;
/** Under 700 px the timeline stands in the preview, below the key figures; otherwise above the editor. */
function placeTimeline() {
  const tl = $("#timeline"), phone = phoneWindow();
  if (phone === !!tl.closest("aside")) return;
  if (phone) $("#kpis").after(tl); else $(".layout").before(tl);
}
/** Applies fold of the navigation, view and bar to the page. */
function applySmall() {
  placeTimeline();
  const folded = Pref.get("navFolded", false) === true, btn = $("#navToggle"), results = !$("#results").hidden;
  $(".layout").classList.toggle("navfolded", folded);
  if (btn) {
    btn.textContent = folded ? "▶" : "◀";
    btn.title = tr(folded ? "small.navOpen" : "small.navFold");
    btn.setAttribute("aria-label", btn.title); btn.setAttribute("aria-expanded", String(!folded));
  }
  document.body.dataset.view = phoneView;
  const now = results ? "results" : phoneView;
  document.querySelectorAll("#viewBar [data-view]").forEach(b => b.dataset.view === now ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current"));
}
function setPhoneView(view) {
  const box = $(".layout");
  if (view !== phoneView) viewScroll[phoneView] = box.scrollTop;
  phoneView = view;
  renderDerived(); // the charts take the width of the view now visible
  if (phoneWindow()) box.scrollTop = viewScroll[view];
}
/** Opens the preview with the messages wherever it is: as a view, over the content or in its column. */
function openPreview() {
  if (phoneWindow()) return setPhoneView("preview");
  if ($(".layout").classList.contains("folded")) ACTIONS["aside-toggle"]();
}
/** After a jump to a section its inputs are visible: no preview over them, under 700 px below the list of sections. */
function sectionShown() {
  if (!smallWindow()) return;
  if (asideForced) { asideForced = false; applyFold(); }
  if (!phoneWindow()) return;
  if (phoneView !== "inputs") setPhoneView("inputs");
  $(".layout").scrollTop = $("#main").offsetTop;
}
/** Bar at the bottom: «Eingaben» once more leads to the list of sections. */
function pickView(view) {
  const results = !$("#results").hidden;
  if (view === "results") return results ? undefined : openRuns();
  const again = !results && view === phoneView;
  if (results) showResults(false);
  setPhoneView(view);
  if (again) $(".layout").scrollTop = 0;
}
function headMenu(open) {
  document.body.classList.toggle("menu-open", open);
  $("#menuBtn").setAttribute("aria-expanded", String(open));
}
Object.assign(ACTIONS, {
  view: d => pickView(d.view),
  "nav-toggle": () => { Pref.set("navFolded", !$(".layout").classList.contains("navfolded")); renderDerived(); },
  "head-menu": () => headMenu(!document.body.classList.contains("menu-open")),
});
document.addEventListener("click", e => { if (!e.target.closest("#menuBtn")) headMenu(false); });
document.addEventListener("keydown", e => { if (e.key === "Escape") headMenu(false); });

// ---------- AK7: the field being edited stays visible above the keyboard ----------
/** Visible height under which only header and field have room while typing. */
const TYPING_HEIGHT = 520;
/** Space the keyboard covers (0 without a keyboard, or if the browser makes the page smaller instead). */
function keepFieldVisible() {
  const v = window.visualViewport, el = document.activeElement;
  const covered = v && v.scale <= 1.01 ? Math.max(0, Math.round(window.innerHeight - v.height)) : 0;
  document.documentElement.style.setProperty("--keyboard", `${covered}px`);
  const field = smallWindow() && !!el?.matches?.("input:not([type=checkbox]):not([type=radio])");
  document.body.classList.toggle("typing", field && window.innerHeight - covered < TYPING_HEIGHT);
  if (!field) return;
  const box = scrollParent(el), r = el.getBoundingClientRect(), b = box.getBoundingClientRect(), top = v ? v.offsetTop : 0;
  const low = Math.max(top, b.top), high = Math.min(top + window.innerHeight - covered, b.bottom);
  if (r.top < low || r.bottom > high) box.scrollTop += (r.top + r.bottom - low - high) / 2;
}
/** Nearest frame around `el` that scrolls up and down. */
function scrollParent(el) {
  for (let e = el.parentElement; e; e = e.parentElement)
    if (e.scrollHeight > e.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(e).overflowY)) return e;
  return document.documentElement;
}
window.visualViewport?.addEventListener("resize", keepFieldVisible);
window.addEventListener("resize", keepFieldVisible);
document.addEventListener("focusin", () => setTimeout(keepFieldVisible));
document.addEventListener("focusout", () => setTimeout(keepFieldVisible));

// ---------- AK6: hints and charts with the finger ----------
const CHARTS = "svg.zoomable, svg.bigchart, #chart";
const TAP_MOVE = 10, LONG_PRESS = 500, HINT_REACH = 16;
/** Elements whose tap does something: their hint appears on a long press. */
const TAP_ACTS = "button,a,input,select,summary,label,[data-action]";
/** `byTouch`: the last press was a finger (a click does not say so in every browser); `tipBefore`: counter whose messages were shown then. */
let touch = null, swallowClick = false, byTouch = false, tipBefore = null;
function touchTip() {
  let t = $("#touchTip");
  if (!t) { t = document.createElement("div"); t.id = "touchTip"; t.setAttribute("role", "tooltip"); t.setAttribute("popover", "manual"); document.body.append(t); }
  return t;
}
function hideHint() { const t = $("#touchTip"); if (t?.classList.contains("show")) { t.classList.remove("show"); t.hidePopover?.(); } }
/** Shows `text` near the point, inside the window and above open dialogs. */
function showHint(text, x, y) {
  const t = touchTip();
  t.textContent = text; t.classList.add("show"); t.showPopover?.();
  const w = t.offsetWidth, h = t.offsetHeight, gap = 18;
  t.style.left = `${clamp(x - w / 2, 8, Math.max(8, window.innerWidth - w - 8))}px`;
  t.style.top = `${y + gap + h > window.innerHeight - 8 ? Math.max(8, y - gap - h) : y + gap}px`;
}
/** Hint inside a drawing (`<title>`): the nearest one, since a line is too thin for a finger. */
function drawnHint(svg, x, y) {
  let best = null, reach = HINT_REACH;
  for (const t of svg.querySelectorAll("title")) {
    const r = t.parentElement.getBoundingClientRect(), d = Math.hypot(Math.max(r.left - x, 0, x - r.right), Math.max(r.top - y, 0, y - r.bottom));
    if (d <= reach) { best = t.textContent; reach = d; }
  }
  return best;
}
/** Hint at a point: { text, acts } (`acts`: the element also has an action) or null. */
function hintAt(target, x, y) {
  const svg = target.closest("svg");
  if (svg && !target.closest("[data-action]")) { const text = drawnHint(svg, x, y); if (text) return { text, acts: false }; }
  // a disabled button gets no events (small.css lets them through to its parent)
  const off = [...target.querySelectorAll(":disabled[title]")].find(b => { const r = b.getBoundingClientRect(); return x >= r.left && x <= r.right && y >= r.top && y <= r.bottom; });
  if (off) return { text: off.title, acts: false };
  const el = target.closest("td.ptip,[title]"), text = el && (el.dataset.tip || el.title);
  return text ? { text, acts: !!target.closest(TAP_ACTS) } : null;
}
/** Passes a drag with the finger on to the handlers of the charts for the mouse (range, move; without them the values). */
function dragChart(type, x, y) {
  const o = { clientX: x, clientY: y, button: 0, bubbles: true };
  if (touch.svg.onmousedown) (type === "mousedown" ? touch.svg : window).dispatchEvent(new MouseEvent(type, o));
  else if (type === "mousemove") touch.svg.dispatchEvent(new MouseEvent(type, o));
}
function endTouch() { clearTimeout(touch?.timer); touch = null; }
document.addEventListener("pointerdown", e => {
  hideHint(); swallowClick = false; byTouch = e.pointerType === "touch"; tipBefore = null;
  if (e.pointerType !== "touch") return;
  if (!e.isPrimary) return endTouch();
  tipBefore = navTipSec;
  if (!e.target.closest?.("#nav .badge")) hideNavTip();
  const { target, clientX: x, clientY: y } = e, svg = target.closest?.(CHARTS);
  touch = { target, x, y, svg: svg?.closest(".hscroll") ? null : svg, drag: false, timer: setTimeout(() => {
    const hint = hintAt(target, x, y);
    if (!hint) return;
    showHint(hint.text, x, y); swallowClick = hint.acts; endTouch();
  }, LONG_PRESS) };
}, true);
document.addEventListener("pointermove", e => {
  if (!touch || e.pointerType !== "touch") return;
  if (touch.drag) return dragChart("mousemove", e.clientX, e.clientY);
  const dx = Math.abs(e.clientX - touch.x), dy = Math.abs(e.clientY - touch.y);
  if (Math.max(dx, dy) < TAP_MOVE) return;
  clearTimeout(touch.timer);
  if (!touch.svg || dy > dx) return endTouch();
  touch.drag = true;
  dragChart("mousedown", touch.x, touch.y); dragChart("mousemove", e.clientX, e.clientY);
}, true);
document.addEventListener("pointerup", e => {
  if (!touch || e.pointerType !== "touch") return;
  const t = touch;
  if (t.drag) dragChart("mouseup", e.clientX, e.clientY);
  endTouch();
  const hint = t.drag ? null : hintAt(t.target, t.x, t.y);
  if (hint && !hint.acts) showHint(hint.text, t.x, t.y);
}, true);
// The browser takes over (scrolling): a range begun ends where it began and is ignored.
document.addEventListener("pointercancel", () => { if (touch?.drag) dragChart("mouseup", touch.x, touch.y); endTouch(); }, true);
document.addEventListener("scroll", hideHint, true);
document.addEventListener("contextmenu", e => { if (swallowClick || $("#touchTip")?.classList.contains("show")) e.preventDefault(); });
// A tap on a chart shows its value; the press the browser reports after the tap begins a range of its own and hides it.
document.addEventListener("mouseup", e => {
  const chart = byTouch && e.isTrusted && e.target.closest?.(CHARTS);
  if (chart) setTimeout(() => chart.dispatchEvent(new MouseEvent("mousemove", { clientX: e.clientX, clientY: e.clientY })));
}, true);
/** A tap in a cell or line beside its only check box counts as a tap on the box. */
function tapBesideBox(target) {
  if (!target.matches?.("td, th, #steps li")) return false;
  const boxes = target.querySelectorAll("input[type=checkbox]");
  if (boxes.length !== 1 || boxes[0].disabled) return false;
  boxes[0].click();
  return true;
}
document.addEventListener("click", e => {
  if (swallowClick) { swallowClick = false; e.preventDefault(); e.stopPropagation(); return; }
  if (byTouch && tapBesideBox(e.target)) return;
  // Counter of the navigation: the first tap shows its messages, the second one leads to the field.
  const badge = byTouch && e.target.closest?.("#nav .badge");
  if (!badge || tipBefore === badge.dataset.sec) return;
  e.preventDefault(); e.stopPropagation(); showNavTip(badge.dataset.sec);
}, true);
