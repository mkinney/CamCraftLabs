+++
title = "Fejlfinding i Windows"
description = "Prøv en anden grafikbackend, undersøg en pc, der fryser, og indsaml en brugbar fejlrapport."
weight = 6
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Appen starter ikke eller lukker med det samme

Prøv en anden grafikbackend: den vej, CamCraft bruger til at tegne sit vindue. Luk CamCraft, højreklik på programmets Windows-genvej, vælg **Properties**, og redigér **Target**. Behold stien til den eksekverbare fil i anførselstegn, og tilføj indstillingen efter det afsluttende anførselstegn. For eksempel, hvor du erstatter stien med din egen installation:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klik på **Apply**, og start den genvej. Prøv én backend ad gangen:

- `--gpu-backend vulkan` bruger Vulkan. På en integreret AMD-adapter prøver CamCraft allerede Vulkan før Direct3D 12. Hvis skærmen bliver sort ved automatisk valg, så start med denne indstilling.
- `--gpu-backend dx12` bruger Direct3D 12, Windows' indbyggede grafikgrænseflade. Et dedikeret grafikkort og en hybrid bærbar prøver stadig denne backend først.
- `--gpu-backend gl` bruger OpenGL, en anden grafikgrænseflade, der kan hjælpe, når en driver har problemer med de andre backends.

Disse indstillinger reparerer ikke en driver og garanterer ikke, at en backend virker på din pc. Notér, hvilke der starter uden fejl. Fjern indstillingen for at vende tilbage til automatisk valg. Hvis du får en fejlmeddelelse med et navn, se [Fejlfinding](@/guide/reference/troubleshooting.md).

## Hele pc'en fryser, eller skærmen viser “sne”

Et fastfrosset skrivebord eller et forvrænget skærmbillede kan tyde på, at grafikdriveren eller hardwaren er gået i hårdknude, mens CamCraft tegner sin 3D-visning. Det er noget andet, end at kun CamCraft-vinduet lukker. Symptomet alene kan ikke udpege den defekte komponent. Én rapport drejede sig om en stationær Ryzen 5 med indbygget Radeon-grafik; den viser ikke, at alle lignende pc'er har det samme problem.

Gem dit arbejde, før du tester. Prøv disse kontroller i rækkefølge, og ændr kun én ting ad gangen:

1. Installér den nyeste passende grafikdriver fra [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) eller [NVIDIA](https://www.nvidia.com/en-us/drivers/), som svarer til din grafikhardware og Windows-version. Genstart, og prøv igen.
2. Integreret grafik deler pc'ens arbejdshukommelse (RAM). Hvis din BIOS har en **XMP**- eller **EXPO**-hukommelsesprofil slået til, så prøv at slå den fra for at teste med standardindstillingerne for RAM. Notér den oprindelige indstilling, så du kan gendanne den. Hvis bundkortet har **UMA Frame Buffer Size**, er den sædvanlige indstilling **Auto** udgangspunktet. Prøv kun en manuel tildeling på 2–4 GB, hvis bundkortproducenten understøtter det, og du har nok RAM; de tilgængelige valg og passende størrelser afhænger af den installerede RAM. Dette er et forsøg til fejlfinding, ikke en dokumenteret løsning på, at pc'en fryser. Det reserverer RAM til grafik og efterlader mindre til Windows. Se [AMD's vejledning om UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Se på supportsiden hos producenten af pc'en eller bundkortet, om der er en BIOS-opdatering. Følg producentens anvisninger for præcis din model, og sørg for, at strømmen er tilsluttet under hele opdateringen.
4. Kontrollér CPU- og grafiktemperaturerne i forhold til hardwareproducentens grænser. Stop testen, hvis temperaturerne stiger ud over disse grænser. Kontrollér kølingen, og søg hjælp til hardwaren, hvis pc'en fortsat er ustabil.

## Test af selve pc'en

Gem dit arbejde, og luk andre programmer først. Stresstest kan få en ustabil pc til at fryse eller genstarte. Disse værktøjer findes i gratisudgaver til personlig brug; de nævnes som muligheder til fejlfinding og er ikke anbefalet af CamCraft:

| Værktøj | Hvad det kontrollerer |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Tester RAM efter opstart fra et USB-drev. Følg programmets anvisninger til klargøring af USB-drevet; når testaftrykket skrives, slettes det valgte USB-drev. |
| [OCCT](https://www.ocbase.com/occt) | Tester stabiliteten af CPU, RAM og grafik med temperaturovervågning. Kør én test ad gangen. |
| [HWiNFO64](https://www.hwinfo.com/) | Viser hardwaresensorer, herunder CPU- og grafiktemperaturer; det stresstester dem ikke selv. |

En bestået test beviser ikke, at alle komponenter eller drivere er i orden. Notér fejl og temperaturer i stedet for gentagne gange at tvinge en pc, der fryser, gennem den samme test.

## Hvad du skal sende til os

Oplys CamCraft-**versionen**, din Windows-version, hvilken backend du prøvede, og det præcise trin, hvor det gik galt. Skriv, om kun CamCraft lukkede, eller om hele pc'en holdt op med at reagere. Vedlæg fejlteksten og et lille projekt, der genskaber fejlen, hvis du kan dele et.

Tryk på **Windows+R**, skriv `dxdiag`, tryk på **Enter**, og vælg derefter **Save All Information**. Rapporten beskriver din grafikhardware og dine drivere. Den indeholder **pc-navnet**. Læs rapporten, før du deler den, og fjern personlige oplysninger, som du ikke vil offentliggøre.

CamCraft fører en logfil, `%APPDATA%\camcraft\camcraft.log`, og skriver de samme diagnoseoplysninger til den terminal, programmet startes fra. Hver start føjer til filen. Du finder den ved at trykke på **Windows+R**, skrive `%APPDATA%\camcraft` og trykke på **Enter**.

Hvis du vil prøve en anden grafikbackend, skal du åbne **Command Prompt** (`cmd.exe`) og køre følgende med stien til din programfil:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Genskab problemet, og luk CamCraft. Gennemgå loggen for personlige oplysninger, før du deler den. Hvis hele pc'en fryser, bliver de sidste meddelelser måske ikke skrevet.

Send rapporten og den tilgængelige log i et [GitHub-issue](https://github.com/NeoTech/Camcraft/issues) eller på [CamCrafts Discord](https://discord.gg/bBWjkAgX5). Indlæg dér kan være offentlige.

## Windows på ARM og virtuelle maskiner

Windows-udgaven er en x64-build. Windows 11 på ARM kører den via x64-emulering, hvilket giver ekstra overhead. Virtuelle maskiner afhænger også af de grafikadaptere og drivere, som de stiller til rådighed for Windows.

Der er meldt om en virtuel Parallels-maskine på ARM, som kørte CamCraft med en softwarerenderer, der tegner på CPU'en og var langsommere. Dette er et indberettet resultat fra den konfiguration, ikke en garanti for kompatibilitet med andre virtuelle maskiner eller ARM-pc'er. Oplys VM-produktet, Windows-versionen og grafikadapteren i din rapport.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
