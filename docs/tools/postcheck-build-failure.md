# Checker build failed

The [comparison harness](../../harness/postcheck-rs274/run.sh) builds the checker
before running it. If Cargo fails, the harness returns status 2 and prints
`checker build failed (exit N)` with this guide's path. Cargo's own diagnostics
appear before that message. The checker, interpreter and comparison have not run.

Read the Cargo diagnostics and fix the reported problem, such as a missing Rust
toolchain, unavailable dependency or insufficient build storage. Run the harness
again with a **different fresh output path**. The failed run retains its
`programs.txt` and empty `postcheck` directory; its reserved output cannot be reused.
No comparison report or interpreter evidence is produced by this failed build.

This diagnostic covers the Cargo build stage only. A successful build can still
be followed by checker, interpreter or report-writing errors. It does not validate
G-code or establish agreement between the two tools.
