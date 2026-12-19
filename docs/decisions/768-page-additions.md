---
issue: 768
summary: "Translated pages: a preview starts each page with a work-in-progress banner in its language and English and sends feedback to a Labs issue form; `--target project` drops the banner and links the project's own files"
---

## CamCraftLabs#768 - banner, footer and index of a translation preview

**Decided.**

- *Banner.* In a preview each page and the index start with a banner in the page's language and in English: work in progress, not the official documentation, with a link to the same page of the official docs. For CamCraft that is the file on GitHub, because `docs/user-guide` is not on its site; for SolidCraft it is the page on docs.solidcraft.io. It stays when every segment is reviewed. After front matter it is the first text.
- *Footer.* Two links, "fix the translation" and "fix the English text". In a preview both open `.github/ISSUE_TEMPLATE/docs-feedback.yml` of Labs (label `docs-feedback`) with the page, the language and the commit of the English text filled in. The reader adds the paragraph. Nothing reaches CamCraft or SolidCraft.
- *Target.* `--target labs` is the default, so a page without the banner needs a deliberate choice. `--target project` is for the project's own repository: no banner, no index, and the links open the GitHub editor on its files.
- *Checks.* `build` fails when a text has no translation. `check` fails a page whose banner is not first or whose footer is missing or names another page or commit, then compares the rest of the page with the English one as before.
- *App labels.* The build replaces only a bold text that is an app label in the English segment. Before this, a German word spelled like an English label (**Design**) was replaced by the app's German label.

**Why.** The owner asked for both on 2026-12-19 (CamCraftLabs#768). A machine translation that is taken for the official docs can mislead a machinist, and SolidCraft's brand licence does not allow a page that looks endorsed.

**Dropped.**

- A site theme for the banner: there is no preview site, and a text in the page is also seen on GitHub.
- mdBook's `edit-url-template` for the footer: it gives one link to one file, not two.

**Cost to change.** A new banner or footer text opens one segment per language. A new commit of the English pages changes each footer, with a new build and no translation. Publishing a preview needs the owner.
