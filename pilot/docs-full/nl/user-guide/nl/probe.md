> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Sondebewerking: waar elke post het resultaat bewaart

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

De bewerking Probe raakt het stuk aan met een tastsonde en meet het. In de modus **Bore** en **Boss** meet de bewerking het middelpunt van het kenmerk op X en Y, en ook de diameterfout in X en Y: de gemeten breedte min de nominale diameter, in de eenheid van het programma (mm of inch). Een positieve fout betekent dat het kenmerk groter is dan nominaal, een negatieve fout dat het kleiner is.

Het programma bewaart elke waarde in een parameter van de besturing. De tabel noemt de parameters voor elke post. Bij een boring of een nok zijn de middelpuntafwijkingen de eerste twee parameters (X, daarna Y) en de diameterfouten de volgende twee.

| Post | Middelpuntafwijking X, Y | Diameterfout X, Y | Waar u de waarden afleest |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Een `DEBUG`-regel voor elke waarde, zonder stop |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Een `DEBUG`-regel voor elke waarde, zonder stop |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Alleen meten: de `#3006`-stop noemt ze |
| Haas | `#190`, `#191` | `#192`, `#193` | Alleen meten: de `#3006`-stop noemt ze |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Alleen meten: de `#3006`-stop noemt ze |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Alleen meten: de `#3006`-stop noemt ze |
| Mazak | `#190`, `#191` | `#192`, `#193` | Alleen meten: het stopcommentaar vóór `M00` noemt ze |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Alleen meten: de `MSG` vóór `M0` noemt ze |

- Bij de Haas-post is de eerste parameter de postoptie `probeResultVar` (190 als die niet is ingesteld). De diameterfouten volgen op de afwijkingen: met `probeResultVar` 500 zijn dat `#502` en `#503`. Een waarde die buiten de gemeenschappelijke variabelen (`#100`-`#199`, `#500`-`#999`) of op een trip-variabele terecht zou komen, wordt bij het posten geweigerd.
- De besturingen in Fanuc-stijl (Fanuc, Haas, Doosan DNM, Mach4, Mazak) en de Siemens 840D tonen een melding alleen bij een stop. Wanneer de bewerking een nulpuntverschuiving instelt, stopt het programma niet voor de waarden: lees de parameters af op de variabelenpagina van de besturing.
- De diameterfout wordt alleen gerapporteerd. Er is geen tolerantietest voor, en de fout wijzigt geen nulpuntverschuiving en geen gereedschapscorrectie.
- Een gleuf of een rechthoek die slechts op één as wordt gemeten, heeft één afwijking en één diameterfout: bij een Y-gleuf zijn dat `#190` en `#191`.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
