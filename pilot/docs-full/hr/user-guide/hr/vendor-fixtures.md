> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Upotreba STEP modela naprave ili škripca od proizvođača

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Proizvođači steznih ploča s rasterom provrta, osnovnih ploča i modularnih škripaca objavljuju STEP modele svoje opreme. Ova stranica pokazuje kako takav model uvesti u CamCraft kao napravu, okrenuti ga u ispravnu orijentaciju, postaviti ga na stroj i spremiti u biblioteku naprava. Nazivi u nastavku su oni koje prikazuje aplikacija.

## 1. Otvaranje modela: jedinice i mjerilo

1. Odaberite **File > Model** (Ctrl+O) i izaberite datoteku `.step` (ili `.stp`).
2. STEP datoteka u kojoj su deklarirani inči čita se u inčima, a prikazuje u milimetrima. Usporedite jednu poznatu kotu s crtežom proizvođača (na primjer, ukupnu duljinu ploče). Ako odstupa 25.4 puta, jedinica u datoteci nije ona koja je navedena na crtežu; prije nego što nastavite, zatražite od proizvođača metrički ili ispravljen model.
3. Stranica **Post** stezanja ima izbor **Program units**, **Millimeters** ili **Inches**. On mijenja način na koji se brojevi prikazuju i upisuju te jedinicu postprocesiranog NC programa. Sam model uvijek se sprema u milimetrima.
4. STEP sklop koji putem svojih pojavljivanja pomiče, okreće ili ponavlja neki dio odbija se, a u poruci se navodi tijelo. CamCraft još ne primjenjuje smještaje u sklopu (#6707). Prije #6707 takav se dio uvozio na pogrešno mjesto ili samo u jednom primjerku. Zatražite od proizvođača model kao jedan dio ili ga iz CAD programa izvezite kao jedan dio bez strukture sklopa.

## 2. Orijentiranje modela tako da sjedi na radnom stolu

Model mora sjediti na radnom stolu stroja s montažnom plohom prema dolje.

1. Odaberite uvezeni model u stablu preglednika da biste otvorili njegovu stranicu **Model**. Gumbi **Turn X+ / X- / Y+ / Y- / Z+ / Z-** zakreću model za četvrtinu okretaja oko globalnih osi i primjenjuju se odmah.
2. Za bilo koji drugi kut upišite **Tilt about X (roll)**, **Tilt about Y (pitch)** i **Turn about Z (yaw)** u stupnjevima (te **X**, **Y**, **Z** da biste ga pomaknuli), a zatim pritisnite **Apply**. Svaka je promjena jedan korak za poništavanje. (Zakretanje i naredbe **Align WCS (3-2-1)** na **Setup > Origin** pomiču radni koordinatni sustav stezanja, a ne model. Nemojte ih koristiti za uspravljanje naprave.)
3. Prije nego što nastavite, pogledajte model odozgo: dio treba stajati onako kako će sjediti na stroju.

## 3. Označavanje modela kao naprave

1. U stablu preglednika otvorite izbornik modela i odaberite **Use as fixture** (ili **Stop using as fixture** da biste to poništili).
2. Za napravu se provjeravaju kolizije s putanjama alata. Ona se ne obrađuje: CamCraft odbija operaciju čiji je izvor naprava.
3. Da biste napravu dodali izravno iz datoteke, otvorite čvor **Fixtures** u stezanju i odaberite **Import fixture…**.

## 4. Postavljanje naprave na stroj

1. Otvorite **Setup > Setups**, pronađite napravu u odjeljku **Fixtures** i u njezinu retku odaberite **Locate part…**.
2. Odaberite od jednog do tri uvjeta spajanja: plohu ili vrh na dijelu, a zatim plohu ili vrh naprave na koji on naliježe. Tipični uvjeti spajanja su ravno dno, nepomična čeljust i graničnik (tri točke, 3-2-1).
3. Ako je potrebno, zadajte odmak u milimetrima ili zakretanje u stupnjevima, a zatim odaberite **Apply locate**. CamCraft odbija smještaj kojim bi dio završio unutar naprave i navodi razlog.
4. Isto postavljanje može se pokrenuti iz retka **Locate in fixture** za taj dio na stranici modela.

## 5. Spremanje u biblioteku i ponovna upotreba

1. Na čvoru **Fixtures** u stezanju odaberite **Save fixture to library…**. CamCraft pita prije nego što zamijeni unos s istim nazivom.
2. U drugom stezanju ili dokumentu otvorite čvor **Fixtures** i odaberite **Insert from library…**, a zatim izaberite unos.

## 6. Ograničenja koja treba znati

- **Nepromjenjiv otvor čeljusti.** Model škripca od proizvođača ima samo jedan otvor čeljusti. Modelirajte ga s otvorom koji ćete koristiti ili upotrijebite ugrađene parametarske škripce (isporučeno u PR #802, #788).
- **Raster provrta stezne ploče.** Ugrađene stezne ploče s rasterom provrta postavljaju naprave na raster provrta u jednom koraku (isporučeno u PR #823, #819). Upotrijebite **Locate part…** za postavljanje naprave koja nije na rasteru ploče.
- **Provjerite zračnosti.** Model je točan samo onoliko koliko i datoteka proizvođača. Prije prvog reza provjerite zračnost na stvarnoj opremi.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=hr&commit=485ba2026fa8702e87091060be95f53cab10e857).
