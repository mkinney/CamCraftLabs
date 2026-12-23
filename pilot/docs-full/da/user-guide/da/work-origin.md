> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Hvor arbejdsreferencepunktet er, og hvordan du ændrer det

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Hver opspænding har ét arbejdsreferencepunkt (WCS). Det er det punkt, programmet kalder X0 Y0 Z0, og det punkt, du taster an på maskinen. Hvis maskinens nulpunkt og CamCrafts referencepunkt ikke er det samme punkt, skærer programmet det forkerte sted, for eksempel i luften over maskindelen. Kontrollér det før det første snit.

## Hvor CamCraft viser, at referencepunktet er

- **WCS-siden** (klik på opspændingens **WCS**-række i browseren). Linjen under overskriften angiver med ord, hvor referencepunktet er, for eksempel `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Opspændingsarket** har de samme ord på sin `origin:`-linje, under WCS-tallene.
- **Visningsvinduet** tegner referencepunktet som WCS-aksekorset med tre akser.

Ordene angiver referencepunktet i forhold til råemnets boks, eller i forhold til modellens ydergrænser, når der ikke er noget råemne. Venstre og højre går langs X, forside og bagside langs Y (du står ved forsiden, ved -Y), og bund og top langs Z. Et referencepunkt, der ikke ligger på et hjørne, midten af en kant eller midten af boksen, angives i stedet som afstande fra boksens venstre side, forside og top.

Ordene benævner altid råemnet, sådan som det ligger på maskinbordet, set fra maskinens forside. Det gælder også for en opspænding, hvor maskindelen er rettet ind eller spændt om (vendt eller drejet), og med et drejet referencepunkt for emnet: råemnets boks placeres på bordet, og når referencepunktet drejes, ændrer det programmets akser, ikke hvilket hjørne nulpunktet ligger på.

En ny opspændings referencepunkt ligger i det globale referencepunkt, indtil du placerer det.

## Sådan ændrer du det

På WCS-siden kan du enten:

- klikke på et af de ni **Anchor on**-punkter (efter at have valgt dets Z-niveau), hvilket placerer referencepunktet med det samme; eller
- indtaste **X / Y / Z origin** og vinklerne og derefter klikke på **Set origin** nederst på siden, ved siden af **Close**. Knappen er nedtonet, når der ikke er noget indtastet, som venter på at blive anvendt.

Så længe indtastede værdier endnu ikke er anvendt, viser sidefoden **Origin not applied**. De bliver ikke anvendt, når du lukker siden. Kvartdrejningerne og **Level** anvendes med det samme.

Rullelisten til nulpunktforskydning (G54-G59) under siden vælger kun det ord, som postprocessoren skriver. Den flytter ikke referencepunktet.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
