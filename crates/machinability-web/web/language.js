// The language of the whole page (CamCraftLabs#1676; before, of the result only, CamCraftLabs#1106): the list
// at the top, the first choice, and the one catalog that is loaded. The first visit takes ?lang= of the
// address, then the choice kept on this computer, then the browser's languages, then English. English loads
// nothing. The findings come from the checker in the same language. Original code; the elements, the storage
// and the catalogs are given, so Node tests it without a page.

import { dirOf } from "./bidi.js";
import { rewrite, setWords, t } from "./i18n.js";

// One key for the pages of the site, as for the theme: a choice on one of them holds on the other.
export const KEY = "machinability-language";

// The language that an address names, or null.
export const sharedLanguage = (search) => new URLSearchParams(search).get("lang")?.trim() || null;

// The address `address` (a path and its query) with the language `tag` in it; what else it has stays as it is.
export function withLanguage(address, tag) {
  const [path, search = ""] = address.split("?");
  const parts = search.split("&").filter((p) => p && !/^lang(=|$)/.test(p));
  if (tag) parts.push(`lang=${encodeURIComponent(tag)}`);
  return parts.length ? `${path}?${parts.join("&")}` : path;
}

// The first of `wanted` (tags such as de-AT, in the order of preference) that the page has, as the page's tag.
export function pick(wanted, tags) {
  for (const want of wanted) {
    const low = String(want ?? "").toLowerCase();
    const same = tags.find((tag) => tag.toLowerCase() === low);
    if (same) return same;
    const first = low.split("-")[0];
    // The page's Chinese is simplified: a reader of traditional Chinese gets the next language.
    if (first === "zh" && !/^zh(-hans)?(-(cn|sg))?$/.test(low)) continue;
    const base = { nb: "no", nn: "no", zh: "zh-CN" }[first] ?? first;
    if (tags.includes(base)) return base;
  }
  return "en";
}

// ui: {select, note, root}: the list (its options have the tag as value and as `lang`), the line on the
// translation, and <html>. catalogs: tag -> a function that fetches its catalog. page: {search(), languages,
// storage(), keep(tag)}: keep() puts a choice in the address. show(): writes the page's own texts.
// changed(): after each change, for what the checker says. Gives {tag(), ready}.
export function createLanguage({ select, note, root }, catalogs, { search, languages, storage, keep }, show, changed) {
  const tags = [...select.options].map((o) => o.value);
  let now = "en";
  let asks = 0; // a newer choice replaces one that is still loading

  const kept = () => {
    try {
      return storage()?.getItem(KEY);
    } catch {
      return null; // storage off (a private window, for example)
    }
  };

  async function use(tag) {
    const mine = (asks += 1);
    let catalog = {};
    if (tag !== "en") {
      try {
        const answer = await catalogs[tag]();
        if (!answer.ok) throw new Error(`HTTP ${answer.status}`);
        catalog = await answer.json();
      } catch (e) {
        if (mine !== asks) return;
        select.value = now;
        note.hidden = false;
        note.textContent = t("The texts of this language did not load ({error}). The page stays in the language before.", { error: e.message });
        return;
      }
    }
    if (mine !== asks) return;
    const before = now;
    now = tag;
    setWords(tag, catalog);
    select.value = tag;
    root.lang = [...select.options].find((o) => o.value === tag).lang || tag;
    root.dir = dirOf(tag);
    note.hidden = tag === "en";
    if (before === "en" && tag === "en") return;
    show();
    rewrite();
    await changed();
  }

  select.addEventListener("change", () => {
    try {
      storage()?.setItem(KEY, select.value);
    } catch {
      // Not kept; the choice still holds until the page is closed.
    }
    keep(select.value);
    return use(select.value);
  });
  const ready = use(pick([sharedLanguage(search()), kept(), ...languages], tags));
  return { tag: () => now, ready };
}
