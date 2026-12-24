> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operacija Probe: gdje svaki postprocesor čuva rezultat

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Operacija Probe dodiruje dio dodirnom sondom i mjeri ga. U režimima **Bore** i **Boss** mjeri središte elementa po X i Y, kao i grešku prečnika po X i Y: izmjerenu širinu umanjenu za nazivni prečnik, u jedinici programa (mm ili inč). Pozitivna greška znači da je element veći od nazivne mjere, a negativna da je manji.

Program svaku vrijednost čuva u parametru upravljačke jedinice. U tabeli su navedeni parametri za svaki postprocesor. Kod provrta ili ispusta odstupanja središta su prva dva parametra (X, zatim Y), a greške prečnika sljedeća dva.

| Pokretanje postprocesora | Odstupanje središta X, Y | Greška prečnika X, Y | Gdje očitavate vrijednosti |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Red `DEBUG` za svaku vrijednost, bez zaustavljanja |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Red `DEBUG` za svaku vrijednost, bez zaustavljanja |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: zaustavljanje `#3006` ih navodi |
| Haas | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: zaustavljanje `#3006` ih navodi |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: zaustavljanje `#3006` ih navodi |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: zaustavljanje `#3006` ih navodi |
| Mazak | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: komentar uz zaustavljanje prije `M00` ih navodi |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Samo mjerenje: `MSG` prije `M0` ih navodi |

- Kod postprocesora za Haas prvi parametar određuje opcija postprocesora `probeResultVar` (190 kada nije zadana). Greške prečnika slijede iza odstupanja: kada je `probeResultVar` 500, to su `#502` i `#503`. Vrijednost koja bi pala izvan zajedničkih varijabli (`#100`-`#199`, `#500`-`#999`) ili na varijablu okidanja odbija se kada pokrenete postprocesor.
- Upravljačke jedinice tipa Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) i Siemens 840D prikazuju poruku samo uz zaustavljanje. Kada operacija postavlja nultu tačku radnog predmeta, program se ne zaustavlja radi vrijednosti: očitajte parametre na stranici varijabli upravljačke jedinice.
- Greška prečnika se samo prijavljuje. Za nju nema provjere tolerancije i ona ne mijenja ni nultu tačku radnog predmeta ni korekciju alata.
- Kanal ili pravougaonik koji se mjeri samo po jednoj osi ima jedno odstupanje i jednu grešku prečnika: kod kanala po osi Y to su `#190` i `#191`.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
