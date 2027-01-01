// The direction of the checker's words on the page (CamCraftLabs#1106): Arabic and Hebrew go from
// right to left. The checker keeps the values inside its texts in
// their order (crates/findings/src/bidi.rs, `answer`); here each text gets its direction. Original
// code, without the page, so Node tests it.

const RTL = new Set(["ar", "fa", "he", "ur"]);

export const dirOf = (tag) => (RTL.has(String(tag).split("-")[0]) ? "rtl" : "ltr");

// A piece of the checker for the middle of an English line: with right-to-left letters it is set
// apart, so that a bracket or a second piece beside it does not change places. Else it is as it is.
const LETTERS = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/;
export const apart = (text) => (LETTERS.test(text) ? `\u2068${text}\u2069` : text);

// A text of the page's Arabic catalog with each run of Latin letters, numbers and units set apart, so that
// "6061-T6", "{seconds} s", "70 %" and "3 mm = R1.5" keep their order. A {value} alone is set apart where it is
// put in (i18n.js); the <1> marks stay as they are.
const ATOM = "(?:[A-Za-z0-9\u00b5\u03bc\u00b0%]|\\{\\w+\\})";
const JOIN = "[ .,/:;=+\u2212\u2013_\u00d7'&-]";
const RUN = new RegExp(`[+\u2212.-]?${ATOM}(?:${JOIN}*(?:${ATOM}|\\((?:${ATOM}|${JOIN})+\\)))*`, "g");
const LATIN = /[A-Za-z0-9\u00b5\u03bc\u00b0%]/;
const setRun = (run) => (LATIN.test(run.replace(/\{\w+\}/g, "")) ? `\u2066${run}\u2069` : run);
export const runsApart = (text) =>
  text.split(/(<\/?\d+\/?>)/).map((piece, i) => (i % 2 ? piece : piece.replace(RUN, setRun))).join("");

// The direction of an element with one text of the checker: "auto" looks at the first letter only, and
// "3 mm or more" in Arabic starts with the "mm".
export const textDir = (text) => (LETTERS.test(text) ? "rtl" : "auto");
