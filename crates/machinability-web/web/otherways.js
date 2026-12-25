// Another way to make the part (CamCraftLabs#1296), above the findings: the most useful advice can be
// "do not mill this". The checker sees the shape and gives the words (other_ways of the crate), in
// the language of the result; when milling is right there are none and the box is away. Original code.

// The boxes of the settings that say which machines are there: `own-<word>` for each of the words
// of `other_ways::OWN`, in its order.
export const OWN = ["mill", "lathe", "press", "vise", "saw", "waterjet", "laser", "printer"];

export const ownWords = (get) => OWN.filter((word) => get(`own-${word}`).checked);

// Fills `box` with a heading and one paragraph for each way; hidden when there is none.
// doc: the page's document (a stand-in in the tests); r: the checker's answer, or null.
export function showOtherWays(doc, box, r) {
  const { heading = "", ways = [] } = r?.other_ways ?? {};
  const make = (tag, text) => {
    const e = doc.createElement(tag);
    e.textContent = text;
    return e;
  };
  const paragraph = (w) => {
    const p = doc.createElement("p");
    p.append(make("strong", w.what), ` ${w.rest}`);
    return p;
  };
  box.replaceChildren(...(ways.length ? [make("h3", heading), ...ways.map(paragraph)] : []));
  box.hidden = ways.length === 0;
}
