> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Sonderingsoperation: var varje postprocessor sparar resultatet

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Operationen Probe rör vid detaljen med en mätsond och mäter den. I läget **Bore** och läget **Boss** (knast) mäter den formelementets centrum i X och Y, och även diameterfelet i X och Y: den uppmätta bredden minus den nominella diametern, i programmets enhet (mm eller tum). Ett positivt fel betyder att formelementet är större än nominellt, ett negativt fel att det är mindre.

Programmet sparar varje värde i en parameter i styrsystemet. Tabellen anger parametrarna för varje post. För en urborrning eller en knast är centrumavvikelserna de två första parametrarna (X, sedan Y), och diameterfelen är de två följande.

| Postprocessa | Centrumavvikelse X, Y | Diameterfel X, Y | Var du läser värdena |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-rad för varje värde, utan stopp |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-rad för varje värde, utan stopp |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Endast mätning: `#3006`-stoppet anger dem |
| Haas | `#190`, `#191` | `#192`, `#193` | Endast mätning: `#3006`-stoppet anger dem |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Endast mätning: `#3006`-stoppet anger dem |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Endast mätning: `#3006`-stoppet anger dem |
| Mazak | `#190`, `#191` | `#192`, `#193` | Endast mätning: stoppkommentaren före `M00` anger dem |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Endast mätning: `MSG` före `M0` anger dem |

- I Haas-posten är den första parametern postalternativet `probeResultVar` (190 när det inte är inställt). Diameterfelen följer efter avvikelserna: med `probeResultVar` 500 är de `#502` och `#503`. Ett värde som skulle hamna utanför de gemensamma variablerna (`#100`-`#199`, `#500`-`#999`) eller på en utlösningsvariabel avvisas när du postar.
- Styrsystemen av Fanuc-typ (Fanuc, Haas, Doosan DNM, Mach4, Mazak) och Siemens 840D visar ett meddelande endast i samband med ett stopp. När operationen ställer in en arbetsoffset stannar programmet inte för värdena: läs parametrarna på styrsystemets variabelsida.
- Diameterfelet rapporteras endast. Det har ingen toleranskontroll, och det ändrar inte någon arbetsoffset eller verktygsoffset.
- Ett spår eller en rektangel som mäts längs endast en axel har bara en avvikelse och ett diameterfel: för ett Y-spår är de `#190` och `#191`.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
