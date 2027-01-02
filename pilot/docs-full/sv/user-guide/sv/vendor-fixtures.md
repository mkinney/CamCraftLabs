> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Använda STEP för en fixtur eller ett skruvstycke från en leverantör

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Leverantörer av fixturplattor, grundplattor och modulära skruvstycken publicerar STEP-modeller av sin utrustning. Den här sidan visar hur du tar in en i CamCraft som fixtur, vrider den till rätt orientering, placerar den på maskinen och sparar den i fixturbiblioteket. Etiketterna nedan är de som appen visar.

## 1. Öppna modellen: enheter och skala

1. Välj **File > Model** (Ctrl+O) och välj filen `.step` (eller `.stp`).
2. En STEP-fil som deklarerar tum läses i tum och visas i millimeter. Kontrollera ett känt mått mot leverantörens ritning (till exempel den totala längden på en platta). Om det är fel med 25.4 gånger är filens enhet inte det som ritningen säger; be leverantören om en metrisk eller rättad modell innan du går vidare.
3. Uppställningens sida **Post** har valet **Program units**, **Millimeters** eller **Inches**. Det ändrar hur tal visas och skrivs, och enheten för det postade programmet. Själva modellen lagras alltid i millimeter.
4. En STEP-sammanställning som flyttar, vrider eller upprepar en detalj via sina förekomster avvisas, och meddelandet namnger kroppen. CamCraft tillämpar ännu inte sammanställningsplaceringar (#6707). Före #6707 kom en sådan detalj in på fel plats, eller bara en kopia. Be leverantören om modellen som en detalj, eller exportera den från ett CAD-program som en detalj utan sammanställningsstrukturen.

## 2. Orientera den så att den sitter på bordet

Modellen måste sitta med monteringsytan nedåt, på maskinbordet.

1. Markera den importerade modellen i bläddrarträdet för att öppna dess **Model**-sida. Knapparna **Turn X+ / X- / Y+ / Y- / Z+ / Z-** vrider modellen ett kvarts varv kring världsaxlarna och tillämpas genast.
2. För vilken annan vinkel som helst, skriv **Tilt about X (roll)**, **Tilt about Y (pitch)** och **Turn about Z (yaw)** i grader (och **X**, **Y**, **Z** för att flytta den), och tryck sedan på **Apply**. Varje ändring är ett ångrasteg. (Reglagen för vridning och **Align WCS (3-2-1)** på **Setup > Origin** flyttar uppställningens arbetsstyckskoordinatsystem, inte modellen. Använd dem inte för att ställa en fixtur upprätt.)
3. Titta på modellen uppifrån innan du går vidare: detaljen ska stå så som den kommer att sitta på maskinen.

## 3. Markera den som en fixtur

1. I bläddrarträdet, öppna modellens meny och välj **Use as fixture** (eller **Stop using as fixture** för att ångra att den är en fixtur).
2. En fixtur kontrolleras för kollisioner med verktygsbanorna. Den bearbetas inte: CamCraft avvisar en operation vars källa är en fixtur.
3. För att lägga till en fixtur direkt från en fil, öppna uppställningens nod **Fixtures** och välj **Import fixture…**.

## 4. Placera den på maskinen

1. Öppna **Setup > Setups**, hitta fixturen i avsnittet **Fixtures** och välj **Locate part…** på fixturens rad.
2. Välj en till tre parningar: en yta eller ett vertex på detaljen, sedan den yta eller det vertex på fixturen som den sitter på. Typiska parningar är en botten, en fast spännback och ett anslag (tre punkter, 3-2-1).
3. Ange en offset i millimeter eller en vridning i grader om det behövs, och välj sedan **Apply locate**. CamCraft avvisar en placering som lägger detaljen inuti fixturen och säger varför.
4. Samma placering i fixturen kan startas från detaljens rad **Locate in fixture** på modelsidan.

## 5. Spara den i biblioteket och återanvänd den

1. På uppställningens nod **Fixtures**, välj **Save fixture to library…** för fixturen. CamCraft frågar innan den ersätter en post med samma namn.
2. I en annan uppställning eller ett annat dokument, öppna noden **Fixtures** och välj **Insert from library…**, och välj sedan posten.

## 6. Begränsningar att känna till

- **Fast spännbacksöppning.** En skruvstyckesmodell från en leverantör har en spännbacksöppning. Modellera den vid den öppning du kommer att använda, eller använd de inbyggda parametriska skruvstyckena (som levererades i PR #802, #788).
- **Hålrutnät för fixturplatta.** Inbyggda fixturplattor placerar fixturer på ett rutnät av hål i ett steg (som levererades i PR #823, #819). Använd **Locate part…** för att placera en fixtur som inte ligger på en plattas rutnät.
- **Kontrollera säkerhetsavstånd.** Modellen är bara så noggrann som leverantörens fil. Kontrollera säkerhetsavståndet mot den verkliga utrustningen före en första skärning.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=sv&commit=485ba2026fa8702e87091060be95f53cab10e857) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=sv&commit=485ba2026fa8702e87091060be95f53cab10e857).
