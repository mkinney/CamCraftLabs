# Calling Moldability from another tool

Moldability's `check` and `fix-draft` entries may be called by other plugins or
SolidCraft scripts. This contract starts with
0.3.4 (CamCraftLabs#984); 0.3.3 and older have no `schema`. Reject absent or unsupported
schema numbers. Schema **1** applies to the entry result, inside SolidCraft's
`result` envelope. It versions the reply, independently of the plugin version.

## Check

| Field | Type and meaning |
| --- | --- |
| `schema` | integer, 1 |
| `rating.verdict` | `ready`, `costly`, or `cannot_be_made` |
| `rating.score` | integer 0–100, or null for `cannot_be_made` |
| `rating.text` | display string; never parse it |
| `finding_count` | integer, length of `findings` |
| `findings` | array of the records below |

`cannot_be_made` means an unsafe or will-fail finding exists under the selected
process, material and settings. `ready` is the check's result, not a guarantee
of safe tooling or a manufactured part. A normal panel refusal instead returns
`schema: 1`, `checked: false`, `error` and `what_to_do` strings, with no rating.
Host failures return a command error, not a schema reply.

`check` reads each body where it stands in the design, also in a component that is moved or
turned (CamCraftLabs#1382). Up to 0.3.10 the findings of a part in a moved component were at its
place before the move. A part that is placed more than once is checked one time, under its own name:
`bodies_left_out`, an array of body names, has its copies, and is empty when there are none.

Each finding has:

| Field | Type and meaning |
| --- | --- |
| `rule_id` | stable rule identifier string |
| `severity` | `unsafe`, `will_fail`, `costly`, or `note` |
| `what` | display string describing the problem |
| `where` | display string or null |
| `at` | three numbers in mm in the design frame, or null |
| `faces` | array of matched SolidCraft face-name strings; may be empty |
| `row` | opaque panel selection id string or null; valid for this check only |
| `measured`, `limit` | strings with units, or null; display values, not numeric APIs |
| `fix` | first suggested advice string, or null |

Other check fields (settings, counts, hints, hinges) remain available but are
outside this contract. Consumers ignore unknown fields. Display wording may
change with catalogs; branch on identifiers and enums instead.

## Check a part for another plugin

A plugin cannot call `check`: SolidCraft 0.68.0 runs `plugin.run` without any
folder, so the STEP export fails there. Call `check-part` (CamCraftLabs#1228). It
reads the part from SolidCraft's own lists, writes no file, keeps no settings,
shows no panel and changes nothing. All parameters are optional:

| Parameter | Type and meaning |
| --- | --- |
| `process`, `material`, `pull`, `side_actions` | strings, as `check` takes them |
| `parting` | number: the coordinate of the parting plane along the pull in mm, below 0 too; left out: the default plane |
| `bodies` | array of body names; left out: all bodies, checked together |

The reply is the one above, worst findings first, with at most 100 findings and
50 face names each, `row` null and `hints` empty. It has four more fields:

| Field | Type and meaning |
| --- | --- |
| `checked` | boolean; false for a refusal, which has `error` and `what_to_do` |
| `findings_left_out` | integer: findings over those limits, less serious than the ones given |
| `draft_used` | `outside_deg` and `inside_deg`, the draft asked for with this material; null for a process other than injection |
| `bodies_left_out` | array of body names left out of the check: the copies of a component; empty when none was left out |

Refused this way: bad parameters, a body that is not there, a mesh body, a part
whose mesh does not fit its faces, a part in a moved or turned component, and a part
that is estimated to be too fine for SolidCraft's mesh limit. Of a component placed
more than once, the first placement counts for a body under its own name (`Block`).
A copy (`Block (Part:2)`) is never asked for: SolidCraft has no mesh of a copy, and
the failed call ends the caller's run (CamCraftLabs#1382). With `bodies` naming a copy,
the reply is a normal refusal that says to ask for the part under its own name; without
`bodies`, the copies are left out, the rest is checked, and the reply names the copies
under `bodies_left_out`. Up to 0.3.9
a part in a moved or turned component could come back as `checked: true` with the
part in the wrong place (CamCraftLabs#1321): with those versions, call `check-part`
only for a part whose component is not moved or turned.

The caller needs the `plugin` command group, `named: true`, and `path` as the full path of
Moldability's own folder. Moldability needs its memory approved, and no folder.
The findings can differ a little from those of `check`, which reads the exact
STEP file. The differences on the mold test parts, measured on the released 0.3.8:
[moldability-plugin.md](../moldability-plugin.md#check-part-the-check-another-plugin-calls).

## Fix draft

A normally refused fix returns `schema: 1`, `applied: false`, and `status`
(string). No geometry change is retained. A successful fix returns:

| Field | Type and meaning |
| --- | --- |
| `schema`, `applied` | integer 1, boolean true |
| `status` | display string |
| `findings_fixed`, `findings_skipped` | arrays of 1-based finding numbers from the pre-fix check |
| `radius` | fillet radius in mm or null (draft has no radius) |
| `outside_radii` | array of radii in mm (empty for draft) |
| `left_of_this_kind` | nonnegative integer, remaining findings of the selected fix kind |
| `check` | the schema-1 check of the changed design |

This contract also covers `fix-corners`. No automatic fix implies approval of
the whole design. Command failure aborts the host transaction.

## Example caller

Run from this checkout with an installed plugin and an existing design:

```sh
python3 tools/moldability-caller/check.py --plugins /path/to/plugins part.sc
```

It prints the `will_fail` finding records as JSON. Missing, disabled or
unapproved Moldability produces an actionable error and exit 2 without calling
it. It never installs plugins or grants permissions. Discovery uses
`plugin.list`, then `plugin.grants` and named `plugin.tools`; the current package
hash must match the stored approval, with the file group and STEP folder read
and write granted. The named `moldability.check` command passes that verified
approval hash in `approval` and its entry inputs in `params`.
Existing approvals are retained with `--keep-plugin-approvals`. Review and
approve installation separately. A changed package must be approved again.

The example follows SolidCraft v0.68.0's `crates/engine/src/schema/plugin.rs`,
`crates/engine/src/cmd/plugin.rs` and `crates/craft-plugin/src/lib.rs`
(Apache-2.0). On that version a failed command ends a calling plugin's run;
catching a refused `plugin.run` is not a discovery strategy. A plugin caller
also needs the host's plugin command group and declared commands.

## Compatibility changes

`tests/reply_schema.rs` pins schema 1, field names, types and source-value
mapping, including fix/refusal construction shared with the Wasm entry.
Changing a required field's name, type or meaning requires a new schema number,
an updated contract test and documentation, and a changelog fragment describing
the break. Adding optional fields keeps the number. Callers reject unknown
schemas until they implement them.
