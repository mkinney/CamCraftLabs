---
issue: 834
summary: "the moldability plugin repository also ships the three issue forms (`bug`, `idea`, `config`), so its issues get a kind label like those of the other Labs release templates"
---

## CamCraftLabs#834 - the moldability release template ships issue forms

**Decided.** `release/solidcraft-moldability/repo/.github/ISSUE_TEMPLATE/` holds `bug.yml`
(label `bug`), `idea.yml` (label `enhancement`) and `config.yml` (a link to the browser page), and
`repo_files.EXTRAS["moldability"]` allows them. This adds three public files to
`mkinney/solidcraft-moldability` at its next release.

**Why.** The machinability and Make Parametric templates already ship these forms
(CamCraftLabs#222, CamCraftLabs#742). Without them an issue in the moldability repository has no
kind label. The forms hold no private data and ask only for what the other plugins' forms ask.

**Dropped.** Adding the files to the plugin repository by hand: `refresh()` removes a file that
the template does not have. Moving the forms to `CORE`: each plugin's text differs.

**Cost to change.** Remove the files from the template and from `EXTRAS`; the next release removes
them from the repository.
