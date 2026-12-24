> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Sondeoperationen: hvor hver post gemmer resultatet

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Sondeoperationen berører maskindelen med en tastesonde og måler den. I tilstandene **Bore** og **Boss** måler den elementets centrum på X og Y og desuden diameterfejlen i X og Y: den målte bredde minus den nominelle diameter, i programmets enhed (mm eller inch). En positiv fejl betyder, at elementet er større end nominelt, en negativ fejl, at det er mindre.

Programmet gemmer hver værdi i en parameter i styringen. Tabellen angiver parametrene for hver post. På en boring eller en tap er centerafvigelserne de første to parametre (X, derefter Y), og diameterfejlene er de næste to.

| Post | Centerafvigelse X, Y | Diameterfejl X, Y | Hvor du aflæser værdierne |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-linje for hver værdi, uden stop |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | En `DEBUG`-linje for hver værdi, uden stop |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppet nævner dem |
| Haas | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppet nævner dem |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppet nævner dem |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Kun måling: `#3006`-stoppet nævner dem |
| Mazak | `#190`, `#191` | `#192`, `#193` | Kun måling: stopkommentaren før `M00` nævner dem |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Kun måling: `MSG` før `M0` nævner dem |

- I Haas-postprocessoren er den første parameter postindstillingen `probeResultVar` (190, når den ikke er angivet). Diameterfejlene følger efter afvigelserne: Med `probeResultVar` 500 er de `#502` og `#503`. En værdi, der ville havne uden for de fælles variabler (`#100`-`#199`, `#500`-`#999`) eller på en trip-variabel, afvises, når du postprocesserer.
- Styringerne i Fanuc-stil (Fanuc, Haas, Doosan DNM, Mach4, Mazak) og Siemens 840D viser kun en meddelelse sammen med et stop. Når operationen sætter en nulpunktforskydning, stopper programmet ikke for værdierne: Aflæs parametrene på styringens variabelside.
- Diameterfejlen bliver kun rapporteret. Den har ingen tolerancetest, og den ændrer ikke en nulpunktforskydning eller en værktøjskorrektur.
- En not eller et rektangel, der kun måles på én akse, har én afvigelse og én diameterfejl: På en Y-not er de `#190` og `#191`.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
