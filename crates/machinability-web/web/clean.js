// The findings list of a part with no findings (CamCraftLabs#337): the one-line headline, the
// checks that ran in a closed "What was checked (17 checks)" list, one per line, and "Not checked"
// as a link to the notes. The same words as the static page (crates/machinability/src/page.rs,
// summary::no_problems and summary::checks_label). Original code.

import { capital, mark, rich, t, tn } from "./i18n.js";

export const NO_PROBLEMS = mark("No problems found.");

export const checksLabel = (n) => tn(n, "What was checked ({n} check)", "What was checked ({n} checks)");

// What a check met and could not measure (CamCraftLabs#1618), above the list with or without
// findings, so that "No problems found." does not stand alone. list: its <ul>; said: the analysis's
// `not_measured`, in the language of the page.
export function showNotMeasured(doc, list, said) {
  list.replaceChildren(
    ...said.map((text) => {
      const li = doc.createElement("li");
      li.textContent = text;
      return li;
    }),
  );
  list.hidden = said.length === 0;
}

// doc: the page's document (a stand-in in the tests); checks: the analysis's `checks`.
export function cleanItem(doc, checks) {
  const make = (tag, cls = "", text = "") => {
    const e = doc.createElement(tag);
    if (cls) e.className = cls;
    if (text) e.textContent = text;
    return e;
  };
  const li = make("li", "none");
  const head = make("p", "clean");
  head.append(make("strong", "", t(NO_PROBLEMS)));
  const box = make("details", "checks");
  const list = make("ul");
  list.append(...checks.map((c) => make("li", "", capital(c))));
  box.append(make("summary", "", checksLabel(checks.length)), list);
  const link = make("a");
  link.href = "#notes";
  const not = make("p", "not-checked");
  not.append(...rich("Not checked: see the <1>notes below</1>.", [link]));
  li.append(head, box, not);
  return li;
}
