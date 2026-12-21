---
issue: 711
summary: "Rubber process diagnostics, hardness and undercut findings use stable English catalog ids; the mold refusal is looked up at call time"
---

## CamCraftLabs#711 - Rubber process text in the catalog

**Decided.** The text in `mold/src/rubber.rs` uses `rubber.*` ids in the
existing English catalog. The three common input errors reuse `check.*` ids.
Named placeholders preserve the existing displayed values. Like the rotational
process, rubber exposes `make_refused()` instead of the English `MAKE_REFUSED`
constant, so the refusal can use the selected language at call time. English
is still selected by the existing language function, with English fallback.

**Why.** The Moldability panel receives hardness and undercut finding text and
rubber errors from this crate. Moving only the panel's labels leaves these
messages untranslated. This step preserves the English wording and all checks,
thresholds, severity and source records. The old constant had only internal test
callers in this repository; those now use the function.

**Dropped.** No translated text is invented, and no host locale API is assumed.
Keeping the refusal as an English constant would bypass future language lookup.
The geometric checks in `rubber_knife.rs` and `rubber_part.rs` remain a later
catalog migration, as do the remaining casting and shared rule/data messages.

**Cost to change.** External callers of the old constant must call the function.
Translations need these ids and the same named placeholders. The existing
catalog scan now covers `rubber.rs`; regression tests preserve the diagnostic
wording and check rendered rubber findings for unfilled placeholders.

**Fold-in.** Target the mold analysis crate and the plugin's existing catalog
integration together. No new dependency. A future CamCraft issue can request
this rubber text migration after the shared catalog integration is accepted.
