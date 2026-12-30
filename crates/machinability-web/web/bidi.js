// The direction of the checker's words on the page (CamCraftLabs#1106): Arabic and Hebrew go from
// right to left, the page's own English does not. The checker keeps the values inside its texts in
// their order (crates/findings/src/bidi.rs, `answer`); here each text gets its direction. Original
// code, without the page, so Node tests it.

const RTL = new Set(["ar", "fa", "he", "ur"]);

export const dirOf = (tag) => (RTL.has(String(tag).split("-")[0]) ? "rtl" : "ltr");

// Marks `e` with the language of its words and their direction.
export function speak(e, tag) {
  e.lang = tag;
  e.dir = dirOf(tag);
  return e;
}

// A piece of the checker for the middle of an English line: with right-to-left letters it is set
// apart, so that a bracket or a second piece beside it does not change places. Else it is as it is.
export const apart = (text) => (/[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/.test(text) ? `\u2068${text}\u2069` : text);
