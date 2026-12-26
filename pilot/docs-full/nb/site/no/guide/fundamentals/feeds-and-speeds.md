+++
title = "Matehastighet og turtall"
description = "Skjærehastighet, sponbelastning, inngrep og sponuttynning, og hvor CamCraft lagrer og begrenser dem."
weight = 1
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Matehastighet og turtall er de to tallene som avgjør om et snitt blir raskt, rent og til å overleve: hvor fort verktøyet roterer, og hvor fort det beveger seg.

## Prinsippene

**Surface speed** er hvor fort skjæreeggen beveger seg gjennom materialet ved verktøyets ytterdiameter. Den avhenger av emnematerialet og verktøymaterialet, ikke av verktøystørrelsen. **Sponbelastning** (mating per tann, `fz`) er hvor mye materiale hvert skjær tar per omdreining. For lite gjør at skjæret gnir i stedet for å skjære, og gir slitasje på eggen; for mye overbelaster den.

De to formlene som gjør dem om til maskininnstillinger:

- turtall: `n = Vc x 1000 / (pi x D)`, med `Vc` i m/min, `D` i mm og `n` i rpm (i tommeenheter `n = Vc x 12 / (pi x D)` med `Vc` i fot per minutt og `D` i tommer);
- matehastighet: `vf = fz x z x n`, der `z` er antall skjær.

**Inngrep.** Radialt inngrep (`ae`, kuttbredden) er hvor mye av diameteren som er i snittet sideveis; aksialt inngrep (`ap`, kuttdybden) er hvor dypt det går. Stor aksial dybde med lite radialt inngrep er den vanlige måten å utnytte hele skjærlengden på.

**Sponuttynning.** Når det radiale inngrepet er mindre enn halve diameteren, går hvert skjær ut av snittet før det har tatt en spon med full tykkelse. Den virkelige sponen er tynnere enn `fz`. For et snitt med rett skulder er forholdet `2 x sqrt(r - r^2)`, med `r = ae / D`. For å beholde den tiltenkte spontykkelsen ved små kuttbredder øker du den programmerte matehastigheten med den inverse av dette forholdet. Korrigeringen har en grense: ved svært små kuttbredder løper faktoren løpsk, så den holdes igjen.

**Matehastighet ved innstikk og rampe.** Innstikk belaster verktøyet aksialt, der en endefres er svakest og spon ikke kommer unna, så matehastigheten ved innstikk er mye lavere enn matehastigheten under skjæring. En innkjøring med rampe eller skruelinje fordeler nedføringen over en lengre bane.

**Tolke snittet.** En jevn og stabil lyd er riktig. Hyling eller vibrasjoner (chatter) betyr at hastigheten eller inngrepet er feil. Sponene skal komme av som rene, ensfargede krøller. Blå eller mørke spon i stål, eller smeltede, sammensveisede spon i aluminium, betyr for mye varme i forhold til matehastigheten. Dette er holdepunkter for de første snittene, ikke tallverdier.

**En mindre stiv maskin** trenger mindre inngrep og lavere matehastighet før den trenger lavere hastighet. Mindre radialt inngrep er vanligvis den første endringen.

## Hva CamCraft gjør

I fanen **Feeds** for en operasjon:

- **Spindle speed** vises og kan redigeres som o/min, eller som skjærehastighet ut fra verktøyets diameter: m/min i et millimeterdokument, overflatefot per minutt (SFM) i et tommedokument. Hastigheten lagres på verktøyet.
- **Feed** og **Plunge feed** er separate tall på operasjonen.
- **Climb milling** er en avmerkingsboks (se [Verktøybanestrategi](@/guide/fundamentals/toolpath-strategy.md)).
- Gruppen **Cutting data** inneholder dokumentets materiale for arbeidsstykket, materialet i verktøyets skjæreegg (HSS eller hardmetall) og antall skjær. Når alle tre er angitt, viser **Suggested** et utgangsturtall og en matehastighet fra formlene ovenfor. Ingenting endres før du klikker på **Apply suggestion**, og anvendelsen er ett trinn som kan angres.
- `camcraft-tools speeds` avviser en verktøydiameter som er null, negativ, ikke endelig eller over 1000 mm, og en diameter som er så liten at turtallet eller matehastigheten gir overflyt. Da skrives det ikke ut noen tallverdi. Avvisningen navngir verktøymaterialet og diameteren. Kommandoen godtar en diameter over 0 og opptil 1000 mm. **Suggest feeds and speeds** i verktøybiblioteket avviser også en diameter som ikke er over null.
- Tallene i forslaget kommer fra en liten innebygd tabell over grupper av arbeidsstykkematerialer, blant annet metaller, plast og trebaserte materialer for overfres, med forsiktige utgangsverdier. De er et utgangspunkt, ikke en grense. Forslaget holder seg innenfor spindelgrensen til maskinen i oppspenningen. Når ingen maskin er montert, holder det seg innenfor grensen i standard maskinfil, som er den postprosessoren kontrollerer oppspenningen mot, slik at det foreslåtte turtallet kan postes. Merknadene sier da fra om dette ("no machine is mounted on this setup: the post checks it against the default machine file" (ingen maskin er montert i denne oppspenningen: postprosessoren kontrollerer den mot standard maskinfil)). Tabellen dekker ikke alle verktøytyper: Når den ikke kan gi et forslag, sier den fra og nevner verktøytypen ved navn.
- Korrigering for sponfortynning brukes bare der operasjonen angir en optimal inngrepsbelastning. Adaptiv utfresing gjør det.
- Dreieverktøy kan angi konstant skjærehastighet og en mating per omdreining; postprosessoren skriver da konstant skjærehastighet med en begrensning på maksimalt turtall.

**Grenser som CamCraft håndhever.** Forslaget begrenses til det angitte spindelområdet og den høyeste tillatte matehastigheten for den monterte maskinen, og hver begrensning nevnes i forslaget. Uavhengig av dette nekter programsperren å poste en operasjon der verktøyet går over eller under maskinens angitte turtall, og en operasjon der beregnet spindeleffekt overstiger maskinens angitte effekt (bare når maskin, materiale, skjær og inngrep alle er angitt; CamCraft påstår ingenting ut fra et tall som ikke er angitt).

En oppspenning som roterer arbeidsstykket, kan også angi en **turtallsgrense for emneoppspenningen** (grensen for chucken eller spennhylsen). Ved konstant skjærehastighet blir turtallstaket det laveste av maskinens, verktøyets og emneoppspenningens. Ved konstant turtall avvises en operasjon over denne grensen, og meldingen navngir operasjonen; turtallet begrenses ikke, fordi snittet ble planlagt med det turtallet. Dette omfatter dreiing på en fresemaskin med delen i spindelen, som krever at grensen for spennhylsen er angitt. Vanlig fresing roterer ikke arbeidsstykket. Se [Oppspenninger](@/guide/set-up/setups.md) og [Emneoppspenning](@/guide/set-up/workholding.md).

CamCraft måler verken lyd eller sponfarge og modellerer ikke maskinens stivhet. Med det første snittet finner du ut om tallene passer.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
