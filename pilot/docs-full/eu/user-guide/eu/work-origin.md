> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Non dagoen lanaren jatorria, eta nola aldatu

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Konfigurazio bakoitzak lanaren jatorri bat du (WCS). Programak X0 Y0 Z0 deitzen duen puntua da, eta makinan erreminta ukituz hartzen duzun puntua. Makinaren zeroa eta CamCraft-en jatorria puntu bera ez badira, programak leku okerrean ebakitzen du, adibidez piezaren gaineko airean. Egiaztatu lehen ebaketa baino lehen.

## Non esaten duen CamCraft-ek jatorria dagoela

- **WCS orria** (egin klik konfigurazioaren **WCS** errenkadan, arakatzailean). Izenburuaren azpiko lerroak hitzez adierazten du non dagoen jatorria, adibidez `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Konfigurazio-orriak** hitz berberak ditu bere `origin:` lerroan, WCS zenbakien azpian.
- **Ikuspegi-leihoak** WCS ardatz-hirukote gisa marrazten du jatorria.

Testuak lehengaiaren kutxarekiko adierazten du jatorria, edo, lehengairik ez dagoenean, modeloaren mugekiko. Ezkerra eta eskuina X ardatzean zehar doaz, aurrealdea eta atzealdea Y ardatzean zehar (zu aurrealdean zaude, -Y aldean), eta behealdea eta goialdea Z ardatzean zehar. Jatorria ez badago kutxaren izkina batean, ertz baten erdian edo kutxaren erdian, kutxaren ezkerreko aldetik, aurrealdetik eta goialdetik dauden distantzien bidez ematen da.

Testuak beti izendatzen du lehengaia makinaren mahaian dagoen bezala, makinaren aurrealdetik begiratuta. Hori betetzen da pieza lerrokatuta edo berriro lotuta (irauli edo biratuta) duen konfigurazio batean, eta laneko jatorria biratuta dagoenean ere bai: lehengaiaren kutxa mahaiaren gainean kokatzen da, eta jatorria biratzeak programaren ardatzak aldatzen ditu, ez zero-puntua dagoen izkina.

Konfigurazio berri baten jatorria munduko jatorrian dago, zuk kokatu arte.

## Nola aldatu

WCS orrian, egin hauetako bat:

- egin klik bederatzi **Anchor on** puntuetako batean (haren Z maila aukeratu ondoren), eta horrek berehala kokatzen du jatorria; edo
- idatzi **X / Y / Z origin** jatorri-balioak eta angeluak, eta egin klik **Set origin** botoian, orriaren behealdean, **Close** botoiaren ondoan. Botoia grisez desgaituta dago idatzitako ezer aplikatzeko zain ez dagoen bitartean.

Idatzitako balioak oraindik aplikatu gabe dauden bitartean, orri-oinak **Origin not applied** erakusten du. Orria ixteak ez ditu aplikatzen. Laurden-biraketak eta **Level** berehala aplikatzen dira.

Orriaren azpiko laneko zero-puntuen goitibeherako zerrendak (G54-G59) postprozesadoreak idazten duen hitza baino ez du aukeratzen. Ez du jatorria mugitzen.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
