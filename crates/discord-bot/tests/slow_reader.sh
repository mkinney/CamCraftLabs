#!/bin/sh
# Stands in for the STEP reader in tests/part_limit.rs. A part with the word HOLD makes it hang,
# with a child process that keeps its output open, as a reader held by a hostile part; their
# process ids go to the file $SLOW_READER_PIDS. Any other part gets the answer of fake_reader.sh.
if grep -q HOLD; then
    sleep 300 &
    echo "$$ $!" > "$SLOW_READER_PIDS"
    wait
else
    exec sh "$(dirname "$0")/fake_reader.sh"
fi
