+++
title = "Rješavanje problema u Windowsu"
description = "Isprobajte drugi grafički backend, provjerite računar koji se zamrzava i prikupite koristan izvještaj o problemu."
weight = 6
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Aplikacija se ne pokreće ili se odmah zatvara

Isprobajte drugi grafički backend: način na koji CamCraft iscrtava svoj prozor. Zatvorite CamCraft, desnom tipkom kliknite na njegovu prečicu u Windowsu, odaberite **Properties** i uredite polje **Target**. Ostavite putanju izvršne datoteke pod navodnicima i dodajte opciju iza zatvarajućeg navodnika. Na primjer, uz zamjenu putanje putanjom vaše instalacije:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Kliknite **Apply** i pokrenite tu prečicu. Isprobavajte jedan po jedan backend:

- `--gpu-backend vulkan` koristi Vulkan. Na integrisanom AMD adapteru CamCraft već pokušava Vulkan prije Direct3D 12. Ako ekran postane crn pri automatskom odabiru, počnite s ovom opcijom.
- `--gpu-backend dx12` koristi Direct3D 12, izvorni grafički interfejs Windowsa. Zasebna grafička kartica, kao i hibridni laptop, i dalje prvo pokušavaju ovaj backend.
- `--gpu-backend gl` koristi OpenGL, još jedan grafički interfejs koji može pomoći kada drajver ima problema s ostalim backendima.

Ove opcije ne popravljaju drajver niti garantuju da će neki backend raditi na vašem računaru. Zabilježite koji se uspješno pokreću. Uklonite opciju da biste se vratili na automatski odabir. Za poruku o grešci s određenim nazivom pogledajte [Rješavanje problema](@/guide/reference/troubleshooting.md).

## Cijeli računar se zamrzava ili se na ekranu pojavljuje „snijeg“

Zamrznuta radna površina ili iskrivljena slika mogu ukazivati na zastoj grafičkog drajvera ili hardvera izazvan dok CamCraft iscrtava svoj 3D prikaz. To se razlikuje od slučaja kada se zatvori samo prozor CamCrafta. Po samom simptomu ne može se utvrditi koja je komponenta neispravna. Jedna prijava odnosila se na stoni računar s procesorom Ryzen 5 i integrisanom Radeon grafikom; ona ne dokazuje da svaki sličan računar ima isti problem.

Sačuvajte svoj rad prije testiranja. Isprobajte ove provjere navedenim redoslijedom, mijenjajući jednu po jednu stvar:

1. Instalirajte najnoviji odgovarajući grafički drajver sa stranice [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ili [NVIDIA](https://www.nvidia.com/en-us/drivers/), prema svom grafičkom hardveru i verziji Windowsa. Ponovo pokrenite računar i pokušajte opet.
2. Integrisana grafika dijeli glavni RAM računara. Ako je u BIOS-u uključen memorijski profil **XMP** ili **EXPO**, pokušajte ga isključiti radi testiranja sa standardnim postavkama RAM-a. Zabilježite prvobitnu postavku kako biste je mogli vratiti. Ako matična ploča nudi **UMA Frame Buffer Size**, njena uobičajena postavka **Auto** je polazna tačka. Ručnu dodjelu od 2–4 GB isprobajte samo ako je proizvođač ploče podržava i ako imate dovoljno RAM-a; dostupne opcije i odgovarajuće veličine zavise od ugrađenog RAM-a. Ovo je dijagnostička proba, a ne dokazano rješenje za zamrzavanje. Ona rezerviše RAM za grafiku i ostavlja manje za Windows. Pogledajte [AMD-ove upute za UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Na stranici za podršku proizvođača računara ili matične ploče provjerite postoji li ažuriranje BIOS-a. Slijedite upute tog proizvođača za svoj tačan model i tokom cijelog ažuriranja ne prekidajte napajanje.
4. Provjerite temperature procesora i grafike u odnosu na granične vrijednosti proizvođača hardvera. Prekinite testiranje ako temperature porastu iznad tih granica. Provjerite hlađenje i potražite hardversku podršku ako računar i dalje bude nestabilan.

## Testiranje samog računara

Prvo sačuvajte rad i zatvorite ostale aplikacije. Testovi opterećenja mogu zamrznuti ili ponovo pokrenuti nestabilan računar. Ovi alati imaju besplatna izdanja za ličnu upotrebu; navedeni su kao dijagnostičke mogućnosti, a CamCraft ih ne preporučuje zvanično:

| Alat | Šta provjerava |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testira RAM nakon pokretanja sistema s USB diska. Slijedite njegove upute za pripremu USB-a; zapisivanje testne slike briše odabrani USB disk. |
| [OCCT](https://www.ocbase.com/occt) | Testira stabilnost procesora, RAM-a i grafike, uz nadzor temperature. Pokrećite jedan po jedan test. |
| [HWiNFO64](https://www.hwinfo.com/) | Prikazuje hardverske senzore, uključujući temperature procesora i grafike; sam ih ne podvrgava testu opterećenja. |

Uspješno prođen test ne dokazuje da je svaka komponenta ili upravljački program ispravan. Zabilježite greške i temperature umjesto da računar koji se zamrzava više puta prisiljavate da prolazi isti test.

## Šta nam poslati

Navedite **verziju** programa CamCraft, verziju Windowsa, koji ste grafički backend isprobali i tačan korak u kojem je došlo do greške. Napišite je li se zatvorio samo CamCraft ili je cijeli računar prestao reagovati. Priložite tekst greške i mali projekat koji je reprodukuje, ako ga možete podijeliti.

Pritisnite **Windows+R**, upišite `dxdiag`, pritisnite **Enter**, a zatim odaberite **Save All Information**. Izvještaj opisuje vaš grafički hardver i upravljačke programe. Sadrži i **PC name**. Pročitajte izvještaj prije dijeljenja i uklonite lične podatke koje ne želite objaviti.

CamCraft vodi datoteku dnevnika `%APPDATA%\camcraft\camcraft.log` i iste dijagnostičke podatke ispisuje u terminal iz kojeg je pokrenut. Svako pokretanje dopisuje sadržaj u datoteku. Da biste je pronašli, pritisnite **Windows+R**, upišite `%APPDATA%\camcraft` i pritisnite **Enter**.

Da biste isprobali drugi grafički backend, otvorite **Command Prompt** (`cmd.exe`) i pokrenite sljedeće, koristeći putanju do svoje izvršne datoteke:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reprodukujte problem i zatvorite CamCraft. Prije dijeljenja dnevnika provjerite sadrži li lične podatke. Zamrzavanje cijelog računara može spriječiti zapisivanje posljednjih poruka.

Pošaljite izvještaj i dostupni dnevnik u [GitHub prijavi problema](https://github.com/NeoTech/Camcraft/issues) ili na [CamCraft Discord](https://discord.gg/bBWjkAgX5). Prijave na tim mjestima mogu biti javne.

## Windows na ARM-u i virtuelne mašine

Izdanje za Windows je x64 verzija. Windows 11 na ARM-u pokreće je putem x64 emulacije, što unosi dodatno opterećenje. Virtuelne mašine zavise i od grafičkih adaptera i upravljačkih programa koje izlažu Windowsu.

Na jednoj prijavljenoj Parallels ARM virtuelnoj mašini CamCraft je radio sa softverskim rendererom, koji crta na procesoru i bio je sporiji. Ovo je prijavljeni rezultat s te konfiguracije, a ne garancija kompatibilnosti za druge virtuelne mašine ili ARM računare. U izvještaju navedite proizvod za virtuelne mašine, verziju Windowsa i grafički adapter.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
