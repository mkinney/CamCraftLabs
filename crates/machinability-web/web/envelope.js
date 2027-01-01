// The envelope drawing of machinability web (CamCraftLabs#278): the part in the machine travel,
// one bar per axis. On Z the bar stacks the workholding, the part and the tool with its holder.
// An axis past the threshold of MACH-NEAR-TRAVEL is drawn in the costly colour. Our own drawing;
// the numbers are the analysis's `envelope` (src/near.rs). Text goes in with textContent only.

import { mark, sentences, t } from "./i18n.js";

export const COSTLY = "#e69f00"; // the costly colour of the legend and the 3D view
const PLAIN = { part: "#8c8c8c", workholding: "#c8c8c8", tool: "#5a5a5a" };
const NAMES = { part: mark("part {size} mm"), workholding: mark("workholding {size} mm"), tool: mark("tool and holder {size} mm") };

const mm = (x) => String(Math.round(x));
const pct = (x) => `${Math.round(x * 100)}%`;

// The rows of the drawing: [{axis, tight, travel, used, share, label, segments: [{kind, mm, colour}]}].
export function envelopeRows(e) {
  const rows = [];
  for (const [k, axis] of ["X", "Y"].entries()) {
    const tight = e.tight[k];
    rows.push({
      axis,
      tight,
      travel: e.travel[k],
      used: e.part[k],
      share: e.share[k],
      label: t("{axis}: {part} mm of {travel} mm, {share}", { axis, part: mm(e.part[k]), travel: mm(e.travel[k]), share: pct(e.share[k]) }),
      segments: [{ kind: "part", mm: e.part[k], colour: tight ? COSTLY : PLAIN.part }],
    });
  }
  const tight = e.tight[2];
  const left = e.z_room - e.tool;
  const room = left >= 0 ? t("{size} mm to spare", { size: mm(left) }) : t("{size} mm short", { size: mm(-left) });
  rows.push({
    axis: "Z",
    tight,
    travel: e.travel[2],
    used: e.z_used,
    share: e.share[2],
    label:
      t("Z: {used} mm of {travel} mm, {share} (workholding {workholding} mm + part {part} mm + tool and holder {tool} mm); {above} mm above the part for the tool, {room}", {
        used: mm(e.z_used), travel: mm(e.travel[2]), share: pct(e.share[2]), workholding: mm(e.workholding), part: mm(e.part[2]), tool: mm(e.tool), above: mm(Math.max(e.z_room, 0)), room,
      }),
    segments: ["workholding", "part", "tool"].map((kind) => ({
      kind,
      mm: kind === "part" ? e.part[2] : kind === "tool" ? e.tool : e.workholding,
      colour: tight ? COSTLY : PLAIN[kind],
    })),
  });
  return rows;
}

// Bar geometry of one row in a drawing `width` wide: the travel box and the segments, scaled so
// that a row that overflows its travel still fits.
export function layout(row, width) {
  const scale = width / Math.max(row.travel, row.used);
  let x = 0;
  const segments = row.segments.map((s) => {
    const out = { ...s, x, w: s.mm * scale };
    x += out.w;
    return out;
  });
  return { travelW: row.travel * scale, segments, scale };
}

// The page holds an empty <svg class="envelope"> in the holder (index.html): the HTML parser gives it
// the SVG namespace, and every drawn element takes that namespace from it.
function maker(ns) {
  return (tag, attrs, text) => {
    const n = document.createElementNS(ns, tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    if (text !== undefined) n.textContent = text;
    return n;
  };
}

// Draws the envelope into the <svg> of `holder`, or empties it and hides the holder when `e` is null.
export function drawEnvelope(holder, e) {
  const svg = holder.querySelector("svg");
  svg.replaceChildren();
  holder.hidden = !e;
  if (!e) return;
  const node = maker(svg.namespaceURI);
  const rows = envelopeRows(e);
  const W = 640, BAR = 18, ROW = 50, PAD = 8;
  const inner = W - 2 * PAD;
  svg.setAttribute("viewBox", `0 0 ${W} ${rows.length * ROW + 24}`);
  svg.append(node("title", {}, `${t("The part in the machine travel")}: ${rows.map((r) => r.label).join("; ")}`));
  rows.forEach((row, i) => {
    const y = i * ROW + 22;
    const g = node("g", { class: row.tight ? "env-row tight" : "env-row", "data-axis": row.axis });
    g.append(node("text", { x: PAD, y: y - 6, "font-size": 12, fill: row.tight ? "#8a5a00" : "currentColor" }, row.label));
    const l = layout(row, inner);
    for (const s of l.segments) {
      const r = node("rect", { x: PAD + s.x, y, width: Math.max(s.w, 0), height: BAR, fill: s.colour, stroke: "#fff", "stroke-width": 0.5 });
      r.append(node("title", {}, t(NAMES[s.kind], { size: mm(s.mm) })));
      g.append(r);
    }
    g.append(node("rect", { x: PAD, y, width: l.travelW, height: BAR, fill: "none", stroke: row.tight ? COSTLY : "#333", "stroke-width": row.tight ? 2.5 : 1 }));
    const past = PAD + e.threshold * l.travelW;
    g.append(node("line", { x1: past, x2: past, y1: y - 2, y2: y + BAR + 2, stroke: "#333", "stroke-dasharray": "3 2" }));
    svg.append(g);
  });
  svg.append(
    node("text", { x: PAD, y: rows.length * ROW + 18, "font-size": 11, fill: "currentColor" },
      sentences(t("Box: the travel. Dashed line: {share}, past which points come off.", { share: pct(e.threshold) }), e.turned && t("The part is turned a quarter turn on the table."))),
  );
}
