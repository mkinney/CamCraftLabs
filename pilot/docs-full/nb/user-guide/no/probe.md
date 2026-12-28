> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Probe-operasjonen (touch-probe): hvor hver post lagrer resultatet

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Probe-operasjonen berører delen med en touch-probe og måler den. I modusene **Bore** og **Boss** måler den senteret til elementet på X og Y, og også diameterfeilen i X og Y: den målte bredden minus den nominelle diameteren, i programmets enhet (mm eller tommer). En positiv feil betyr at elementet er større enn nominelt, en negativ feil at det er mindre.

Programmet lagrer hver verdi i en parameter i styringen. Tabellen nevner parameterne for hver post. På en boring eller en boss er senteravvikene de to første parameterne (X, deretter Y), og diameterfeilene er de to neste.

| Post | Senteravvik X, Y | Diameterfeil X, Y | Hvor du leser verdiene |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-linje for hver verdi, uten stopp |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-linje for hver verdi, uten stopp |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppen nevner dem |
| Haas | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppen nevner dem |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppen nevner dem |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppen nevner dem |
| Mazak | `#190`, `#191` | `#192`, `#193` | Kun måling: stoppkommentaren før `M00` nevner dem |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Kun måling: `MSG` før `M0` nevner dem |

- På Haas-postprosessoren er den første parameteren postalternativet `probeResultVar` (190 når det ikke er satt). Diameterfeilene følger etter avvikene: når `probeResultVar` er 500, er de `#502` og `#503`. En verdi som ville havne utenfor fellesvariablene (`#100`-`#199`, `#500`-`#999`) eller på en utløservariabel, avvises når du postprosesserer.
- Styringene av Fanuc-typen (Fanuc, Haas, Doosan DNM, Mach4, Mazak) og Siemens 840D viser en melding bare sammen med en stopp. Når operasjonen setter en nullpunktsforflytning, stopper ikke programmet for verdiene: les parameterne på variabelsiden i styringen.
- Diameterfeilen blir bare rapportert. Den har ingen toleransetest, og den endrer verken en nullpunktsforflytning eller en verktøyforskyvning.
- En not eller et rektangel som måles bare på én akse, har ett avvik og én diameterfeil: på en not i Y er de `#190` og `#191`.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
