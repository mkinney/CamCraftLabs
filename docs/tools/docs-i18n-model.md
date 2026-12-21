<!-- Provenance: translator-attribution CLI validation for CamCraftLabs#768; our own text. -->
# Naming the translator in docs-i18n

`tools/docs-i18n/docs_i18n.py apply --model NAME` records the translator name
in each accepted translation-memory record. Give a nonblank UTF-8 name, such
as `--model 'translator version 2'`. Unicode names work and are stored exactly
as supplied, including surrounding spaces.

An empty or whitespace-only name, or a name containing an unpaired Unicode
surrogate (including a non-UTF-8 POSIX process argument), exits with code 2
before source, job or memory inputs are read. The diagnostic names `--model`
without echoing the invalid value. This also applies to `--dry-run`.
Correct the caller's model name or argument encoding and rerun the command.

This prevents invalid attribution from reaching a UTF-8 memory save. Existing
memory records are unchanged; their attribution is not validated by this CLI
check. A valid name remains a caller claim and does not prove model identity,
translation quality or native review. Other save failures and multiple pages
remain outside this argument check.
