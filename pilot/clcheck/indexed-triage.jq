# Compares one indexed clean-case report with the pinned, reviewed finding list.
# Source: our own design; the report schema is crates/cl-check/src/report.rs.

def entry_key:
  [.source, .kind, .op, (.line | tostring), (.count | tostring)] | join("|");

def in_band($finding; $baseline):
  $finding.depth >= $baseline.depth_min
  and $finding.depth <= $baseline.depth_max;

def check_source($source):
  (.[0][$source].findings // [] | map(. + {source: $source})) as $actual
  | ($baseline[0].findings | map(select(.source == $source))) as $expected
  | ($actual | map(entry_key)) as $actual_keys
  | ($expected | map(entry_key)) as $expected_keys
  | ($actual_keys | sort) == ($expected_keys | sort)
    and ($actual_keys | unique | length) == ($actual_keys | length)
    and all(
      $actual[];
      . as $finding
      | (
          [
            $expected[]
            | select(
              .kind == $finding.kind
              and .op == $finding.op
              and .line == $finding.line
              and .count == $finding.count
            )
          ]
          | .[0]
        ) as $entry
      | $entry != null and in_band($finding; $entry)
    );

$baseline[0] as $baseline
| $baseline.case == .[0].case
  and $baseline.camcraft_commit == $camcraft_commit
  and all($baseline.findings[]; .source == "nc" or .source == "cl")
  and all($baseline.findings[];
    (.depth_min | type) == "number"
    and (.depth_max | type) == "number"
    and .depth_min < .depth_max)
  and .[0].errors == []
  and check_source("nc")
  and check_source("cl")
