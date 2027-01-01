// The catalogs of this page's words (CamCraftLabs#1676), one for each language of the list but English: only
// the chosen one is fetched. scripts/page-text/page_texts.py makes the files when the page is built. Each
// fetch names its file, so the page scan sees every request. Original code.

export const CATALOGS = {
  ar: () => fetch("page-ar.json", { cache: "no-cache" }),
  bg: () => fetch("page-bg.json", { cache: "no-cache" }),
  cs: () => fetch("page-cs.json", { cache: "no-cache" }),
  da: () => fetch("page-da.json", { cache: "no-cache" }),
  de: () => fetch("page-de.json", { cache: "no-cache" }),
  es: () => fetch("page-es.json", { cache: "no-cache" }),
  fi: () => fetch("page-fi.json", { cache: "no-cache" }),
  fr: () => fetch("page-fr.json", { cache: "no-cache" }),
  hi: () => fetch("page-hi.json", { cache: "no-cache" }),
  hu: () => fetch("page-hu.json", { cache: "no-cache" }),
  it: () => fetch("page-it.json", { cache: "no-cache" }),
  ko: () => fetch("page-ko.json", { cache: "no-cache" }),
  nl: () => fetch("page-nl.json", { cache: "no-cache" }),
  no: () => fetch("page-no.json", { cache: "no-cache" }),
  pl: () => fetch("page-pl.json", { cache: "no-cache" }),
  pt: () => fetch("page-pt.json", { cache: "no-cache" }),
  ro: () => fetch("page-ro.json", { cache: "no-cache" }),
  ru: () => fetch("page-ru.json", { cache: "no-cache" }),
  sv: () => fetch("page-sv.json", { cache: "no-cache" }),
  tr: () => fetch("page-tr.json", { cache: "no-cache" }),
  uk: () => fetch("page-uk.json", { cache: "no-cache" }),
  ja: () => fetch("page-ja.json", { cache: "no-cache" }),
  "zh-CN": () => fetch("page-zh-CN.json", { cache: "no-cache" }),
};
