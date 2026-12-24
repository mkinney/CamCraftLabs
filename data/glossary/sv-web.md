<!-- provenance: result of the web check of the doubtful Swedish words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Swedish

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/sv.md](questions/sv.md).

| Terms looked up | 110 |
|---|---|
| have a word from two publishers (`high`) | 19 |
| from one publisher (`medium`) | 17 |
| only a translated page, a near sense or a weak page (`low`) | 34 |
| nothing found | 40 |
| pages and documents cited | 59 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 2 | face | planskärning | HAAS-SV-MILL-2011 p. 95 | medium | planfräsning |
| 9 | fixture | fastspänningsanordning för arbetsstycke | IATE 1629148 | medium | fixtur |
| 21 | control | kontrollsystem | HAAS-SV-MILL-2011 p. 9 | medium | styrsystem |
| 59 | jaws | mjuka backar | HAAS-SV-MILL-2011 p. 95 | medium | backar |
| 65 | facing | planskärning | HAAS-SV-MILL-2011 p. 95 | medium | planfräsning |
| 118 | holder | stålhållare | HAAS-SV-MILL-2011 p. 56 | medium | verktygshållare |
| 129 | spindle | arbetspindel | IATE 1628672 | medium | spindel |
| 246 | ball-nose | kulformad nos | HAAS-SV-MILL-2011 p. 169 | medium | fullradiefräs |
| 260 | surface speed | ythastighet | HAAS-SV-MILL-2011 p. 199 | medium | skärhastighet |
| 280 | cut-off | kapa | IATE 1421694 | medium | avstickning |
| 288 | controller | kontrollsystem | HAAS-SV-MILL-2011 p. 9 | medium | styrsystem |
| 290 | end mill | ändfräs | HAAS-SV-MILL-2011 p. 135 | medium | pinnfräs |

Both readers think that these words are wrong too, but the rows stay as they are:

- tilt, *lutningsbar*: no other word with two publishers
- probe, *sond*: no other word with two publishers
- spot drill, *punktborr*: no other word with two publishers
- thread mill, *gängfräsning*: no other word with two publishers
- multi-axis, *femaxlad*: no other word with two publishers

Every new word is in `sv-web.tsv`.

## The hints of the second model

54 hints: 27 right, 15 partly right, 1 wrong, 11 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Open*: no usable page. The verdict is that of the second reader.
In the last column "I" is the first reader, who may name a page that was dropped later (see the notes).

