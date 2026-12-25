> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operació Probe (palpador): on desa el resultat cada postprocessador

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

L'operació Probe toca la peça amb un palpador de contacte i la mesura. En el mode **Bore** i **Boss** mesura el centre de l'element en X i Y, i també l'error de diàmetre en X i Y: l'amplada mesurada menys el diàmetre nominal, en la unitat del programa (mm o polzades). Un error positiu significa que l'element és més gran que el nominal, i un error negatiu, que és més petit.

El programa desa cada valor en un paràmetre del control. La taula indica els paràmetres de cada postprocessador. En un forat o un ressalt, les desviacions del centre són els dos primers paràmetres (X i després Y), i els errors de diàmetre són els dos següents.

| Postprocessador | Desviació del centre X, Y | Error de diàmetre X, Y | On es llegeixen els valors |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Una línia `DEBUG` per a cada valor, sense aturada |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Una línia `DEBUG` per a cada valor, sense aturada |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Només mesura: l'aturada `#3006` els indica |
| Haas | `#190`, `#191` | `#192`, `#193` | Només mesura: l'aturada `#3006` els indica |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Només mesura: l'aturada `#3006` els indica |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Només mesura: l'aturada `#3006` els indica |
| Mazak | `#190`, `#191` | `#192`, `#193` | Només mesura: el comentari d'aturada anterior a `M00` els indica |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Només mesura: el `MSG` anterior a `M0` els indica |

- Al postprocessador Haas, el primer paràmetre és l'opció del postprocessador `probeResultVar` (190 quan no s'ha definit). Els errors de diàmetre van a continuació de les desviacions: amb `probeResultVar` 500 són `#502` i `#503`. Un valor que quedaria fora de les variables comunes (`#100`-`#199`, `#500`-`#999`) o en una variable de disparament del palpador es rebutja quan executeu el postprocessador.
- Els controls numèrics de tipus Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) i el Siemens 840D només mostren un missatge amb una aturada. Quan l'operació defineix un decalatge d'origen, el programa no s'atura per mostrar els valors: llegiu els paràmetres a la pàgina de variables del control.
- De l'error de diàmetre només se n'informa. No té cap comprovació de tolerància, i no modifica cap decalatge d'origen ni cap corrector d'eina.
- Una ranura o un rectangle que es mesura només en un eix té una sola desviació i un sol error de diàmetre: en una ranura en Y són `#190` i `#191`.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
