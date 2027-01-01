// The language of the result on the page (CamCraftLabs#1106): the score's words, the findings, their
// reasons and fixes come from the checker in the language of the list; the page's own labels are
// English. No native speaker has read the translations, so English is the start and the note says
// so. Original code; `select` and `note` are the page's elements, so Node tests it without a page.

import { speak } from "./bidi.js";

const KEY = "machinability-language";

const NOTE =
  "The result is a machine translation that no native speaker has checked. If it and the English differ, the English is right. The page's own labels are in English.";

// The parts of the page that show the checker's words.
export const RESULT_IDS = ["rotate", "verdict", "other-ways", "findings", "deductions", "fix-summary", "fix-lines"];

// Keeps the choice in `storage`, shows the note for a translation, and calls `changed` after a new
// choice. Gives `add(options)`: the options of a run with the language, and none for English.
// `words(text)` is the same for the status line, which is English around them.
export function createLanguage({ select, note, results }, storage, changed) {
  const tags = [...select.options].map((o) => o.value);
  const show = () => {
    note.hidden = select.value === "en";
    note.textContent = note.hidden ? "" : NOTE;
    for (const el of results) speak(el, select.value);
  };
  try {
    const kept = storage()?.getItem(KEY);
    if (tags.includes(kept)) select.value = kept;
  } catch {
    // Storage off (a private window, for example): English.
  }
  show();
  select.addEventListener("change", () => {
    try {
      storage()?.setItem(KEY, select.value);
    } catch {
      // Not kept; the choice still holds until the page is closed.
    }
    show();
    changed();
  });
  // The checker's words as a piece of an English line, marked with their language.
  const words = (text) => {
    const span = speak(select.ownerDocument.createElement("span"), select.value);
    span.textContent = text;
    return span;
  };
  return { words, add: (options) => (select.value === "en" ? options : { ...options, language: select.value }) };
}
