<!-- provenance: usage of Labs' own termbase source-sense display (CamCraftLabs#756). -->
# Check a glossary candidate's sense

```sh
python3 -I scripts/glossary/termbase.py lookup undercut --lang ru
```

The first line gives the canonical English definition. A candidate whose stored
source meaning differs shows `Source meaning:` immediately below its translation,
source, confidence and note. Compare that meaning with the intended product sense
before using the candidate. A difference can reflect wording or a narrower sense;
the display makes no automatic judgment about translation suitability.

Matching meanings have no extra line. Candidate order and exported TSV records
keep their existing meanings and provenance. This command adds no native approval.
