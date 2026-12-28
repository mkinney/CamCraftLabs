+++
title = "Rješavanje problema u sustavu Windows"
description = "Isprobajte drugi grafički backend, provjerite računalo koje se smrzava i prikupite koristan izvještaj o problemu."
weight = 6
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Aplikacija se ne pokreće ili se odmah zatvara

Isprobajte drugi grafički backend: način na koji CamCraft iscrtava svoj prozor. Zatvorite CamCraft, desnom tipkom miša kliknite njegov prečac u sustavu Windows, odaberite **Properties** i uredite **Target**. Putanju do izvršne datoteke ostavite u navodnicima i dodajte opciju iza završnog navodnika. Na primjer, uz zamjenu putanje putanjom vaše instalacije:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Kliknite **Apply** i pokrenite taj prečac. Isprobavajte jedan po jedan backend:

- `--gpu-backend vulkan` koristi Vulkan. Na integriranom AMD grafičkom adapteru CamCraft već pokušava Vulkan prije Direct3D 12. Ako se pri automatskom odabiru zaslon zacrni, počnite s ovom opcijom.
- `--gpu-backend dx12` koristi Direct3D 12, izvorno grafičko sučelje sustava Windows. Zasebna grafička kartica i hibridno prijenosno računalo i dalje najprije pokušavaju s ovim pozadinskim sustavom (backend).
- `--gpu-backend gl` koristi OpenGL, još jedno grafičko sučelje koje može pomoći kad upravljački program ima poteškoća s ostalim backendima.

Ove opcije ne popravljaju upravljački program niti jamče da će neki backend raditi na vašem računalu. Zabilježite koji se uspješno pokreću. Uklonite opciju za povratak na automatski odabir. Za određenu poruku o pogrešci pogledajte [Rješavanje problema](@/guide/reference/troubleshooting.md).

## Cijelo se računalo smrzava ili se na zaslonu pojavljuje „snijeg”

Smrznuta radna površina ili iskrivljena slika na zaslonu mogu upućivati na zastoj grafičkog upravljačkog programa ili hardvera izazvan dok CamCraft iscrtava svoj 3D prikaz. To se razlikuje od slučaja kad se zatvori samo prozor programa CamCraft. Na temelju samog simptoma ne može se utvrditi koja je komponenta neispravna. Jedna se prijava odnosila na stolno računalo s procesorom Ryzen 5 i integriranom Radeon grafikom; ona ne dokazuje da svako slično računalo ima isti problem.

Spremite svoj rad prije testiranja. Isprobajte ove provjere navedenim redoslijedom i mijenjajte samo jednu po jednu stvar:

