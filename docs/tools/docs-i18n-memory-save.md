# Saving translation memory

For #768, the docs translation CLI writes each changed JSONL memory page to a
private temporary file beside its destination, flushes and syncs the completed
file, then replaces the destination. An encoding, write or replacement failure
leaves that page's previous file intact and removes the temporary file during
normal exception handling. Existing file permission bits are retained; new
files start with private permissions.

Use the existing `tools/docs-i18n/docs_i18n.py apply` and `review` commands.
After a save error, correct the reported input or filesystem problem and retry.
Unchanged pages are not replaced. Records, review states and ordering use the
existing memory format.

The guarantee is per page. Applying several pages or languages is not a
transaction: earlier pages may already have been saved. Abrupt termination can
leave a hidden `.memory-*` temporary file; it is not loaded as memory. Directory
entries are not synced, so this does not guarantee persistence after power loss.
Replacement updates the destination entry (including a symlink entry), rather
than writing through a symlink. ACLs and extended attributes are not copied.
