+++
title = "Aitzinapenak eta abiadurak"
description = "Ebaketa-abiadura, hortzeko aitzinapena, kontaktua eta txirbil-mehetzea, eta CamCraft-ek non gordetzen eta mugatzen dituen."
weight = 1
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Aitzinapenak eta abiadurak dira ebaketa bat azkarra, garbia eta jasangarria den erabakitzen duten bi zenbakiak: erreminta zein azkar biratzen den eta zein azkar mugitzen den.

## Printzipioak

**Surface speed** da ebaketa-ertza materialean zehar erremintaren kanpo-diametroan zein azkar mugitzen den. Landutako materialaren eta erremintaren materialaren araberakoa da, ez erremintaren tamainaren araberakoa. **Txirbil-karga** (hortzeko aitzinapena, `fz`) da ildaska bakoitzak bira bakoitzean zenbat material hartzen duen. Gutxiegi bada, ertzak igurtzi egiten du ebaki beharrean, eta higatu egiten da; gehiegi bada, gainkargatu egiten da.

Horiek makinaren ezarpen bihurtzen dituzten bi formulak:

- biraketa-abiadura: `n = Vc x 1000 / (pi x D)`, non `Vc` m/min-tan, `D` mm-tan eta `n` rpm-tan dauden (hazbete-unitateetan, `n = Vc x 12 / (pi x D)`, non `Vc` oin minutuko unitatean eta `D` hazbetetan dauden);
- aitzinapen-abiadura: `vf = fz x z x n`, non `z` ildaska kopurua den.

**Kontaktua.** Kontaktu erradiala (`ae`, iraganaldi-zabalera) da diametroaren zenbatekoa dagoen alboz ebaketan; kontaktu axiala (`ap`, iraganaldi-sakonera) da zein sakon dagoen. Ildasken luzera osoa erabiltzeko ohiko modua sakonera axial handia kontaktu erradial txikiarekin konbinatzea da.

**Txirbil-mehetzea.** Kontaktu erradiala diametroaren erdia baino txikiagoa denean, ildaska bakoitza ebaketatik ateratzen da lodiera osoko txirbil bat hartu aurretik. Benetako txirbila `fz` baino meheagoa da. Sorbalda elkarzuteko ebaketa batean erlazioa `2 x sqrt(r - r^2)` da, non `r = ae / D` den. Iraganaldi-zabalera txikietan nahi den txirbil-lodiera mantentzeko, igo programatutako aitzinapena erlazio horren alderantzizkoaz biderkatuta. Konpentsazioak muga bat du: iraganaldi-zabalera oso txikietan faktorea neurrigabe hazten da, eta horregatik mugatu egiten da.

**Murgiltze- eta arrapala-aitzinapenak.** Murgiltzeak erreminta axialki kargatzen du, hor fresa dantzaria ahulena da eta txirbilak ezin dira atera; beraz, murgiltze-aitzinapena ebaketa-aitzinapena baino askoz txikiagoa da. Arrapala- edo helize-sarrera batek jaitsiera ibilbide luzeago batean banatzen du.

**Ebaketa irakurtzea.** Soinu egonkor eta uniformea da egokia. Txilio batek edo bibrazio-hotsak esan nahi du abiadura edo kontaktua oker dagoela. Txirbilek kizkur garbi eta kolore uniformekoak izan behar dute atera ahala. Altzairuan txirbil urdinek edo ilunek, edo aluminioan txirbil urtuek edo soldatuek, esan nahi dute bero gehiegi dagoela aitzinapen horretarako. Lehen ebaketetarako zantzuak dira, ez zenbakiak.

**Zurruntasun txikiagoko makina batek** kontaktu txikiagoa eta aitzinapen txikiagoa behar ditu abiadura txikiagoa behar izan baino lehen. Kontaktu erradiala arintzea izan ohi da lehen aldaketa.

## CamCraft-ek egiten duena

Eragiketa baten **Feeds** fitxan:

