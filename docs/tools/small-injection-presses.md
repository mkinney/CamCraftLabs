# EMCO and Buster Beagle machine checks

The Moldability plugin's machine picker includes EMCO Model 999 and
Buster Beagle MK1, MK2 and MK3. The same ids are available to the
`mold::fit::check` API:
`emco-999`, `buster-beagle-mk1`, `buster-beagle-mk2`, `buster-beagle-mk3`.

`mold check` and the browser part-check page take a machine too
(CamCraftLabs#972). They check one cavity of the part alone, before any mold
is made:

```sh
cargo run --locked -p mold -- check data/mold/parts/clean.brep.json --machine buster-beagle-mk2
```

The line under the summary gives the shot of one cavity and its share of the
machine's capacity. MOLD-SHOT, MOLD-CLAMP and MOLD-SIZE join the findings
and the score. The sprue and runner are not counted, so only what they cannot
change is judged: a shot above the range, a clamp or a part too large for the
machine. A shot below the range is a note, because the feed system adds to
it; `mold make` with the machine decides. On the page, choose the press under
"Injection press"; it applies to injection molding only.

For several cavities and a known feed system, use the fit API or this command:

```sh
cargo run --locked -p mold --example press_fit -- \
  data/mold/parts/clean.brep.json buster-beagle-mk2 pp 10 3000 150
```

Arguments after the material are cavity count, feed volume in mm3 and feed
projected area in mm2. Input is STEP reader B-rep JSON with triangles.
Pull is +Z. Supply the actual feed sizes; part volume
alone is not the complete shot. Output is a report, not a machine approval;
read every missing-data note. No mold block or flow path is checked by this
example. Substitute `emco-999` to see the unknown-capacity behavior.

`mold make` also needs nozzle and mold dimensions; these entries do not
supply those missing limits and cannot yet generate tooling.

Buster Beagle's designer gives shot capacities of 1.3, 2 and 3 cubic inches
for MK1, MK2 and MK3 respectively in the
[shot-volume FAQ](https://www.busterbeagle3d.com/faqs). The check includes
the feed system and cavity count, then applies the process shot-share range.
A part exceeding that range receives MOLD-SHOT. Review the missing-data
notes too: a shot that fits does not establish clamp, pressure or mold fit.

EMCO is Educational Machinery Corp.'s Model 999. Its shot volume and other
limits remain open pending a maker source or machine measurements. The
reported 1 oz plate cannot establish volume without a resin basis. Selecting
EMCO therefore reports missing capacity rather than judging shot fit.
User notes are not used as machine limits.

Each machine now has its own `data/mold/machines/<id>.json` file. The parent
`machines.json` holds metadata; Rust's `mold::data::machines()` supplies the
assembled table. Missing sources are tracked in OPEN-972-PRESS-LIMITS.
