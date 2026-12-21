---
issue: 768
summary: "Require nonblank UTF-8 translator attribution before apply reads inputs"
---

## CamCraftLabs#768 - Translator attribution at the apply boundary

**Decided.** `docs_i18n.py apply` requires a nonblank UTF-8 `--model` value,
including in dry runs. Invalid values return exit 2 before opening the source,
answers or memory. The error identifies the argument without printing its
value. Valid Unicode and surrounding whitespace are retained verbatim.
Existing records and the memory schema are unchanged.

**Why.** The model field supplies translator provenance. An empty or
whitespace-only value loses that information. On POSIX, non-UTF-8 argument
bytes become lone surrogates; accepting one can truncate an existing memory
page when its UTF-8 save fails. A regression using a real process argument
reproduces this data loss against the original implementation.

**Dropped.** Silently trimming, replacing invalid characters or inventing a
translator name would alter attribution. Relying only on a failed save is too
late. Validating historical model fields would change memory compatibility
and is outside this CLI fix. This does not authenticate translator identity
or confer native-review approval.

**Cost to change.** Callers that supplied blank or malformed names must name
their translator with valid text. Other save failures remain possible; this
argument check does not make writes transactional. No dependency is added.

**Fold-in.** Target CamCraft's documentation translation tooling if that
pipeline is accepted. Draft CamCraft issue: "Require nonblank UTF-8 model
attribution before importing docs translations; retain memory on invalid
CLI input." Port the CLI guard, regression fixtures and usage note under
CamCraft's rules, with its maintainer deciding acceptance.
