// The ways to hold each setup (CamCraftLabs#1084), under the plan: for each setup the best way
// first, each with its reason from this part and the one thing to watch. The same words as the
// static page (the `holdways.*` texts of crates/machinability/src/text/en). Original code.

import { t } from "./i18n.js";

export const wayText = (w) => t("{name} ({reason}; watch: {watch})", w);

export const setupText = (side, ways) => t("Setup {side}. How to hold it: {ways}.", { side, ways: ways.map(wayText).join(t("; or ")) });

// The hints for the work in a setup (CamCraftLabs#1290; the `hints.*` texts): this many at once,
// as `hints::SHOWN`, and the rest behind one line that opens.
export const SHOWN = 3;

export const hintsText = (side, hints) => t("Setup {side}. Good to know: {hints}", { side, hints: hints.map((h) => h.text).join(" ") });

export const moreText = (n) => t("More hints: {n}", { n });

function hintsLine(doc, side, hints) {
  const li = doc.createElement("li");
  li.textContent = hintsText(side, hints.slice(0, SHOWN));
  const rest = hints.slice(SHOWN);
  if (rest.length) {
    const more = doc.createElement("details");
    const summary = doc.createElement("summary");
    summary.textContent = moreText(rest.length);
    more.append(summary, rest.map((h) => h.text).join(" "));
    li.append(more);
  }
  return li;
}

// Fills `list` with one line for each setup that has a way, and one for its hints; hidden when
// there is none.
// doc: the page's document (a stand-in in the tests); a: the analysis.
export function showHoldWays(doc, list, a) {
  const lines = (a?.setup_plan ?? []).flatMap((p, i) => {
    const ways = a.hold_ways?.[i] ?? [];
    const hints = a.setup_hints?.[i] ?? [];
    const out = [];
    if (ways.length) {
      const li = doc.createElement("li");
      li.textContent = setupText(p.side, ways);
      out.push(li);
    }
    if (hints.length) out.push(hintsLine(doc, p.side, hints));
    return out;
  });
  list.replaceChildren(...lines);
  list.hidden = lines.length === 0;
}
