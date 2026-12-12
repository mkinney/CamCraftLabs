// The findings list of a part with no findings (CamCraftLabs#337): the one-line headline, the
// checks that ran in a closed "What was checked (17 checks)" list, one per line, and "Not checked"
// as a link to the notes. The same words as the static page (crates/machinability/src/page.rs,
// summary::NO_PROBLEMS and summary::checks_label). Original code.

export const NO_PROBLEMS = "No problems found.";

export const checksLabel = (n) => `What was checked (${n} check${n === 1 ? "" : "s"})`;

const capital = (t) => t.charAt(0).toUpperCase() + t.slice(1);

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
  head.append(make("strong", "", NO_PROBLEMS));
  const box = make("details", "checks");
  const list = make("ul");
  list.append(...checks.map((c) => make("li", "", capital(c))));
  box.append(make("summary", "", checksLabel(checks.length)), list);
  const link = make("a", "", "notes below");
  link.href = "#notes";
  const not = make("p", "not-checked");
  not.append("Not checked: see the ", link, ".");
  li.append(head, box, not);
  return li;
}