- **Spindle speed** rpm gisa erakusten da eta editatu daiteke, edo erremintaren diametroaren bidezko ebaketa-abiadura gisa: m/min milimetrotako dokumentu batean, eta gainazaleko oinak minutuko (SFM) hazbetetako batean. Abiadura erremintan gordetzen da.
- **Feed** eta **Plunge feed** zenbaki bereiziak dira eragiketan.
- **Climb milling** kontrol-lauki bat da (ikusi [Erremintaren ibilbidearen estrategia](@/guide/fundamentals/toolpath-strategy.md)).
- **Cutting data** taldeak dokumentuaren piezaren materiala, erremintaren ertzaren materiala (HSS edo karburoa) eta ildaska kopurua gordetzen ditu. Hirurak adierazita daudenean, **Suggested** aukerak hasierako rpm eta aitzinapen bat erakusten ditu goiko formulen arabera. Ez da ezer aldatzen **Apply suggestion** sakatu arte, eta aplikazio osoa urrats bakar batean desegin daiteke.
- `camcraft-tools speeds` komandoak ukatu egiten du erremintaren diametroa zero, negatiboa, infinitua edo 1000 mm-tik gorakoa bada, eta baita hain txikia bada ere, non biraketa-abiadurak edo aitzinapenak gainezka egiten baitu. Orduan ez du zifrarik inprimatzen. Ukatze-mezuak erremintaren materiala eta diametroa aipatzen ditu. Komandoak 0tik gorako eta gehienez 1000 mm-ko diametroa onartzen du. Erreminta-liburutegiko **Suggest feeds and speeds** aukerak ere ukatu egiten du zerotik gorakoa ez den diametroa.
- Proposamenaren zenbakiak pieza-taldeen barneko taula txiki batetik datoz, metalak, plastikoak eta egurrean oinarritutako router-materialak barne, eta hasierako balio kontserbadoreak dituzte. Abiapuntu bat dira, ez muga bat. Proposamenak loturako makinaren ardatz nagusiaren muga errespetatzen du. Makinarik muntatuta ez badago, lehenetsitako makina-fitxategiaren muga errespetatzen du; postprozesatzaileak fitxategi horren arabera egiaztatzen du lotura, eta, beraz, proposatutako rpm balioa postprozesatu egiten da. Orduan oharrek hala adierazten dute ("no machine is mounted on this setup: the post checks it against the default machine file", hau da, lotura honetan ez dago makinarik muntatuta eta postprozesatzaileak lehenetsitako makina-fitxategiaren arabera egiaztatzen du). Taulak ez ditu erreminta mota guztiak hartzen: proposatu ezin duenean, erreminta mota izenez aipatuta adierazten du.
- Txirbil-mehetzearen konpentsazioa eragiketak kontaktu-karga optimo bat adierazten duenean bakarrik aplikatzen da. Husteketa moldakorrak adierazten du.
- Tornuko erremintek ebaketa-abiadura konstante bat eta bira bakoitzeko aitzinapen bat adieraz ditzakete; orduan postprozesatzaileak ebaketa-abiadura konstantea idazten du, gehieneko rpm-muga batekin.

**CamCraft-ek betearazten dituen mugak.** Proposamena muntatutako makinak adierazitako ardatz nagusiaren tartera eta gehieneko aitzinapenera mugatzen da, eta muga bakoitza proposamenean aipatzen da. Horrez gain, programaren iragazkiak uko egiten dio postprozesatzeari erreminta makinak adierazitako rpm baino gorago edo beherago dabilen eragiketa bat, eta ardatz nagusiaren zenbatetsitako potentziak makinak adierazitako potentzia gainditzen duen eragiketa bat (makina, materiala, ildaskak eta kontaktua guztiak adierazita daudenean bakarrik; CamCraft-ek ez du ezer baieztatzen adierazi gabeko zenbaki batetik abiatuta).

Pieza biratzen duen lotura batek **piezaren lotura-sistemaren rpm-muga** bat ere adieraz dezake (platerraren edo matxardaren onartutako gehienekoa). Ebaketa-abiadura konstantean, rpm-en goiko muga makinaren, erremintaren eta piezaren lotura-sistemaren mugetatik txikiena da. Rpm konstantean, muga hori gainditzen duen eragiketa ukatu egiten da, eta mezuak eragiketaren izena ematen du; ez da balioa mugatzen, ebaketa abiadura horretarako planifikatu baitzen. Horren barruan dago fresatzeko makina batean pieza ardatz nagusian jarrita egiten den torneaketa, zeinak matxardaren onartutako gehienekoa eskatzen baitu. Fresaketa arruntak ez du pieza biratzen. Ikusi [Loturak](@/guide/set-up/setups.md) eta [Piezaren lotura](@/guide/set-up/workholding.md).

CamCraft-ek ez du soinurik ez txirbilaren kolorerik neurtzen, eta ez du makinaren zurruntasuna modelatzen. Lehen ebaketan jakingo duzu zenbakiak egokiak diren.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
