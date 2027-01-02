> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Korištenje STEP modela stezne naprave ili škripca od proizvođača

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Proizvođači ploča s mrežom rupa za stezanje, ploča na stolu mašine koje nose stezne naprave i modularnih škripaca objavljuju STEP modele svoje opreme. Ova stranica pokazuje kako takav model uvesti u CamCraft kao steznu napravu, okrenuti ga u ispravnu orijentaciju, postaviti ga na mašinu i spremiti u biblioteku steznih naprava. Oznake u nastavku su one koje prikazuje aplikacija.

## 1. Otvorite model: jedinice i mjerilo

1. Odaberite **File > Model** (Ctrl+O) i izaberite `.step` (ili `.stp`) datoteku.
2. STEP datoteka u kojoj su navedeni inči čita se u inčima i prikazuje u milimetrima. Provjerite jednu poznatu kotu prema crtežu proizvođača (na primjer, ukupnu dužinu ploče). Ako odstupa 25.4 puta, jedinica u datoteci nije ona koju navodi crtež; prije nego što nastavite, zatražite od proizvođača metrički ili ispravljeni model.
3. Stranica **Post** stezanja ima izbor **Program units**: **Millimeters** ili **Inches**. On mijenja način na koji se brojevi prikazuju i unose, kao i jedinicu NC programa dobijenog postprocesorom. Sam model se uvijek sprema u milimetrima.
4. STEP sklop koji pomjera, okreće ili ponavlja neki dio putem njegovih pojavljivanja u sklopu odbija se, a poruka navodi naziv tijela. CamCraft još ne primjenjuje položaje komponenti u sklopu (#6707). Prije #6707 takav se dio uvozio na pogrešno mjesto ili samo kao jedna kopija. Zatražite od proizvođača model kao jedan dio ili ga izvezite iz CAD programa kao jedan dio bez strukture sklopa.

## 2. Orijentišite ga tako da stoji na stolu

Model mora stajati montažnom površinom prema dolje, na stolu mašine.

1. Odaberite uvezeni model u stablu preglednika da otvorite njegovu stranicu **Model**. Dugmad **Turn X+ / X- / Y+ / Y- / Z+ / Z-** zakreću model za četvrtinu okreta oko globalnih osa i promjena se primjenjuje odmah.
2. Za bilo koji drugi ugao unesite **Tilt about X (roll)**, **Tilt about Y (pitch)** i **Turn about Z (yaw)** u stepenima (te **X**, **Y**, **Z** da ga pomjerite), a zatim pritisnite **Apply**. Svaka promjena je jedan korak poništavanja. (Kontrole za okretanje i **Align WCS (3-2-1)** na **Setup > Origin** pomjeraju koordinatni sistem obratka te postavke, a ne model. Nemojte ih koristiti za uspravljanje stezne naprave.)
3. Prije nego što nastavite, pogledajte model odozgo: dio treba stajati onako kako će stajati na mašini.

## 3. Označite ga kao steznu napravu

1. U stablu preglednika otvorite meni modela i odaberite **Use as fixture** (ili **Stop using as fixture** da to poništite).
2. Za steznu napravu provjeravaju se sudari s putanjama alata. Ona se ne obrađuje: CamCraft odbija operaciju čiji je izvor stezna naprava.
3. Da dodate steznu napravu direktno iz datoteke, otvorite čvor **Fixtures** u postavci i odaberite **Import fixture…**.

## 4. Postavite ga na mašinu

1. Otvorite **Setup > Setups**, pronađite steznu napravu u odjeljku **Fixtures** i u njenom redu odaberite **Locate part…** za pozicioniranje dijela.
2. Izaberite jednu do tri veze: lice ili tjeme dijela, a zatim lice ili tjeme stezne naprave na koje ono naliježe. Tipične veze su dno, nepomična čeljust i graničnik (tri tačke, 3-2-1).
3. Po potrebi zadajte odmak u milimetrima ili zakret u stepenima, a zatim odaberite **Apply locate**. CamCraft odbija položaj koji bi dio smjestio unutar stezne naprave i navodi razlog.
4. Isto postavljanje može se pokrenuti i iz reda **Locate in fixture** tog dijela na stranici modela.

## 5. Spremite ga u biblioteku i ponovo ga koristite

1. Na čvoru **Fixtures** u postavci odaberite **Save fixture to library…** da spremite steznu napravu. CamCraft pita prije nego što zamijeni unos s istim nazivom.
2. U drugoj postavci ili dokumentu otvorite čvor **Fixtures** i odaberite **Insert from library…**, a zatim izaberite unos.

## 6. Ograničenja koja treba znati

- **Nepromjenjiv otvor čeljusti.** Model škripca od proizvođača ima samo jedan otvor čeljusti. Modelirajte ga s otvorom koji ćete koristiti ili koristite ugrađene parametarske škripce (isporučeno u PR #802, #788).
- **Mreža rupa na ploči za stezanje.** Ugrađene ploče s mrežom rupa za stezanje postavljaju stezne naprave na mrežu rupa u jednom koraku (isporučeno u PR #823, #819). Koristite **Locate part…** da postavite steznu napravu koja nije na mreži rupa ploče.
- **Provjerite sigurne razmake.** Model je tačan samo onoliko koliko i datoteka proizvođača. Prije prvog reza provjerite siguran razmak na stvarnoj opremi.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=bs&commit=485ba2026fa8702e87091060be95f53cab10e857).
