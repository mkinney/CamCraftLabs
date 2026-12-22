# Repair a translation memory encoding error

The translation CLI reads memory files as UTF-8. If decoding fails, it returns
status 2 and names the memory file with `memory file is not valid UTF-8`.
Loading stops before jobs, translated pages or memory updates are written for
that language. This diagnostic does not identify a byte offset or validate any
other records in the file.

Keep a backup of the named file. Restore it from a known good version, or open it
in an editor using its actual encoding and save it as UTF-8. Do not discard
undecodable bytes: they may be part of a translation. Keep each JSON record on
its own line, then rerun the original command. If another validation error is
reported, correct that error before applying answers or building pages.

This is a per-language load check. A command requesting several languages may
have completed earlier languages before encountering the damaged file.