### Wrong

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| clearance hole | frigående hål | frigående hål (medium), genomgående hål (low) | Two KTH theses on bolted joints use frigående hål for exactly this hole; Ceratizit says genomgående hål, and frigångshål was on no page I opened. **Second reader:** Agree that the hint is wrong: the word is used for this hole. But both theses are from KTH, so it is one publisher, and the Ceratizit catalogue says genomgående hål. |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| pass | stick | pass (low), passering (low) | Sandvik Coromant says passering and pass for milling passes and uses sticka av for parting off, but that is one publisher. |
| orbit | Orbitera | kretsa (low) | The Swedish SketchUp help says kretsa and explains it as rotera kameran, not orbitera, but that is one translated page. **Second reader:** View sense only. |
| work offset | arbetsoffset | arbetsstyckets nollpunkt (low) | An Örebro thesis says arbetsstyckets nollpunkt for the zero point, but I read no page that names the stored G54 offset. |
| square | fyrkantig | rätvinklig (low) | Sandvik Coromant says rätvinklig for a 90 degree cutter and Mastercam vinkelrät for perpendicular, but neither is about squaring up work. **Second reader:** The KTH end mill thesis PDF p. 15 says fyrkantiga fräsar for square end mills, so the word is alive in the trade for that shape; it is still not the word for at 90 degrees. |
| chip load | spånbelastning | matning (low) | Sandvik Coromant uses matning per tand and spåntjocklek, and Hoffmann only Matning with the symbol fz, so the full phrase has one publisher. **Second reader:** Same verdict; the evidence moves to the Sandvik face milling page. |
| flat pattern | Plant mönster | utbredning (medium) | A Linnaeus University thesis on sheet metal work says utbredning for the flat blank, but that is one publisher. |
| scale | skalning | skala (low) | The Trätek drawing book uses skala for the ratio on a drawing throughout, but that is one publisher. |
| peck | stick | stegvis (low), urspåning (low) | The Ceratizit drill catalogue says urspåning for each chip clearing retract and Sandvik Coromant stegvis cykel; no page uses stick, but the two words differ. |
| kerf | skåra | snittbredd (medium) | Manufacturing Guide defines snittbredd as the width of a thermal cut, but that is one publisher. |
| counterbore | försänkning | försänkning (low), skruvskalleförsänkning (low) | Ahlsell and Hoffmann write plain försänkning for socket head screws, though the tool is a planförsänkare and Ceratizit says skruvskalleförsänkning, so the word is unclear but not wrong. |
| trochoidal | trochoidfräsförfarande | trokoidal (low), trokoidalfräsning (low) | Sandvik Coromant writes trokoidal and trokoidalfräsning, but I have no second publisher. |
| end mill | cylindrisk fräs | pinnfräs (high) | Three publishers use pinnfräs, but I read nothing that says what cylindrisk fräs means in a shop. |
| thickness | materialstyrka | godstjocklek (medium), tjocklek (low) | SSAB uses tjocklek for plate and the foundry handbook godstjocklek for walls, but I read nothing about materialstyrka. |
| pour spout | hälltratt | hällkopp (medium), gjutskål (low) | Manufacturing Guide says hällkopp and the foundry handbook gjutskål or tratt; none says hälltratt, but none covers a small silicone mold. **Second reader:** Same verdict; the word tratt is not on the cited foundry page, only in the Manufacturing Guide definition of hällkopp. |
| tap drill | borr för gänghål | kärnhålstappborr (low) | Hoffmann sells a kärnhålstappborr and Ceratizit calls the hole gängkärnhål, which supports kärnhål, but plain kärnhålsborr was not read. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| face | planskärning | planfräsning (high) | Sandvik Coromant and Manufacturing Guide both call the milling operation planfräsning; planskärning was on no page I opened. |
| setup | INSTÄLLNING | uppspänning (high) | A Karlstad thesis counts setups as två uppspänningar with one operation each, and HEIDENHAIN and an Örebro thesis use the same word; none says inställning. |
| fixture | fastspänningsanordning för arbetsstycke | fixtur (high) | Manufacturing Guide and Sandvik Coromant both simply say fixtur. |
| control | kontrollsystem | styrsystem (high) | The Swedish trade glossary Manufacturing Guide has the entry styrsystem for the control of a CNC machine, which agrees with our HEIDENHAIN row. **Second reader:** Same verdict; note that the KTH wire EDM thesis PDF p. 10 writes CNC-kontroll, so kontroll does occur for the control unit. |
| bore | cylinderdiameter | uppborrning (high) | Sandvik Coromant and Manufacturing Guide call the operation uppborrning; the proposed urborrning and ursvarvning were not on the pages I opened. |
| jaws | mjuka backar | backar (high) | Ahlsell and Hoffmann say plain backar for jaws, and Hoffmann lists mjuka and hårda as kinds of them. |
| facing | planskärning | planfräsning (high), plansvarvning (high) | Two publishers use planfräsning for the mill and plansvarvning for the lathe. |
| rib | Revben | ribba (high) | The Swedish foundry handbook and a Mälardalen thesis on molds both say ribba, plural ribbor. |
| holder | stålhållare | verktygshållare (high) | Manufacturing Guide and a Karlstad thesis both use verktygshållare for tool holders in general; I read no page with stålhållare. |
| spindle | arbetspindel | spindel (high) | Sandvik Coromant and a KTH thesis both say plain spindel; arbetspindel was on no page I opened. |
| tilt | lutningsbar | framlutning (medium), lutning (medium), luta (low) | A Karlstad thesis says lutning for the tool tilt in 5-axis milling and Sandvik Coromant uses the verb luta. |
| bend | Böj | bock (medium), bockning (medium) | SSAB and Manufacturing Guide both say bockning and bocka for sheet metal. |
| probe | sond | mätprob (medium), prob (medium) | Manufacturing Guide says mätprob and an Örebro thesis prob for the touch probe in a CNC machine; neither says sond. |
| spot drill | punktborr | centrerborr (medium), centreringsborr (medium), NC-borr (low), NC-centrerborr (low) | Manufacturing Guide says centreringsborr and Ahlsell centrerborr for this tool; none of the words proposed in the hint were on those pages. |
| thread mill | gängfräsning | gängfräs (low) | Manufacturing Guide defines gängfräsning as the operation, and Sandvik Coromant uses gängfräsar for the cutters. |
| ball-nose | kulformad nos | fullradiefräs (high), fullradiepinnfräs (low) | Hoffmann and a KTH thesis say fullradiefräs and Sandvik Coromant fullradiepinnfräs; kulformad nos was on no page I opened. |
| surface speed | ythastighet | skärhastighet (high) | Manufacturing Guide labels Vc as skärhastighet and Sandvik Coromant uses the same word. |
| multi-axis | femaxlad | fleraxlig (low) | Sandvik Coromant, Siemens and Mastercam all say fleraxlig for the general case. **Second reader:** Same verdict, but only Sandvik is left on the web; it agrees with our HEIDENHAIN row. |
| cut-off | kapa | avstickning (high) | Manufacturing Guide and Sandvik Coromant both call parting off on a lathe avstickning. |
| controller | kontrollsystem | styrsystem (high) | The Swedish trade glossary Manufacturing Guide has the entry styrsystem for the control of a CNC machine. **Second reader:** Same verdict; note that the KTH wire EDM thesis PDF p. 10 writes CNC-kontroll. |
| end mill | ändfräs | pinnfräs (high) | Sandvik Coromant, Ceratizit and a KTH thesis all say pinnfräs; ändfräs was seen only in the title of a dealer page that I did not open. |
| countersink | försänkare | försänkning (low) | On the Ahlsell page the -försänkare is the tool and försänkning is the operation it makes. |
| countersink | Kägelsänkning | försänkning (low) | Hoffmann says 90°-försänkning for the conical form and Ceratizit gives a försänkningsvinkel of 90°; Kägelsänkning was on no page I opened. |
| deburr | grad | avgradning (low), grada (low), gradning (low) | Manufacturing Guide uses grader for the burrs that a tool removes; Sandvik Coromant says grada and gradning, Mastercam avgradning. |
| probing | avkännarfunktion | inmätning (high), probning (medium) | An Örebro thesis says probning and inmätning for the act, and HEIDENHAIN says inmätning done with avkännarfunktioner, so that word is the function of the control. |
| inch | inch | tum (medium) | A Karlstad thesis says tum for the unit setting of a CAM program and Ahlsell uses tum for tool sizes. |
| feeder | eftermatare | matare (high), sjunkhuvud (medium) | Manufacturing Guide, the foundry handbook, SWECAST and a Chalmers thesis all say matare; none says eftermatare. |

