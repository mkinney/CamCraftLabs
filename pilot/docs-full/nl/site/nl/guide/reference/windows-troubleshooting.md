+++
title = "Problemen oplossen onder Windows"
description = "Probeer een andere grafische backend, controleer een vastlopende pc en verzamel een bruikbaar probleemrapport."
weight = 6
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De app start niet of sluit meteen

Probeer een andere grafische backend: de weg waarlangs CamCraft zijn venster tekent. Sluit CamCraft, klik met de rechtermuisknop op de Windows-snelkoppeling, selecteer **Properties** en bewerk **Target**. Laat het pad van het uitvoerbare bestand tussen aanhalingstekens staan en voeg de optie toe na het afsluitende aanhalingsteken. Bijvoorbeeld, waarbij u het pad vervangt door dat van uw installatie:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Klik op **Apply** en start die snelkoppeling. Probeer één backend tegelijk:

- `--gpu-backend vulkan` gebruikt Vulkan. Op een geïntegreerde AMD-adapter probeert CamCraft Vulkan al vóór Direct3D 12. Als het scherm bij automatische keuze zwart wordt, begin dan met deze optie.
- `--gpu-backend dx12` gebruikt Direct3D 12, de eigen grafische interface van Windows. Een losse grafische kaart en een hybride laptop proberen deze backend nog steeds eerst.
- `--gpu-backend gl` gebruikt OpenGL, nog een grafische interface die kan helpen wanneer een stuurprogramma problemen heeft met de andere backends.

Deze opties repareren geen stuurprogramma en garanderen niet dat een backend op uw pc werkt. Noteer welke met succes starten. Verwijder de optie om terug te keren naar automatische selectie. Zie voor een benoemde foutmelding [Problemen oplossen](@/guide/reference/troubleshooting.md).

## De hele pc loopt vast of het scherm toont “sneeuw”

Een bevroren bureaublad of een verminkt beeld kan wijzen op een vastloper van het grafische stuurprogramma of de hardware, veroorzaakt terwijl CamCraft zijn 3D-weergave tekent. Dit is iets anders dan wanneer alleen het CamCraft-venster sluit. Aan het symptoom alleen is niet te zien welke component defect is. Eén melding betrof een desktop-Ryzen 5 met geïntegreerde Radeon-graphics; daaruit blijkt niet dat elke vergelijkbare pc hetzelfde probleem heeft.

Sla uw werk op voordat u gaat testen. Voer deze controles in volgorde uit en verander telkens maar één ding:

1. Installeer het nieuwste geschikte grafische stuurprogramma van [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) of [NVIDIA](https://www.nvidia.com/en-us/drivers/), passend bij uw grafische hardware en Windows-versie. Start opnieuw op en probeer het nogmaals.
2. Geïntegreerde graphics delen het werkgeheugen (RAM) van de pc. Als in uw BIOS een **XMP**- of **EXPO**-geheugenprofiel is ingeschakeld, probeer het dan uitgeschakeld om met de standaard RAM-instellingen te testen. Noteer de oorspronkelijke instelling, zodat u die kunt herstellen. Als het moederbord **UMA Frame Buffer Size** aanbiedt, is de gebruikelijke instelling **Auto** het uitgangspunt. Probeer een handmatige toewijzing van 2–4 GB alleen als de fabrikant van het moederbord dit ondersteunt en u genoeg RAM hebt; de beschikbare opties en geschikte groottes hangen af van het geïnstalleerde RAM. Dit is een diagnostische proef, geen bewezen oplossing voor het vastlopen. Het reserveert RAM voor de graphics en laat minder over voor Windows. Zie [de UMA-richtlijnen van AMD](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Kijk op de ondersteuningspagina van de fabrikant van de pc of het moederbord of er een BIOS-update is. Volg de instructies van die fabrikant voor uw exacte model en zorg dat de voeding gedurende de hele update aangesloten blijft.
4. Vergelijk de temperaturen van CPU en grafische hardware met de grenswaarden van de hardwarefabrikant. Stop met testen als de temperaturen boven die grenswaarden uitkomen. Controleer de koeling en zoek hardwareondersteuning als de pc instabiel blijft.

## De pc zelf testen

Sla eerst uw werk op en sluit andere toepassingen. Stresstests kunnen een instabiele pc laten vastlopen of opnieuw laten opstarten. Deze softwaregereedschappen hebben gratis edities voor persoonlijk gebruik; ze worden genoemd als diagnostische mogelijkheden, niet aanbevolen door CamCraft:

| Gereedschap | Wat het controleert |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Test het RAM na opstarten vanaf een USB-stick. Volg de instructies van het programma voor het gereedmaken van de USB-stick; het schrijven van de testimage wist de geselecteerde USB-stick. |
| [OCCT](https://www.ocbase.com/occt) | Test de stabiliteit van CPU, RAM en graphics, met temperatuurbewaking. Voer één test tegelijk uit. |
| [HWiNFO64](https://www.hwinfo.com/) | Toont hardwaresensoren, waaronder de temperaturen van CPU en grafische hardware; het voert er zelf geen stresstests op uit. |

Een geslaagde test bewijst niet dat elke component of elk stuurprogramma in orde is. Noteer fouten en temperaturen in plaats van een vastlopende pc herhaaldelijk door dezelfde test te dwingen.

## Wat u ons moet sturen

Vermeld de **versie** van CamCraft, uw Windows-versie, welke backend u hebt geprobeerd en de exacte stap waarbij het misging. Geef aan of alleen CamCraft is gesloten of de hele pc niet meer reageerde. Voeg de fouttekst toe en een klein project dat het probleem reproduceert, als u er een kunt delen.

Druk op **Windows+R**, typ `dxdiag`, druk op **Enter** en kies vervolgens **Save All Information**. Het rapport beschrijft uw grafische hardware en stuurprogramma's. Het bevat de **pc-naam**. Lees het rapport voordat u het deelt en verwijder persoonlijke gegevens die u niet openbaar wilt maken.

CamCraft houdt een logbestand bij, `%APPDATA%\camcraft\camcraft.log`, en schrijft dezelfde diagnostische gegevens naar de terminal van waaruit het is gestart. Bij elke start wordt er aan het bestand toegevoegd. Om het te vinden drukt u op **Windows+R**, typt u `%APPDATA%\camcraft` en drukt u op **Enter**.

Om een andere grafische backend te proberen, opent u **Command Prompt** (`cmd.exe`) en voert u het volgende uit, met het pad van uw uitvoerbare bestand:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduceer het probleem en sluit CamCraft. Controleer het logbestand op persoonlijke gegevens voordat u het deelt. Als de hele pc vastloopt, worden de laatste meldingen mogelijk niet weggeschreven.

Stuur het rapport en het beschikbare logbestand in een [GitHub-issue](https://github.com/NeoTech/Camcraft/issues) of via de [CamCraft Discord](https://discord.gg/bBWjkAgX5). Meldingen daar kunnen openbaar zijn.

## Windows op ARM en virtuele machines

De Windows-release is een x64-build. Windows 11 op ARM voert deze uit via x64-emulatie, wat extra overhead geeft. Virtuele machines zijn ook afhankelijk van de grafische adapters en stuurprogramma's die ze aan Windows aanbieden.

Op één gemelde virtuele ARM-machine van Parallels draaide CamCraft met een softwarerenderer, die op de CPU tekent en trager was. Dit is een gemeld resultaat van die configuratie, geen garantie voor compatibiliteit met andere VM's of ARM-pc's. Vermeld het VM-product, de Windows-versie en de grafische adapter in uw rapport.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
