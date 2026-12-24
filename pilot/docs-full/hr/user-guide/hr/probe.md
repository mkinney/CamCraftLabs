> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operacija Probe: gdje svaki postprocesor sprema rezultat

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Operacija Probe dodiruje dio dodirnom sondom i mjeri ga. U načinima **Bore** i **Boss** mjeri središte značajke po X i Y te pogrešku promjera po X i Y: izmjerenu širinu umanjenu za nazivni promjer, u jedinici programa (mm ili inch). Pozitivna pogreška znači da je značajka veća od nazivne mjere, a negativna da je manja.

Program sprema svaku vrijednost u parametar upravljačke jedinice. U tablici su navedeni parametri za svaki postprocesor. Kod provrta ili ispusta odstupanja središta su prva dva parametra (X, zatim Y), a pogreške promjera sljedeća dva.

| Postprocesiranje | Odstupanje središta X, Y | Pogreška promjera X, Y | Gdje očitavate vrijednosti |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Redak `DEBUG` za svaku vrijednost, bez zaustavljanja |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Redak `DEBUG` za svaku vrijednost, bez zaustavljanja |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: navodi ih zaustavljanje `#3006` |
| Haas | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: navodi ih zaustavljanje `#3006` |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: navodi ih zaustavljanje `#3006` |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: navodi ih zaustavljanje `#3006` |
| Mazak | `#190`, `#191` | `#192`, `#193` | Samo mjerenje: navodi ih komentar zaustavljanja ispred `M00` |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Samo mjerenje: navodi ih `MSG` ispred `M0` |

- Kod postprocesora za Haas prvi je parametar opcija postprocesora `probeResultVar` (190 ako nije postavljena). Pogreške promjera slijede iza odstupanja: uz `probeResultVar` 500 to su `#502` i `#503`. Vrijednost koja bi završila izvan zajedničkih varijabli (`#100`-`#199`, `#500`-`#999`) ili na varijabli okidanja odbija se pri postprocesiranju.
- Upravljačke jedinice tipa Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) i Siemens 840D prikazuju poruku samo uz zaustavljanje. Kada operacija postavlja nultočku obratka, program se ne zaustavlja radi vrijednosti: parametre pročitajte na stranici varijabli upravljačke jedinice.
- Pogreška promjera samo se prijavljuje. Za nju nema provjere tolerancije i ona ne mijenja ni nultočku obratka ni korekciju alata.
- Utor ili pravokutnik koji se mjeri samo po jednoj osi ima jedno odstupanje i jednu pogrešku promjera: na utoru po osi Y to su `#190` i `#191`.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
