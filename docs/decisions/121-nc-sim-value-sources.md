---
issue: 121
summary: "nc-sim value sources: a `[sources]` entry of a machine file can give its basis and page, and only an entry with `basis = \"manual\"` and a page is reported as a manual fact; the 770MX feed limits are now `manual` in `cycle_time.parameters`; a program with no move is \"not simulated\" in the collision check"
---

## CamCraftLabs#121 - nc-sim: a `[sources]` entry says if its value is a manual fact

**Decided.**

1. An entry of `[sources]` in a machine file is a text, as before, or
   `{ basis, page, source }`. `basis` is `manual` (printed in an operator manual) or
   `calibration` (anything else), as in `[motion]` and `[geometry]`. A manual value needs its
   `page`; the reader refuses it without one.
2. A text alone, and a value with no entry, are reported as `calibration`. The program does
   not look for a page inside the text.
3. `cycle_time.parameters` gives the feed limits (`feed.x`, `feed.y`, `feed.z`,
   `feed.max_per_min`) with the basis, page and source of their entry. They were
   `calibration` with no page in every case.
4. In the 770MX file, travel, spindle speeds and feed limits are `manual` (UM10587 0626A
   p. 32 and p. 33). The pocket count and the peck clearance stay texts: the operator manual
   gives no pocket count and no G83 gap. The rapid rates stay `calibration`.
5. An accepted program with no move is "not simulated" in the collision check. It was
   "checked: no collision", also when the start position had the tool in the table.
6. A finding about a machine limit (`NS-FEED-MAX`, `NS-TRAVEL`, `NS-RPM-MIN`, `NS-RPM-MAX`,
   `NS-TOOL-POCKET`) has the source of the value that it broke, and the page when the value is
   `manual`. It had the general source of the file and no page. `why.source.page` is the page
   of the first document that the text names. The brief output puts it before the text,
   because the text can end with the page of another manual.
7. Page 0 is no page: a manual value with `page = 0` is refused in `[sources]`, `[motion]`,
   `[geometry]` and `[collision]`.

**Why.** CamCraftLabs#121 asks that each value says where it comes from, and that only manual
values are called manual facts. The 770MX feed limits are in the manual, and the report
called them calibration values. The reader of a report could not see which numbers the timed
runs still have to check. The page was only in the text, where no program can check it.

**Dropped.**
- Reading `manual:` or `p. 33` out of the text: a spelling would then decide what is a fact.
- `manual` for the pocket count: its source is the ATC owner's guide, which the owner
  accepts ([CamCraftLabs#173, 2026-12-11](https://github.com/mkinney/CamCraftLabs/issues/173#issuecomment-7643994228)). The operator manual gives no count.
- `manual` for the rapid rates: the manual gives these numbers as the maximum feed rate
  (p. 32 and p. 33), and no page read so far gives a rapid rate
  ([nc-sim-770mx-manual-values.md](../nc-sim-770mx-manual-values.md)).

**Cost to change.** Old machine files read as before. A program that reads `[sources]` as
texts must also take the table form. The JSON fields do not change; `basis` and `page` of the
feed limits get other values, and `why.source` of a machine-limit finding names the value's
own source and page.
