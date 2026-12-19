## CamCraftLabs#708 - Machinability 0.4.0 and Moldability 0.3.0, and a current Workshop text

**Decided.** Machinability goes from 0.3.0 to 0.4.0 and Moldability from 0.2.0 to 0.3.0. Both are
minor steps, because each adds checks. 0.3.0 and 0.2.0 are built from `2b4a8027`, the merge of
CamCraftLabs#660, so everything that merged after it is in the new versions:

- Machinability: MACH-HOLE-CROSS (#636), MACH-THREAD-ENGAGE (#635), MACH-SHEET-BEND (#642),
  MACH-HOLE-SMALL (#637), MACH-CBORE (#640), MACH-HARDEN (#617) and MACH-HOLE-BORE (#638).
- Moldability: MOLD-DRAFT-SHUTOFF (#623), MOLD-THREAD (#644), MOLD-WALL-VAR (#649), MOLD-GUSSET
  (#624), MOLD-HINGE (#626), MOLD-BOSS-GAP (#625), rotational molding (#618) and molded rubber
  (#619).

The `[Unreleased]` sections become the new versions. MACH-CBORE and MACH-HARDEN had no changelog
line and get one. MOLD-TEXT (#620) had none either; it is in `2b4a8027`, so its line goes under
Moldability 0.2.0. A plugin change that merges before the release goes into the new version's
section too.

The Workshop text names the current checks: `summary` and `tags` in `META`
(`release/solidcraft-machinability/workshop.py`), and a list of checks at the top of both plugin
READMEs, which the Workshop shows as the description. The README also says that the pictures are
older than the newest checks.

No SolidCraft command or permission was added since `2b4a8027`, so the update does not ask for
approval again.

**Why.** `publish.py` refuses a tag that is not the manifest's version, and the listing is written
from `META` at each release. The old text was that of the first listings and left out holes, threads,
sheet metal, rotational molding and rubber.

**Dropped.** New pictures in the same change: the plugin's panel is drawn only in SolidCraft's real
window, so they need a desk session. A picture of the model without the panel would not show a
finding.

**Cost to change.** The text is data in one file and two READMEs; it reaches the Workshop with the
next release.
