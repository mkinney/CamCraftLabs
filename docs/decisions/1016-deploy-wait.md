---
issue: 1016
summary: "The site deploy waits for the build commit on status/, which shows it whole; the home page shows a short one"
---

## CamCraftLabs#1016 - which page the deploy waits on

**Decided.** The wait step of `labs-site.yml` reads `status/`. That page carries the banner with the
whole commit. The home page has shown only a short commit since CamCraftLabs#997, so the step never
found it: each deploy went live and then failed, and the checks after it did not run.

**Dropped.** The whole commit on the home page: visitors have no use for it. A search for the short
commit: a second place would then decide how long the short form is.
