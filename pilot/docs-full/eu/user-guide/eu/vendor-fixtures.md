> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Hornitzaile baten pieza-euskarri edo tornuzil baten STEP fitxategia erabiltzea

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Finkapenetarako plaka zulodunen, mahai gaineko oinarri-plaken eta tornuzil modularren hornitzaileek beren hardwarearen STEP ereduak argitaratzen dituzte. Orri honek erakusten du nola ekarri horietako bat CamCraft-era pieza-euskarri gisa, nola biratu orientazio egokira, nola kokatu makinan eta nola gorde pieza-euskarrien liburutegian. Beheko etiketak aplikazioak erakusten dituenak dira.

## 1. Ireki eredua: unitateak eta eskala

1. Aukeratu **File > Model** (Ctrl+O) eta hautatu `.step` (edo `.stp`) fitxategia.
2. Hazbeteak deklaratzen dituen STEP fitxategi bat hazbetetan irakurtzen da eta milimetrotan erakusten da. Egiaztatu kota ezagun bat hornitzailearen planoarekin (adibidez, plaka baten luzera osoa). 25.4 aldiz desbideratuta badago, fitxategiaren unitatea ez da planoak dioena; eskatu hornitzaileari eredu metriko edo zuzendu bat jarraitu aurretik.
3. Loturaren **Post** orrian **Program units** aukera dago: **Millimeters** edo **Inches**. Zenbakiak nola erakusten eta idazten diren aldatzen du, eta postprozesatutako CNC programaren unitatea. Modeloa bera beti milimetrotan gordetzen da.
4. Bere agerraldien bidez pieza bat mugitzen, biratzen edo errepikatzen duen STEP muntaketa bat baztertu egiten da, eta mezuak gorputzaren izena ematen du. CamCraft-ek oraindik ez ditu muntaketako kokapenak aplikatzen (#6707). #6707 baino lehen, halako pieza bat leku okerrean sartzen zen, edo kopia bakarra sartzen zen. Eskatu hornitzaileari eredua pieza bakar gisa, edo esportatu CAD programa batetik pieza bakar gisa, muntaketa-egiturarik gabe.

## 2. Orientatu eredua mahaiaren gainean egon dadin

Ereduak muntatze-aurpegia behera duela egon behar du, makinaren mahaiaren gainean.

1. Hautatu inportatutako eredua arakatzailearen zuhaitzean haren **Model** orria irekitzeko. **Turn X+ / X- / Y+ / Y- / Z+ / Z-** botoiek eredua ardatz globalen inguruan bira-laurden bat biratzen dute, eta berehala aplikatzen dira.
2. Beste edozein angelutarako, idatzi **Tilt about X (roll)**, **Tilt about Y (pitch)** eta **Turn about Z (yaw)** gradutan (eta **X**, **Y**, **Z** eredua mugitzeko), eta sakatu **Apply**. Aldaketa bakoitza desegiteko urrats bat da. (**Setup > Origin** orriko biratzeko kontrolek eta **Align WCS (3-2-1)** kontrolak loturaren laneko koordenatu-sistema mugitzen dute, ez eredua. Ez erabili kontrol horiek pieza-euskarri bat zutik jartzeko.)
3. Begiratu eredua goitik jarraitu aurretik: piezak makinan egongo den moduan egon behar du.

## 3. Markatu eredua pieza-euskarri gisa

1. Arakatzailearen zuhaitzean, ireki ereduaren menua eta aukeratu **Use as fixture** (edo **Stop using as fixture** hori desegiteko).
2. Pieza-euskarri batean erremintaren ibilbideekiko talkak egiaztatzen dira. Ez da mekanizatzen: CamCraft-ek baztertu egiten du iturburua pieza-euskarri bat duen eragiketa.
3. Pieza-euskarri bat fitxategi batetik zuzenean gehitzeko, ireki loturaren **Fixtures** nodoa eta aukeratu **Import fixture…**.

## 4. Kokatu pieza-euskarria makinan

1. Ireki **Setup > Setups**, bilatu pieza-euskarria **Fixtures** atalean eta aukeratu **Locate part…** haren errenkadan.
2. Hautatu muntaketako bat eta hiru arteko erlazio: piezaren aurpegi edo erpin bat, eta gero hura pieza-euskarriaren zein aurpegi edo erpinen gainean bermatzen den. Erlazio ohikoenak hondo bat, baraila finko bat eta tope bat dira (hiru puntu, 3-2-1).
3. Behar izanez gero, ezarri desplazamendu bat milimetrotan edo biraketa bat gradutan, eta aukeratu **Apply locate**. CamCraft-ek baztertu egiten du pieza-euskarriaren barruan pieza jartzen duen kokapena, eta zergatia azaltzen du.
4. Kokapen bera ereduaren orriko piezaren **Locate in fixture** errenkadatik has daiteke.

## 5. Gorde pieza-euskarria liburutegian eta berrerabili

1. Loturaren **Fixtures** nodoan, aukeratu **Save fixture to library…**. CamCraft-ek galdetu egiten du izen bereko sarrera bat ordezkatu aurretik.
2. Beste lotura edo dokumentu batean, ireki **Fixtures** nodoa eta aukeratu **Insert from library…**, eta gero hautatu sarrera.

## 6. Ezagutu beharreko mugak

- **Barailen irekidura finkoa.** Hornitzaile baten tornuzil-eredu batek baraila-irekidura bakarra du. Modelatu erabiliko duzun irekiduran, edo erabili barneko tornuzil parametrikoak (PR #802, #788 bidez entregatuak).
- **Finkapen-plaken zulo-sareta.** Barneko finkapenetarako plaka zulodunek pieza-euskarriak zulo-sareta batean kokatzen dituzte urrats bakarrean (PR #823, #819 bidez entregatua). Erabili **Locate part…** plaka baten saretan ez dagoen pieza-euskarri bat kokatzeko.
- **Egiaztatu lasaierak.** Eredua hornitzailearen fitxategia bezain zehatza baino ez da. Egiaztatu lasaiera benetako hardwarearekin lehen ebaketa baino lehen.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=eu&commit=485ba2026fa8702e87091060be95f53cab10e857) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=eu&commit=485ba2026fa8702e87091060be95f53cab10e857).
