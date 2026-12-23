> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operace dotykové sondy (Probe): kam který postprocesor ukládá výsledek

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Operace Probe se dotkne součásti dotykovou sondou a změří ji. V režimu **Bore** a **Boss** změří střed prvku v X a Y a také chybu průměru v X a Y: naměřenou šířku minus jmenovitý průměr, v jednotkách programu (mm nebo palce). Kladná chyba znamená, že prvek je větší než jmenovitý, záporná chyba, že je menší.

Program ukládá každou hodnotu do parametru řídicího systému. Tabulka uvádí parametry pro každý postprocesor. U díry nebo nálitku jsou odchylky středu první dva parametry (X, potom Y) a chyby průměru jsou následující dva.

| Postprocesor | Odchylka středu X, Y | Chyba průměru X, Y | Kde hodnoty přečtete |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Řádek `DEBUG` pro každou hodnotu, bez zastavení |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Řádek `DEBUG` pro každou hodnotu, bez zastavení |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Pouze měření: uvádí je zastavení `#3006` |
| Haas | `#190`, `#191` | `#192`, `#193` | Pouze měření: uvádí je zastavení `#3006` |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Pouze měření: uvádí je zastavení `#3006` |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Pouze měření: uvádí je zastavení `#3006` |
| Mazak | `#190`, `#191` | `#192`, `#193` | Pouze měření: uvádí je komentář k zastavení před `M00` |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Pouze měření: uvádí je `MSG` před `M0` |

- U postprocesoru Haas je prvním parametrem volba postprocesoru `probeResultVar` (190, pokud není nastavena). Odchylky průměru následují za odchylkami středu: s `probeResultVar` 500 jsou to `#502` a `#503`. Hodnota, která by padla mimo společné proměnné (`#100`-`#199`, `#500`-`#999`) nebo na proměnnou sepnutí sondy, je při postprocesingu odmítnuta.
- Řídicí systémy ve stylu Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) a Siemens 840D zobrazují hlášení pouze při zastavení. Když operace nastavuje posunutí počátku, program se kvůli hodnotám nezastaví: přečtěte si parametry na stránce proměnných řídicího systému.
- Odchylka průměru se pouze hlásí. Neprovádí se u ní žádná kontrola tolerance a nemění posunutí počátku ani ofset nástroje.
- Drážka nebo obdélník, které se měří jen v jedné ose, mají jen jednu odchylku středu a jednu odchylku průměru: u drážky v ose Y jsou to `#190` a `#191`.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
