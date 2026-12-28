// #499: checks for narrow windows, run in the page: sideways overflow and height of the tap areas.

/** AK1: elements that are wider than their frame; only tables, charts and the timeline may scroll in themselves. */
function findOverflow() {
  const FRAMES = "html,body,header,main,nav,.layout,aside,#results,.rbar,#resultsBody,#resultsPick,dialog,.card,.kpi,.prop,.series,.person,#help,#helpBody";
  const visible = e => e.checkVisibility({ visibilityProperty: true }) && !e.closest("dialog:not([open]),[hidden]");
  const name = e => `${e.tagName.toLowerCase()}${e.id ? "#" + e.id : ""}.${String(e.className).trim().replace(/\s+/g, ".")} «${(e.innerText || "").trim().slice(0, 40).replace(/\s+/g, " ")}»`;
  const out = [];
  for (const e of document.querySelectorAll("*")) {
    if (e instanceof SVGElement || e.scrollWidth <= e.clientWidth + 1 || !e.clientWidth || !visible(e)) continue;
    if (!e.matches(FRAMES) && !/auto|scroll|hidden/.test(getComputedStyle(e).overflowX)) continue;
    const own = e.matches("table,.tscroll,.chartwrap,#timeline") || !!e.querySelector(":scope > table");
    if (own && !e.matches(FRAMES)) continue;
    if (e.matches("input,select,.rtname,header .file,nav .nt")) continue; // shortened text, not a frame
    out.push(`${name(e)}: ${e.scrollWidth} in ${e.clientWidth}`);
  }
  return out;
}

/** AK5: controls whose tap area is lower than `min` px, measured by asking the page what lies under each point. */
function findSmallTargets(min) {
  const visible = e => e.checkVisibility({ visibilityProperty: true }) && !e.closest("dialog:not([open]),[hidden]");
  const root = document.querySelector("dialog[open]") || document.querySelector("#help:not([hidden])") || document.body, out = []; // what lies on top
  // links in running text are exempt
  const running = a => a.matches("a") && a.closest("p:not(.wvideo),.computed,.hint,.verdict,td,.lead,li:not([data-step]):not(#videoList li)");
  for (const e of root.querySelectorAll("button,input:not([type=file]),select,summary,a,.infopop,.hq")) {
    if (!visible(e) || running(e)) continue;
    e.scrollIntoView({ block: "center", inline: "center" });
    const r = e.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2, label = e.closest("label"), box = e.type === "checkbox";
    const hits = yy => {
      const t = document.elementFromPoint(x, yy);
      if (!t) return false;
      if (e.disabled && e.matches("button")) return yy >= r.top && yy <= r.bottom; // lets events through to its parent
      if (e.contains(t) || (label?.contains(t) && !t.closest("button,.hq,.infopop"))) return true;
      return t.contains(e) && (t.matches(".inp") || (box && t.matches("td,th,#steps li")));
    };
    let a = y, b = y;
    while (a > y - min && hits(a - 0.5)) a -= 0.5;
    while (b < y + min && hits(b + 0.5)) b += 0.5;
    if (b - a < min - 1) out.push(`${e.tagName.toLowerCase()}#${e.id}.${e.className} «${(e.innerText || e.value || "").trim().slice(0, 30)}»: ${b - a}`);
  }
  return [...new Set(out)];
}

module.exports = { overflow: page => page.evaluate(findOverflow), smallTargets: (page, min = 44) => page.evaluate(findSmallTargets, min) };
