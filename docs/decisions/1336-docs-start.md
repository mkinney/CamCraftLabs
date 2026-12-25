---
issue: 1336
summary: "The full CamCraft guide replaces the CamCraft pilot pages on the Labs site: their old addresses go on to it; the start pages show the warning in English and in the reader's language above the languages, the others below"
---

## CamCraftLabs#1336 - The full guide first, and the pilot's addresses go on to it

**Decided.** The issue asks for it; this file records how.

- The CamCraft pilot pages (`/docs/camcraft/...`) are no longer published where the full guide has the same page. The old
  address holds a small page with `http-equiv="refresh"` and a link. It keeps the warning, the "not reviewed" notice,
  noindex and "Suggest a change".
- `/docs/` and `/docs/guide/` show the work-in-progress warning in English on top and in the other languages below the list
  of the languages. The full "Unofficial" notice is below that list too, because on a phone it filled the first screen; the
  line above the list says "Unofficial and machine translated. No native speaker has reviewed it." A script moves the line in the language of the reader's browser to the top. On every other page the
  rule of [768-docs-site.md](768-docs-site.md) stays: the banner first, in the language of the page and in English.
- The script reads `navigator.languages` in the browser. It opens no page, stores nothing and sends nothing.

**Why.** Two copies of one page split its readers and its reports. A list of warnings in all languages came before the
languages, so on a phone nobody saw a link.

**Dropped.**
- `_redirects` of Cloudflare Pages: a 301 keeps the `#part`, but it works on that host only, and neither CI nor the
  preview artifact of a pull request can show that it works.
- A jump to the language of the browser: the issue rules it out.

**Cost to change.** `docs_moved.py` alone makes the old addresses. Without its call in `docs_full.py` the pilot pages are
back as they were, because `docs_site.py` still builds them first.
