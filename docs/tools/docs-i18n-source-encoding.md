<!-- provenance: recovery for committed UTF-8 inputs in our docs translation CLI (#768); our own text. -->
# Repair a committed source encoding error

The translation pipeline reads source pages and app catalogues from the commit given by
`--ref`. When Git returns text that is not valid UTF-8, the command exits with status 2
and names the Git operation and object, for example `git show COMMIT:docs/page.md`.

Keep a backup before repairing the named file. Check its intended encoding in an editor,
convert it to UTF-8 without changing its meaning, and commit the repair. Retry with the
new commit as `--ref`. Editing only the working file cannot repair an older pinned commit.
Do not discard invalid bytes to make the command succeed; check the recovered text.

A source error stops the command; it does not repair or rewrite the source checkout.
An error discovered after processing has started can leave output from earlier pages or
languages. Keep previous output and inspect it before retrying. The diagnostic identifies
an encoding problem, not the intended encoding or the correctness of the translation.
