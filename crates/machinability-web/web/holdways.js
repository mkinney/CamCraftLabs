// The ways to hold each setup (CamCraftLabs#1084), under the plan: for each setup the best way
// first, each with its reason from this part and the one thing to watch. The same words as the
// static page (the `holdways.*` texts of crates/machinability/src/text/en). Original code.

export const wayText = (w) => `${w.name} (${w.reason}; watch: ${w.watch})`;

export const setupText = (side, ways) => `Setup ${side}. How to hold it: ${ways.map(wayText).join("; or ")}.`;

// Fills `list` with one line for each setup that has a way; hidden when there is none.
// doc: the page's document (a stand-in in the tests); a: the analysis.
export function showHoldWays(doc, list, a) {
  const lines = (a?.setup_plan ?? []).flatMap((p, i) => {
    const ways = a.hold_ways?.[i] ?? [];
    if (!ways.length) return [];
    const li = doc.createElement("li");
    li.textContent = setupText(p.side, ways);
    return [li];
  });
  list.replaceChildren(...lines);
  list.hidden = lines.length === 0;
}