1. Instalirajte najnoviji odgovarajući grafički upravljački program s web-mjesta [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ili [NVIDIA](https://www.nvidia.com/en-us/drivers/), koji odgovara vašem grafičkom hardveru i verziji sustava Windows. Ponovno pokrenite računalo i pokušajte opet.
2. Integrirana grafika dijeli glavni RAM računala. Ako je u BIOS-u uključen memorijski profil **XMP** ili **EXPO**, pokušajte ga isključiti kako biste ispitali rad sa standardnim postavkama RAM-a. Zabilježite izvornu postavku da je možete vratiti. Ako matična ploča nudi **UMA Frame Buffer Size**, počnite od uobičajene postavke **Auto**. Ručnu dodjelu od 2–4 GB isprobajte samo ako je proizvođač ploče podržava i imate dovoljno RAM-a; dostupne mogućnosti i prikladne veličine ovise o ugrađenom RAM-u. Ovo je dijagnostički pokus, a ne dokazano rješenje za zamrzavanje. Time se RAM rezervira za grafiku i manje ga ostaje za Windows. Pogledajte [AMD-ove upute za UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Na stranici podrške proizvođača računala ili matične ploče provjerite postoji li ažuriranje BIOS-a. Slijedite upute tog proizvođača za svoj točan model i ne prekidajte napajanje tijekom cijelog ažuriranja.
4. Usporedite temperature procesora i grafike s granicama koje navodi proizvođač hardvera. Prekinite ispitivanje ako temperature porastu iznad tih granica. Provjerite hlađenje i potražite hardversku podršku ako računalo i dalje radi nestabilno.

## Ispitivanje samog računala

Najprije spremite rad i zatvorite ostale aplikacije. Testovi opterećenja mogu zamrznuti ili ponovno pokrenuti nestabilno računalo. Ovi alati imaju besplatna izdanja za osobnu upotrebu; navedeni su kao mogućnosti za dijagnostiku, a CamCraft ih ne preporučuje niti jamči za njih:

| Alat | Što provjerava |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Ispituje RAM nakon pokretanja računala s USB pogona. Slijedite upute za pripremu USB pogona; zapisivanje testne slike briše odabrani USB pogon. |
| [OCCT](https://www.ocbase.com/occt) | Ispituje stabilnost procesora, RAM-a i grafike uz nadzor temperature. Pokrećite jedan po jedan test. |
| [HWiNFO64](https://www.hwinfo.com/) | Prikazuje hardverske senzore, uključujući temperature procesora i grafike; sam ih ne podvrgava testu opterećenja. |

Uspješno prođen test ne dokazuje da je svaka komponenta ili upravljački program ispravan. Zabilježite pogreške i temperature umjesto da računalo koje se zamrzava uvijek iznova prisiljavate na isti test.

## Što nam poslati

Navedite **verziju** CamCrafta, svoju verziju sustava Windows, koji ste grafički pozadinski sustav isprobali i točan korak u kojem je došlo do kvara. Napišite je li se zatvorio samo CamCraft ili je cijelo računalo prestalo reagirati. Priložite tekst pogreške i mali projekt kojim se ona može reproducirati, ako ga možete podijeliti.

Pritisnite **Windows+R**, upišite `dxdiag`, pritisnite **Enter**, a zatim odaberite **Save All Information**. Izvješće opisuje vaš grafički hardver i upravljačke programe. Sadrži i **naziv računala**. Prije dijeljenja pročitajte izvješće i uklonite osobne podatke koje ne želite objaviti.

CamCraft vodi datoteku dnevnika `%APPDATA%\camcraft\camcraft.log` i iste dijagnostičke podatke ispisuje u terminal iz kojeg je pokrenut. Svako pokretanje dodaje zapise u datoteku. Da biste je pronašli, pritisnite **Windows+R**, upišite `%APPDATA%\camcraft` i pritisnite **Enter**.

Da biste isprobali drugi grafički pozadinski sustav, otvorite **Command Prompt** (`cmd.exe`) i pokrenite sljedeće, koristeći putanju do svoje izvršne datoteke:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproducirajte problem i zatvorite CamCraft. Prije dijeljenja dnevnika provjerite sadrži li osobne podatke. Zamrzavanje cijelog računala može spriječiti zapisivanje posljednjih poruka.

Pošaljite izvješće i dostupni dnevnik u [GitHub prijavi problema](https://github.com/NeoTech/Camcraft/issues) ili na [CamCraft Discordu](https://discord.gg/bBWjkAgX5). Prijave ondje mogu biti javne.

## Windows na ARM-u i virtualni strojevi

Izdanje za Windows je x64 verzija. Windows 11 na ARM-u pokreće je putem x64 emulacije, što dodatno opterećuje sustav. Virtualni strojevi ovise i o grafičkim adapterima i upravljačkim programima koje izlažu sustavu Windows.

Prema jednoj prijavi, Parallels ARM virtualni stroj pokretao je CamCraft pomoću softverskog renderera, koji crta na procesoru i bio je sporiji. To je prijavljeni rezultat s te konfiguracije, a ne jamstvo kompatibilnosti za druge virtualne strojeve ili ARM računala. U svojem izvješću navedite proizvod za virtualizaciju, verziju sustava Windows i grafički adapter.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
