# Moving Moldability text into the catalog

Run `cargo test --locked -p mold --test catalog` to check the catalog migration.
The test discovers pending source modules from individual files in
`crates/mold/tests/catalog_pending/`. Each filename is `<module>.rs.txt`;
its contents explain why the exemption remains. `README.md` is ignored and
keeps the directory present after the last migration. The test refuses non-files,
unexpected filename suffixes, missing source modules and stale exemptions
whose source no longer contains display text.

When moving a module's display text, remove only its exemption file. Do not
edit a central exemption array. The existing tests still check that every
catalog id is defined and used and that migrated modules contain no display
text. A new source module has no exemption by default.

English catalog entries and their assembly still use the existing layout;
this change removes only the shared pending-module array. It changes no
findings, translations, locale selection or native-review status.
