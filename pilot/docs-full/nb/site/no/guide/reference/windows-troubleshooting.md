+++
title = "Feilsøking i Windows"
description = "Prøv en annen grafikk-backend, undersøk en PC som fryser, og samle inn en nyttig problemrapport."
weight = 6
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Appen starter ikke eller lukkes med en gang

Prøv en annen grafikk-backend: veien CamCraft bruker for å tegne vinduet sitt. Lukk CamCraft, høyreklikk på Windows-snarveien til programmet, velg **Properties** og rediger **Target**. La banen til den kjørbare filen stå i anførselstegn, og legg til alternativet etter det avsluttende anførselstegnet. For eksempel, der du erstatter banen med din egen installasjon:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klikk på **Apply** og start den snarveien. Prøv én backend om gangen:

- `--gpu-backend vulkan` bruker Vulkan. På et integrert AMD-skjermkort prøver CamCraft allerede Vulkan før Direct3D 12. Hvis skjermen blir svart ved automatisk valg, starter du med dette alternativet.
- `--gpu-backend dx12` bruker Direct3D 12, det innebygde grafikkgrensesnittet i Windows. Et dedikert skjermkort, og en hybrid bærbar PC, prøver fortsatt denne backenden først.
- `--gpu-backend gl` bruker OpenGL, et annet grafikkgrensesnitt som kan hjelpe når en driver har problemer med de andre backendene.

Disse alternativene reparerer ikke en driver og garanterer ikke at en backend virker på PC-en din. Noter hvilke som starter uten problemer. Fjern alternativet for å gå tilbake til automatisk valg. Hvis du får en bestemt feilmelding, se [Feilsøking](@/guide/reference/troubleshooting.md).

## Hele PC-en fryser eller skjermen viser «snø»

Et frosset skrivebord eller et ødelagt skjermbilde kan tyde på at grafikkdriveren eller maskinvaren har hengt seg mens CamCraft tegner 3D-visningen. Dette er noe annet enn at bare CamCraft-vinduet lukkes. Symptomet alene kan ikke vise hvilken komponent som er defekt. Én rapport gjaldt en stasjonær Ryzen 5 med integrert Radeon-grafikk; den fastslår ikke at alle lignende PC-er har det samme problemet.

Lagre arbeidet ditt før du tester. Prøv disse kontrollene i rekkefølge, og endre én ting om gangen:

1. Installer den nyeste passende grafikkdriveren fra [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) eller [NVIDIA](https://www.nvidia.com/en-us/drivers/), som samsvarer med grafikkmaskinvaren og Windows-versjonen din. Start på nytt og prøv igjen.
2. Integrert grafikk deler PC-ens arbeidsminne (RAM). Hvis en **XMP**- eller **EXPO**-minneprofil er aktivert i BIOS, kan du prøve å slå den av for å teste med standardinnstillingene for RAM. Noter den opprinnelige innstillingen slik at du kan gjenopprette den. Hvis hovedkortet har **UMA Frame Buffer Size**, er den vanlige innstillingen **Auto** utgangspunktet. Prøv en manuell tildeling på 2–4 GB bare hvis hovedkortprodusenten støtter det og du har nok RAM; tilgjengelige valg og passende størrelser avhenger av installert RAM. Dette er et diagnostisk forsøk, ikke en dokumentert løsning mot frysing. Det reserverer RAM til grafikk og etterlater mindre til Windows. Se [AMDs veiledning om UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Se etter en BIOS-oppdatering på støttesiden til produsenten av PC-en eller hovedkortet. Følg produsentens instruksjoner for akkurat din modell, og sørg for at strømmen er tilkoblet under hele oppdateringen.
4. Kontroller temperaturene på CPU og grafikk mot maskinvareprodusentens grenser. Stopp testingen hvis temperaturene stiger over disse grensene. Kontroller kjølingen, og søk maskinvarestøtte hvis PC-en fortsatt er ustabil.

## Teste selve PC-en

Lagre arbeidet og lukk andre programmer først. Stresstester kan få en ustabil PC til å fryse eller starte på nytt. Disse verktøyene har gratisutgaver for personlig bruk; de er nevnt som alternativer for diagnostikk, ikke som anbefalinger fra CamCraft:

| Verktøy | Hva det kontrollerer |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Tester RAM etter oppstart fra en USB-stasjon. Følg programmets instruksjoner for klargjøring av USB-stasjonen; når testavbildningen skrives, slettes den valgte USB-stasjonen. |
| [OCCT](https://www.ocbase.com/occt) | Tester stabiliteten til CPU, RAM og grafikk, med temperaturovervåking. Kjør én test om gangen. |
| [HWiNFO64](https://www.hwinfo.com/) | Viser maskinvaresensorer, blant annet temperaturer på CPU og grafikk; det stresstester dem ikke selv. |

En bestått test beviser ikke at alle komponenter eller drivere er i orden. Noter feil og temperaturer i stedet for gjentatte ganger å tvinge en PC som fryser, gjennom den samme testen.

## Hva du skal sende oss

Oppgi CamCraft-**versjonen**, Windows-versjonen din, hvilken backend du prøvde, og nøyaktig i hvilket trinn det sviktet. Si om bare CamCraft lukket seg, eller om hele PC-en sluttet å svare. Ta med feilteksten og et lite prosjekt som gjenskaper feilen, hvis du kan dele et.

Trykk **Windows+R**, skriv `dxdiag`, trykk **Enter**, og velg deretter **Save All Information**. Rapporten beskriver grafikkmaskinvaren og driverne dine. Den inneholder **PC name**. Les rapporten før du deler den, og fjern personopplysninger du ikke vil offentliggjøre.

CamCraft fører en loggfil, `%APPDATA%\camcraft\camcraft.log`, og skriver den samme diagnostikken til terminalen programmet startes fra. Hver oppstart legger til i filen. Du finner den ved å trykke **Windows+R**, skrive `%APPDATA%\camcraft` og trykke **Enter**.

Hvis du vil prøve en annen grafikkbackend, åpner du **Command Prompt** (`cmd.exe`) og kjører følgende, med filstien til din egen kjørbare fil:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Gjenskap problemet og lukk CamCraft. Se gjennom loggen etter personopplysninger før du deler den. Hvis hele PC-en fryser, kan det hindre at de siste meldingene blir skrevet.

Send rapporten og den tilgjengelige loggen i en [GitHub-sak](https://github.com/NeoTech/Camcraft/issues) eller på [CamCraft Discord](https://discord.gg/bBWjkAgX5). Rapporter der kan være offentlige.

## Windows on ARM og virtuelle maskiner

Windows-utgaven er et x64-bygg. Windows 11 on ARM kjører den gjennom x64-emulering, noe som gir ekstra belastning. Virtuelle maskiner er også avhengige av grafikkortene og driverne de gjør tilgjengelige for Windows.

En rapportert virtuell Parallels ARM-maskin kjørte CamCraft med en programvarerenderer, som tegner på CPU-en og var tregere. Dette er et rapportert resultat fra det oppsettet, ikke en garanti for kompatibilitet for andre VM-er eller ARM-PC-er. Oppgi VM-produktet, Windows-versjonen og grafikkortet i rapporten din.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
