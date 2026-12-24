+++
title = "5-axlig simultan"
description = "Swarf, flow, kontur och grovbearbetning med rörlig verktygsaxel: framåtlutning, sidolutning och lutningsgränsen."
weight = 4
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Vid simultan 5-axlig bearbetning **rör sig verktygsaxeln i förhållande till detaljen** medan linjäraxlarna följer med. Maskinen kan vrida huvudet, arbetsstycket eller båda. CamCraft har åtta operationer för detta: 5-axlig kontur, 5-axlig parallell, 5-axlig flow, Swarf, Avancerad swarf, Fleraxlig grovbearbetning, Fleraxlig kontur och Fleraxlig avgradning, alla i gruppen **Multi-axis**. Varje operations inställningar, standardvärden, framåtlutning, sidolutning, maximala lutning, undvikande av skaftkollisioner och avvisningar finns i referensen [Fleraxliga operationer](@/guide/multi-axis/operations-multiaxis.md). Den här sidan tar upp det som referensen utelämnar: vad maskinen och postprocessorn måste erbjuda, kontrollerna och ett recept.

## Vad som krävs

- En maskin som är lutningsbar i två riktningar: `tilthead.mch` är den enda medföljande filen med två lutningsbara rotationsaxlar. Exempelfilen `ac-trunnion-mach4.mch` med vaggbord är lutningsbar med A och vrider detaljen med C, men dess postprocessor `mach4.cps` avvisar en simultan rörelse. Filerna för Doosan och microARC 4 har ett enda A-bord, som kan nå en verktygsställning endast i planet tvärs A; maskinkontrollen avvisar en verktygsställning som den inte kan nå.
- En postprocessor som skriver TCP: `fanuc.cps` eller `doosan-dnm.cps`. Alla andra medföljande postprocessorer saknar detta simultana 5-axliga läge. Postprocessorerna för Tormach och Haas stöder kontinuerlig bearbetning med A kring X, vilket är ett annat läge. Mach4-postprocessorn stöder endast indexerad AC-bearbetning. Haas-postprocessorn skriver också ett simultant avsnitt på ett A B-vaggbord utan TCP: den löser själv de rörliga ledernas positioner och skriver dem i G93 invers tid (se [Postprocessning](@/guide/check-and-post/posting.md)).

## Checks

Se [Kontroller](@/guide/multi-axis/checks.md). I korthet: maskinkontrollen bedömer rörelserna med ställd verktygsaxel mot rotationsaxelns rörelseområde, räckviddsreglerna för lutande verktyg bedömer skaftet och verktygshållaren mot detaljen och fixturerna, och materialsimuleringen bedömer inte program med ställd verktygsaxel.

## Recept: färdigbearbetning av en regelyteformad vägg med Swarf

1. Montera `tilthead.mch` med `fanuc.cps` eller `doosan-dnm.cps`.
2. Importera en detalj med en regelyteformad vägg (en sidovägg som på ett skovelblad eller en konisk sidovägg).
3. Lägg till **Swarf** med ett verktyg med kulformad nos. Låt framåtlutningen och sidolutningen stå på noll, ställ in Max tilt på 90 och lämna **Stepover** tomt så att Cusp height bestämmer det.
4. Kör den. Om modellen är dubbelkrökt anger avvisningsmeddelandet det; använd då **5-Axis Parallel** i stället.
5. Postprocessa och läs sedan maskinkontrollen och eventuella varningar före skärning.

## Inte implementerat

- Allmänt undvikande av singulariteter för godtyckliga maskinkonfigurationer. Den lösare för A/B-rörliga leder som stöds behåller sitt föregående tillstånd och avvisar grenbyten under skärning, men modellerar inte varje styrsystems dynamik för rotationsaxlarna.
- En fullständig kollisionssimulering av maskinens kroppar. En angiven spindelkropp ingår i fixturkontrollerna; det bevisar inte att det finns säkerhetsavstånd för varje maskinhuvud, bord, kabel eller annan komponent.
- Bedömning av ett program med ställd verktygsaxel i materialsimuleringen.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
