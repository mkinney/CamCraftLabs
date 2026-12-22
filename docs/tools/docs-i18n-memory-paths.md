<!-- Provenance: docs-i18n memory-directory validation and our synthetic CLI regressions (CamCraftLabs#768). -->
# Choose a translation-memory directory

`--memory` names the parent of the language folders. For example, with records
at `translations/de/themes.jsonl`, use `--memory translations --lang de`.

If that parent or the selected language path exists as a file or a dangling
symbolic link, the command returns status 2 and names the invalid path. Previously
these paths could be treated as empty memory; `build` could then replace existing
translated pages with English fallback. The selected language now refuses the
invalid memory before writing its pages, jobs, report or memory.

Correct `--memory` to point to the parent directory, or restore the language
directory from your saved memory, then repeat the command. Preserve an unexpected
file for inspection rather than deleting it. If a previous build already replaced
pages, rebuild them from the restored memory and run `check` again.

A missing directory still means a first translation run; an empty directory is
also valid. Symbolic links to existing directories remain supported. A missing
but misspelled path cannot be distinguished from a new memory. Commands with
several languages may have completed earlier languages before a later one fails;
this change does not make an entire invocation transactional.
