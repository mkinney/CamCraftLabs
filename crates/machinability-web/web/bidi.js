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
const LETTERS = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/;
export const apart = (text) => (LETTERS.test(text) ? `\u2068${text}\u2069` : text);

// The direction of an element with one text of the checker: "auto" looks at the first letter only, and
// "3 mm or more" in Arabic starts with the "mm".
export const textDir = (text) => (LETTERS.test(text) ? "rtl" : "auto");
