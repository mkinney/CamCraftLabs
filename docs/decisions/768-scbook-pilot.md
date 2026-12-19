---
issue: 768
summary: "SolidCraft book pilot: four guide pages in zh-CN, de and fr in Labs only, marked unofficial and not endorsed, MIT/Apache notice kept, SolidCraft's own app labels, CamCraft catalogue rows left out"
---

## CamCraftLabs#768 - a pilot translation of the SolidCraft book in Labs

**Decided.**

- *Where.* The pages, their memory and SolidCraft's licence files are in `pilot/scbook` of Labs. Nothing goes to SolidCraft or CamCraft: no push, issue, comment or PR there. SolidCraft is read at one commit with git only; CI fetches that commit read-only (trees only, blobs on demand).
- *Notice.* After the work-in-progress banner (768-page-additions.md), each page starts with: "Unofficial machine-translated PILOT of the SolidCraft book, for evaluation only. Not reviewed by a native speaker; not endorsed by SolidCraft. The English original is authoritative:" and a link to the same page on docs.solidcraft.io. The notice is translated once, like a segment; the link is a token, so the translator cannot change it, and the check fails a page that lost it while a segment is unreviewed. Every segment is `reviewed: no`.
- *Licence and name.* The book is MIT OR Apache-2.0; LICENSE-MIT, LICENSE-APACHE and NOTICE are copied unchanged next to the pages. LICENSE-BRAND is copied too: the name is used only to name the source (its point 2c), no logo or icon is copied, and the notice denies official status and endorsement (its point 3d).
- *App labels.* A bold label that SolidCraft's catalogue has is shown as SolidCraft shows it in the language. The catalogue is all that the app reads: `assets/locales/<lang>.json`, the files of `assets/locales/pending` and the shared messages of `crates/ui-text/locales`. The label is found by message id through the English messages, with SolidCraft's rule for several ids with one English text (the last translated one). Key names such as **Enter** are not labels: the app's *Enter* is a button of the number pad, in Chinese the word for "OK". `check` fails a page that does not show a label as the app does.
- *Glossary.* The SolidCraft rows and the shop glossary are enforced; CamCraft's catalogue rows (`*-camcraft.tsv`) are left out, because they name CamCraft's labels, not SolidCraft's.
- *Pages.* `introduction.md`, `guide/getting-started.md`, `guide/design-approach.md`, `guide/parameters.md`: 9,678 words, close to the 10,000 of the brief.

**Why.** The owner asked for a pilot of CamCraft and SolidCraft in Labs "without affecting sc nor cc" (CamCraftLabs#768). SolidCraft's brand licence allows naming SolidCraft but not suggesting that it endorses something; a machine translation that looks official would. A reader of a translated page must find the button that the app shows, so the labels come from the app's own catalogue, not from the translator.

**Dropped.**

- `guide/ui-tour.md` (8,202 words): the scope would have been 17,880 words.
- The notice under the first heading, as in the CamCraft pilot: the brief says each page starts with it.
- A separate tool for SolidCraft: a `--project` profile in `tools/docs-i18n` changes only the notice, the label catalogue and the glossary rows.
- Translating text in HTML blocks (picture alt text): the segmenter keeps HTML as it is; noted in the README.

**Cost to change.** A new notice text opens one segment per language again. Other pages are a `--page` each. Publishing any of it needs the owner, and anything that looks official needs SolidCraft's maintainers in writing (LICENSE-BRAND 3d).
