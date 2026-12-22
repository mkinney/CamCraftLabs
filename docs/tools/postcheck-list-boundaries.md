# Program list boundaries in the postcheck comparison

Run `sh harness/postcheck-rs274/run.sh PROGRAM_ROOT LIST FRESH_OUTPUT linuxcnc`
to check a selection against the external rs274 interpreter.

The list is UTF-8, with one relative program path per LF-delimited entry. Empty
entries and entries starting with `#` are ignored. A final LF is optional.
Other characters, including carriage returns and form feeds, belong to filenames;
use LF line endings when preparing ordinary lists. Filenames containing LF cannot
be represented. The comparison command and lane archive extractor use the same
boundaries as the runner (including the GRBL archive lane).

This does not establish machine safety; comparison differences remain diagnostic.
