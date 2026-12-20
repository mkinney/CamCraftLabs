<!-- provenance: glossary changes proposed by the Romanian final pass (CamCraftLabs#883); our own text. -->
# Romanian: proposed glossary changes (not applied)

The final pass of the Romanian pilot ([ro-final-pass.md](ro-final-pass.md)) found glossary rows that do not fit
Romanian in these pages. **None of them is applied**: `data/glossary` is unchanged. Someone who reads Romanian decides
each one; until then, the pages work around them as the "Now" column says.

| # | Term | Now in the glossary | Proposed | Why | Now in the pages |
|---:|---|---|---|---|---|
| 1 | `tool` | sculă (enforced, for both senses) | split the software sense: *instrument* for an MCP or software tool; *sculă* stays for the cutting tool | An MCP tool is a command of a server. *Sculă* is a cutting tool; the native review calls it "a generic word for tool ... from a hammer to a screw driver", which is the workshop sense. | *instrument*, declared as another sense (MCP page) |
| 2 | `threading` | filetare (enforced) | add the wire EDM sense: *înfilare* (to thread the wire, *a înfila sârma*); the threading hole is *gaura de înfilare* or *gaura de introducere a sârmei* | *Filetare* is cutting a screw thread. In wire EDM the wire is threaded through a start hole. The local review model asked for *filetare* five times there; that would tell the reader to tap the start hole. | *înfilare*, declared as another sense |
| 3 | `trim` | TĂIERE (hint only) | add the wire EDM sense: *tăiere de finisare* (a skim cut after the main cut) | In the Agie pages a trim is one of the finishing passes after the main cut. *Tăiere* alone reads as a cut back to an intersection (the CAD sense). | *tăiere de finisare* |
| 4 | `link` | legătură (native review) | keep for a link between files or models; add *link* (keep English) for a hyperlink only if a reader asks | The pages use *legătură* for a linked model; no change needed now. | *legătură* |
| 5 | `face` | față a suprafeței; suprafață frontală; strunjire frontală | add *față* (plural *fețe*) for the face of a solid (CAD), keep *suprafață frontală* for an end face | *Față a suprafeței* (the reviewer's wording) is clear once, but repeated it gives *fețele ... ale suprafeței*. The check also cannot match *fețe* to *față* (see 9). | the glossary words where they read well; plural and case forms in 8 segments (listed as violations) |
| 6 | `blind` | gaură înfundată | add the adjective *înfundat / înfundată* for a blind pocket or slot | *Gaură înfundată* is a blind hole. A blind pocket is *buzunar înfundat*; asking for *gaură* made the draft write "a blind pocket (blind hole)". The de and zh-CN pilots have the same violation. | *buzunar înfundat* (1 violation) |
| 7 | `setup` | amplasare (native review, the word to use); așezare; prindere | keep *amplasare* for setup; mark *prindere* as the clamping (workholding) only | The draft mixed three words for setup on one page. The pages now use *amplasare*, and *poziționare* for placing (Locate, placement), so that the two do not share a word. | *amplasare* |
| 8 | `offset` | offset; compensarea lungimii sculei; compensa (native review, the word to use) | keep *offset* for a wire or work offset; *compensare* for compensation | The reviewer's *compensa* is a verb. These pages also have "compensation" (*compensarea*: outside a punch, inside a die) next to the offsets; using one word for both would mix them. *Offset* is the loanword of the Romanian HEIDENHAIN cycle manual (p. 622). | *offset* (question 2 of the reviewer sheet) |
| 9 | inflected forms | the check compares stems | add the plural and genitive forms whose vowel changes: *față / fețe / feței*, *cotă / cote*, *filă / file / filei*, *axă / axe*, *comandă / comenzii*, *bară / barei*, *masă / mesei*; or teach the check these Romanian alternations | 20 of the 21 remaining violations are a right glossary word in a form the check does not see (for example *cotele* for *cotă*). | listed in ro-final-pass.md |

Also for the tool, not the glossary: the number check keeps `2,048` (a count) as written. A Romanian reader takes the
comma for a decimal sign (2.048). The check could accept `2048` or `2.048` for a count with a thousands comma.
Until then the page writes the count in words after the number: "2,048 (două mii patruzeci și opt) de vârfuri".
