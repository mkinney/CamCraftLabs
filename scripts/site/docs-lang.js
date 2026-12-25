// The languages of the reader's browser first, on /docs/ and /docs/guide/ (CamCraftLabs#1336). Our own code.
// It only changes the order of what the page has: the links of those languages move to the start of the list, and the
// work-in-progress note in the first of them moves above the English one. It opens no page, sends nothing and stores
// nothing. Without it the page is complete, in its own order. The class docs-wait (docs.css) keeps the text out of the
// layout until the order is right, so that nothing moves under the reader's finger. Text that is only invisible has a
// place already: when the page comes in parts, the new order would move it (CamCraftLabs#1354).
(() => {
  // Codes that browsers send for a language that the site names otherwise.
  const SAME = { no: "nb", nn: "nb", iw: "he", in: "id" };

  // The language of `offered` that fits the browser's `tag` best, or undefined.
  function best(tag, offered) {
    const [first, ...rest] = tag.toLowerCase().split("-");
    const base = SAME[first] ?? first;
    const same = offered.filter((o) => o.toLowerCase().split("-")[0] === base);
    let near = "";
    if (base === "zh" && !rest.includes("hans") && rest.some((r) => ["hant", "tw", "hk", "mo"].includes(r))) near = "zh-TW";
    if (base === "pt" && rest.length > 0 && !rest.includes("br")) near = "pt-PT";
    return same.find((o) => o.toLowerCase() === tag.toLowerCase()) ?? same.find((o) => o === near) ?? same[0];
  }

  function chosen(offered) {
    return [...new Set((navigator.languages ?? []).map((tag) => best(tag, offered)).filter(Boolean))];
  }

  function arrange() {
    const list = document.querySelector(".docs-pick");
    if (list) {
      const items = new Map([...list.children].map((li) => [li.querySelector("a").hreflang, li]));
      for (const lang of chosen([...items.keys()]).reverse()) {
        const li = items.get(lang);
        const note = document.createElement("span");
        note.className = "docs-note";
        note.lang = "en";
        note.textContent = "your browser's language";
        li.classList.add("docs-yours");
        li.append(note);
        list.prepend(li);
      }
    }
    const top = document.querySelector(".docs-wip");
    const notes = new Map([...document.querySelectorAll("#docs-others p[lang]")].map((p) => [p.lang, p]));
    const [lang] = chosen([...notes.keys()]);
    if (top && lang) top.prepend(notes.get(lang));
  }

  const root = document.documentElement;
  function start() {
    try {
      arrange();
    } finally {
      root.classList.remove("docs-wait");
    }
  }

  if (document.readyState === "loading") {
    root.classList.add("docs-wait");
    document.addEventListener("DOMContentLoaded", start);
  } else start();
})();
