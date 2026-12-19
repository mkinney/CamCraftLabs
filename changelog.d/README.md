# Changelog fragments

Add user-facing plugin changes to `machinability/<issue>-<slug>.md` or
`moldability/<issue>-<slug>.md`. Each file contains Markdown bullets, without
headings. Different issues add different files. Do not edit another issue's
fragment. Existing changelogs remain the release history.

Assemble a release input (Python standard library only):

```sh
python3 -I scripts/fragments/assemble.py machinability --out target/machinability-CHANGELOG.md
python3 -I scripts/fragments/assemble.py moldability --out target/moldability-CHANGELOG.md
```

The command preserves existing Unreleased entries and all historical releases.
Fragments appear in filename order. It writes a separate output and never
consumes or removes fragments. At release cut, the maintainer moves the assembled
Unreleased entries into the version section and removes the included fragments
in the same PR. Until the release workflows consume this command, pass that
assembled input to the existing release preparation process explicitly.

This is the first part of CamCraftLabs#695. The decision index and plugin rule
registries still use the existing layout; open PR refreshes remain pending.
