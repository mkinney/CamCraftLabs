<!-- provenance: plan for the full translation of CamCraft's docs (CamCraftLabs#768); our own text, from the pilot's numbers and CamCraft's site sources. -->
# Plan: CamCraft's docs in all glossary languages

A proposal. Nothing goes to CamCraft until the owner and CamCraft's maintainer agree (CamCraftLabs#768).

## Size and estimate

CamCraft at `1a74f4d42a`: `site/content` 142,978 words, `docs/user-guide` 11,677, `docs/tester-kits` 4,662. Together 159,317, about 160,000. The pipeline splits all 77 pages today.

From the pilot's mean, USD 1.43-1.84 and 8.6 minutes per 10,000 words:

| Languages (N) | Words | List price, USD | Translator time |
|---:|---:|---:|---:|
| 1 | 160,000 | 23-29 | 2.3 h |
| 3 (pilot languages) | 480,000 | 69-88 | 7 h |
| 23 (the glossary's target languages) | 3,680,000 | 526-677 | 53 h |
| 30 | 4,800,000 | 686-883 | 69 h |

Formula: 160,000 words x N = USD 23-29 x N and 2.3 h x N. The time is the sum over all translators; with ten at the same time, 30 languages take about 7 hours.

What can move it: the three pilot languages differ by a third in cost (German is the dearest); scripts such as Hindi, Thai or Georgian were not measured and can take more tokens; a second pass by a second model would about double it. Native review is not in these numbers and is the larger effort.

After the first run only changed segments are translated.

## Order

1. **zh-CN, de, fr**: the pilot languages. zh-CN first: it is the only language in which the app itself speaks (`assets/i18n/zh-CN.toml`), so the labels in the docs match the screen.
2. **ja, es, sv, ro, nl**: more than 140 terms with a checked source each; ja, sv, ro and nl have a native reviewer in the glossary work.
3. **da, it, pt, ko, ar, fi**: 100 to 141 terms.
4. **The others**, when their glossary has grown: below about 60 checked terms the glossary check sees too little. Until then a page in such a language is a plain machine translation.

Within a language: getting started and the user guide first, then operations, then the reference and developer pages.

## The site

`site/` is built with **Zola** (0.23.6 in the release workflow), not Hugo. Read in the sources:

- `config.toml` has `default_language = "en"` and no other language. `base.html` has a fixed `<html lang="en">`, fixed English menu and footer texts, and loads the search index of the default language only.
- The guide navigation lists the pages of `guide/_index.md`, so it needs the translated section of the page's language.
- 346 lines have an internal `@/...` link. Each must lead to the page of the same language where there is one.

Needed in CamCraft, as one PR of its own before any text:

1. A `[languages.<tag>]` table per language. As we know Zola, it expects `page.<tag>.md` next to `page.md`, not the `content/<lang>/` folder of the issue. `build --layout suffix` writes that form. **Not tested: we have not built the site with a second language.** Do that first.
2. A language switch in the header, from the translations that Zola knows for the page. A page with no translation links to the English one.
3. `lang` from the page, and menu, footer and search texts per language.
4. `@/` links to the translated page. The pipeline keeps links unchanged, so this is a step after `build`. `check` already finds an anchor that the translated page does not have.
5. Fonts and right-to-left layout for ar, fa and he: not looked at.

**The notice.** The pipeline puts a quote at the top of each page with an unreviewed segment: this is a machine translation, no native speaker has checked it, the English page is right if they differ. It is translated with the page and disappears when all segments are reviewed. On the site it can become a template element. `--target project` leaves out the work-in-progress banner of the preview and points the "Suggest a change" links to CamCraft's own files.

## Before the full run

1. CamCraft decides: which languages, who reviews, and if unreviewed pages go live with the notice.
2. Add the missing wire EDM and software words to the glossary, and the senses that pushed a wrong word (`blind`, `entry`, `compensation`).
3. Have a native reader read one pilot page per language. The pilot has no such reading, and the check does not see a wrong meaning.
4. Choose how jobs run: agents as in the pilot, or an API client (a small separate tool; it needs a key and a decision).
5. Two app labels to look at in zh-CN: the catalogue shows `Setup` as 设置 and `Setups` as 装夹, so the docs show both.