### Open

mesh (*gallernät*), overlap (*täckning*), dovetail (*lax*), fan gate (*filmintag*), cold-slug well (*kallpropp*), hinge land (*filmgångjärnets längd*), vent land (*avluftningsläpp*), overcut (*överfräsning*), angle plate (*vinkelplan*), overburn (*överbränning*), floating plate (*flytande platta*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/sv`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| face | planskärning | planfräsning | 11 | guide/check-and-post/order-of-operations, guide/multi-axis/indexed, guide/operations/operations-2d, guide/operations/operations-turning, guide/reference/refusals |
| setup | INSTÄLLNING | uppspänning | 4 | guide/fundamentals/proving-out, guide/getting-started/workflows, guide/operations/operations-2d, guide/reference/post-processors |
| control | kontrollsystem | styrsystem | 24 | guide/check-and-post/machines, guide/check-and-post/posting, guide/getting-started/first-router-part, guide/reference/post-processors, guide/reference/refusals, guide/set-up/tools |
| jaws | mjuka backar | backar | 1 | guide/set-up/workholding |
| facing | planskärning | planfräsning | 25 | guide/_index, guide/check-and-post/order-of-operations, guide/getting-started/_index, guide/getting-started/workflows, guide/multi-axis/indexed, guide/operations/_index, and 5 more |
| holder | stålhållare | verktygshållare | 9 | guide/_index, guide/operations/operations-turning, guide/set-up/tools, guide/set-up/workholding |
| tilt | lutningsbar | framlutning / lutning | 24 | guide/check-and-post/machines, guide/check-and-post/order-of-operations, guide/check-and-post/posting, guide/fundamentals/post-and-machine, guide/multi-axis/_index, guide/multi-axis/checks, and 6 more |
| bend | Böj | bock / bockning | 2 | guide/fundamentals/rigidity, guide/operations/operations-2d |
| probe | sond | mätprob / prob | 41 | developers/ai-agents, guide/automate/mcp, guide/check-and-post/posting, guide/fundamentals/proving-out, guide/getting-started/first-continuous-4axis-part, guide/model-to-machine, and 10 more |
| spot drill | punktborr | centrerborr / centreringsborr | 1 | guide/getting-started/workflows |
| ball-nose | kulformad nos | fullradiefräs | 8 | guide/getting-started/first-continuous-4axis-part, guide/multi-axis/continuous-4-axis, guide/multi-axis/operations-multiaxis, guide/multi-axis/simultaneous-5-axis |
| surface speed | ythastighet | skärhastighet | 9 | guide/check-and-post/machines, guide/fundamentals/feeds-and-speeds, guide/operations/operations-turning, guide/set-up/tools, guide/set-up/workholding |
| cut-off | kapa | avstickning | 4 | guide/operations/operations-edm, guide/operations/operations-turning |
| controller | kontrollsystem | styrsystem | 48 | agie-wire-edm, developers/ai-agents, guide/_index, guide/automate/ai, guide/automate/mcp, guide/check-and-post/machines, and 8 more |
| end mill | ändfräs | pinnfräs | 39 | guide/automate/ai, guide/check-and-post/order-of-operations, guide/fundamentals/feeds-and-speeds, guide/fundamentals/proving-out, guide/fundamentals/surface-finish, guide/getting-started/first-4axis-part, and 9 more |
| inch | inch | tum | 19 | guide/automate/cli, guide/automate/mcp, guide/check-and-post/posting, guide/getting-started/first-4axis-part, guide/getting-started/first-continuous-4axis-part, guide/multi-axis/operations-multiaxis, and 7 more |

## Nothing found

body, link, chain, round, construction, condition, rest, travel, roll, mate, burn, shell, true, fillet, gauge, land, frame member, skim, gouge, skin, spring pass, feature, island, loft, trunnion, waterline, rack, containment, setup sheet, mesh, overlap, dovetail, fan gate, cold-slug well, hinge land, vent land, overcut, angle plate, overburn, floating plate.

This says that the readers found no usable page, not that no word exists.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- PDF files over 10 MB, encrypted files, and sites that refuse automated readers or answered 403 were not read.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second publisher beside a page written in the language.
- Sandvik Coromant is a Swedish company, but its Swedish pages read as translated, so they are treated like the pages of other makers.
- Five pages were dropped as machine translations: three of Mastercam, one of Siemens and one of Sandvik Coromant.
- *clearance hole*: the hint is wrong. Two theses of KTH use `frigående hål` for this hole; they are one publisher.
