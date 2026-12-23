> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Hvor arbeidsorigo er, og hvordan du endrer det

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Hver oppspenning har ett arbeidsorigo (WCS). Det er punktet som programmet kaller X0 Y0 Z0, og punktet du tøtsjer av mot på maskinen. Hvis maskinens nullpunkt og origo i CamCraft ikke er samme punkt, kjører programmet snittene på feil sted, for eksempel i luften over delen. Kontroller det før det første snittet.

## Hvor CamCraft sier at origo er

- **WCS-siden** (klikk på oppspenningens **WCS**-rad i objekttreet). Linjen under overskriften forklarer med ord hvor origo er, for eksempel `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Oppspenningsarket** har den samme teksten på `origin:`-linjen, under WCS-tallene.
- **Visningsvinduet** tegner origo som WCS-aksekorset med tre akser.

Teksten angir origo i forhold til emneboksen, eller i forhold til modellens ytre grenser når det ikke finnes noe emne. Venstre og høyre går langs X, foran og bak langs Y (du står foran, ved -Y), og bunn og topp langs Z. Et origo som ikke ligger i et hjørne, midt på en kant eller i sentrum av boksen, oppgis i stedet som avstander fra boksens venstre side, front og topp.

Teksten benevner alltid emnet slik det står på maskinbordet, sett fra fronten av maskinen. Dette gjelder for en oppspenning der delen er innrettet eller spent opp på nytt (snudd eller rotert), og med et rotert arbeidsorigo: Emneboksen plasseres på bordet, og å rotere origo endrer programmets akser, ikke hvilket hjørne nullpunktet ligger i.

Origo i en ny oppspenning ligger i verdensorigo til du plasserer det.

## Slik endrer du det

På WCS-siden kan du enten:

- klikke på ett av de ni **Anchor on**-punktene (etter at du har valgt Z-nivået for det), som plasserer origo umiddelbart, eller
- skrive inn **X / Y / Z origin** og vinklene, og deretter klikke på **Set origin** nederst på siden, ved siden av **Close**. Knappen er nedtonet så lenge ingen innskrevne verdier venter på å bli tatt i bruk.

Så lenge innskrevne verdier ennå ikke er tatt i bruk, viser bunnfeltet **Origin not applied**. Å lukke siden tar dem ikke i bruk. Kvartdreiningene og **Level** tas i bruk umiddelbart.

Rullegardinlisten for nullpunktsforflytning (G54-G59) under siden velger bare hvilket ord postprosessoren skriver. Den flytter ikke origo.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
