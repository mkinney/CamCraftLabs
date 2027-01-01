// The findings list of a part with no findings (CamCraftLabs#337): the one-line headline, the
// checks that ran in a closed "What was checked (17 checks)" list, one per line, and "Not checked"
// as a link to the notes. The same words as the static page (crates/machinability/src/page.rs,
// summary::no_problems and summary::checks_label). Original code.

import { speak } from "./bidi.js";

export const NO_PROBLEMS = "No problems found.";

export const checksLabel = (n) => `What was checked (${n} check${n === 1 ? "" : "s"})`;

// Turkish writes the capital of "i" with its dot, so the language decides.
const capital = (t, language) => t.charAt(0).toLocaleUpperCase(language) + t.slice(1);

// What a check met and could not measure (CamCraftLabs#1618), above the list with or without
// findings, so that "No problems found." does not stand alone. list: its <ul>; said: the analysis's
// `not_measured`, in the analysis's language.
export function showNotMeasured(doc, list, said, language) {
  list.replaceChildren(
    ...said.map((text) => {
      const li = doc.createElement("li");
      li.textContent = text;
      return li;
    }),
  );
  if (language) list.lang = language;
  list.hidden = said.length === 0;
}

// doc: the page's document (a stand-in in the tests); checks: the analysis's `checks`, which can be in
// another language than the page's own words (CamCraftLabs#1107); language: its tag.
export function cleanItem(doc, checks, language = "en") {
  const make = (tag, cls = "", text = "") => {
    const e = doc.createElement(tag);
    if (cls) e.className = cls;
    if (text) e.textContent = text;
    return e;
  };
  const english = (e) => speak(e, "en");
  const li = make("li", "none");
  const head = english(make("p", "clean"));
  head.append(make("strong", "", NO_PROBLEMS));
  const box = make("details", "checks");
  const list = make("ul");
  list.append(...checks.map((c) => make("li", "", capital(c, language))));
  box.append(english(make("summary", "", checksLabel(checks.length))), list);
  const link = make("a", "", "notes below");
  link.href = "#notes";
  const not = english(make("p", "not-checked"));
  not.append("Not checked: see the ", link, ".");
  li.append(head, box, not);
  return li;
}
