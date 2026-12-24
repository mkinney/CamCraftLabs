+++
title = "Biežākās darba plūsmas"
description = "Uzdevumu apraksti: no bloka plakanfrēzēšanas līdz atkārtotai postprocesēšanai citai darbmašīnai."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Īsi pamācību apraksti, pa vienam katram uzdevumam. Tie nav uzziņu materiāls: katrā ir saite uz lapu, kas ekrānu izskaidro sīkāk. Visi apraksti beidzas vienādi: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, pēc tam {{ <icon name="act-post" /> }} **Post**, kas atsakās izpildīt un nosauc iemeslu vārdā, ja kaut kas nav drošs (skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md)). Sekmīga postprocesora izpilde nav garantija; izlasiet programmu un izmēģiniet to tukšgaitā ([Postprocesēšana](@/guide/check-and-post/posting.md)).

Receptēs tiek izmantota viena parauga detaļa: repozitorijā esošais `testdata/models/Milling-test.step`, neliels STEP modelis. Tikpat labi der jebkura jūsu pašu STEP detaļa.

Visas receptes sākas vienādi: {{ <icon name="folder-open" /> }} **Model**, lai importētu detaļu, {{ <icon name="tree-stock" /> }} **Stock**, lai aprakstītu bloku, {{ <icon name="tree-wcs" /> }} **Origin**, lai novietotu darba koordinātu sistēmas nulles punktu, {{ <icon name="tools" /> }} **Tools** > **New tool…**, lai izveidotu griezējinstrumentus ([Pirmā palaišana](@/guide/getting-started/first-run.md)).

## Sagataves augšējās skaldnes apstrāde

1. Lapā **Stock** izvēlieties Box un izmantojiet **Fit to Models**, lai bloks nosegtu detaļu. Fit to Models vispirms piemēro sagataves asi, formu, novietojumu un pagriezienu, ko esat ievadījis lapā, tāpēc pirms tam nav jānospiež Apply. Katrai kastes skaldnei ir sava uzlaide: augšpusei norādiet papildu materiālu, ko vēlaties nofrēzēt.
2. Sadaļā **Tools** > **New tool…** izveidojiet plakano frēzi vai plakanvirsmu frēzi, kas ir lielāka par vēlamo gājiena platumu.
3. Pievienojiet **Face** cilnē **2D**. Tā griež no sagataves augšpuses lejup līdz detaļas augšpusei ar soļiem 0.5 mm. Lai to mainītu, izmantojiet **Cut Z** un sadaļā **Levels** iestatījumu **Stepdown** lapā **Heights**. Lapā **Passes** iestatiet **Stepover (Y spacing)**.
4. Noklikšķiniet uz **Generate** un pēc tam uz **Simulate**: instrumentam jānofrēzē visa sagataves augšpuse. **Deviate** parāda atlikušo materiālu.

Vairāk: [Operācijas](@/guide/operations/_index.md).

## Bloka apstrāde līdz perpendikulārām malām divos uzstādījumos

1. Iestatiet pirmo pusi, kā aprakstīts iepriekš: **Face**, pēc tam **Contour** pa ārpusi, atstājot sagataves materiālu, ko vēlaties saglabāt pēdējam gājienam.
2. Setup > **Setups** > **New setup** ar atzīmētu **Carry stock and WCS over**. Jaunais uzstādījums sākas ar pirmā uzstādījuma sagataves un darba koordinātu sistēmas nulles punkta kopiju.
3. Novietojiet sagatavi un darba koordinātu sistēmas nulles punktu no jauna, lai aprakstītu apgriezto bloku (uzstādījuma Settings lapā ir izlīdzināšana, tostarp apgriešana, piemēram, **Flip over X**).
4. Jaunā uzstādījuma Settings lapā kā sagataves avotu iestatiet to, kas paliek pēc pirmā uzstādījuma, lai pārbaudē būtu redzams bloks ar apstrādāto augšpusi un profilu.
5. Pievienojiet **Face** līdz galīgajam biezumam. **Generate**, **Simulate**.
6. **Post** ieraksta programmu katram uzstādījumam. CamCraft atsaka pārnestu sagatavi, ko nevar pārbaudīt, piemēram, starp uzstādījumiem uz dažādiem darbgaldiem.

Vairāk: [Uzstādījumi](@/guide/set-up/setups.md).

## 2D detaļas kabatas un kontūru frēzēšana

1. Importējiet STEP modeli un iestatiet sagatavi, kā aprakstīts iepriekš.
2. Pievienojiet **Pocket** cilnē **2D**. Lapā **Geometry** skata logā izvēlieties kabatas apakšas skaldni vai tās cilpu (klikšķis izvēlas visu skaldni).
3. Lapā **Heights** iestatiet **Bottom Z** kabatas apakšas līmenī un iestatiet **Stepdown** sadaļā **Levels**. Lapā **Passes** iestatiet **Stepover** un **Stock to leave** tā, lai rupjapstrāde atstātu materiālu galapstrādes gājienam.
4. Noklikšķiniet uz **Generate**. Galapstrādes gājienam pievienojiet otru **Pocket** vai **Contour** tai pašai ģeometrijai ar **Stock to leave**, kas vienāds ar nulli, un tāpat **Contour** pa ārpusi. Sienas galapstrādei ar vienu instrumentu varat arī ieslēgt **Finish in this operation** operācijā **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** un **Spring passes**), nevis pievienot otru operāciju; saglabājiet atsevišķu rupjapstrādes un galapstrādes operāciju vienmēr, kad nepieciešams cits instruments, cita ieiešanas stratēģija vai atsevišķs **Pocket** galapstrādes gājiens.
5. **Simulate** un **Deviate**; pogas **Frame gouge** un **Frame rest** pārvieto skatu uz sliktākajām vietām.

## Urbumu masīva urbšana un vītņošana ar vītņurbi

1. Pievienojiet **Drill** cilnē **Drill**. Noklikšķiniet uz **Detect holes**, lai atrastu modeļa urbumus, vai izvēlieties urbumus pats: Geometry cilnē noklikšķiniet uz **Pick holes**, pēc tam skatā noklikšķiniet uz urbuma sienas vai apaļās šķautnes, lai to pievienotu, un noklikšķiniet uz sarakstā esoša urbuma, lai to izņemtu. Katra izvēle ir viens atsaukšanas solis. Klikšķi darbojas noklusējuma Models atlases režīmā, un dubultklikšķa otrais klikšķis neizņem urbumu atpakaļ. Kad esat pabeidzis, noklikšķiniet uz **Stop picking holes**. Izvirpošanas (Bore) un vītnes (Thread) operācijām ir tāda pati poga; caur MCP to pašu dara `add_picked_hole` un `remove_picked_hole`.
2. Izvēlieties ciklu (**Cycle**): spot (centrēšana), drill (urbšana), peck (pakāpeniskā urbšana), deep (dziļurbšana) vai tap (vītņošana ar vītņurbi). Ciklam peck iestatiet **Peck depth**.
3. Katram instrumentam pievienojiet vienu operāciju: vispirms centrēšanas urbi (spot drill), tad urbi, tad vītņurbi (vai **Thread** operāciju cilnē **2D**, lai vītni frēzētu).
4. **Generate** katrai, **Simulate** un **Post**. Stingrajai vītņošanai (rigid tapping) nepieciešams darbgalds, kas norāda, ka to atbalsta; darbgalds bez šāda atbalsta tiek noraidīts, nosaucot to vārdā.

## Fāžu frēzēšana un atskarpju noņemšana no šķautnēm

1. Pievienojiet **Chamfer** cilnē **2D** izvēlētajām šķautnēm vai **Deburr** cilnē **3D**, lai noņemtu asumu visām šķautnēm.
2. Izmantojiet fāžu instrumentu vai nelielu lodveida frēzi; tā izmēru iestatiet sadaļā **Tools**.
3. **Generate**, pēc tam **Deviate**, lai salīdzinātu šķautnes noņēmumu ar modeli.

## Virsmas 3D rupjapstrāde un galapstrāde

1. Pievienojiet **Adaptive** cilnē **2D** vai 3D rupjapstrādes stratēģiju sadaļā **3D Pocket** ar **Stock to leave** lapā **Passes** galapstrādei.
2. Pievienojiet **3D Finish** un izvēlieties stratēģiju (paralēlie gājieni (parallel), grēdiņu augstuma stratēģija (scallop), nemainīga Z kontūras (waterline), iekšējo stūru gājiens (pencil) un citas). Izmantojiet lodveida frēzi.
3. Atlikušā materiāla apstrādei rupjapstrādes operācijā izmantojiet iestatījumu **Rest roughing**, lai tā apstrādātu to, ko atstāja iepriekšējā operācija.
4. **Generate** katrai, **Simulate**, **Deviate**: vispirms meklējiet nevēlamus instrumenta iegriezumus detaļā, pēc tam atlikušo materiālu.

## Vienkāršas detaļas virpošana uz virpas

1. Noklikšķiniet uz darbgalda režīma pogas blakus lentes cilnēm un izvēlieties **Turning**. Lentē tagad ir cilne **Turn**.
2. Iestatiet sagatavi kā cilindru un darba koordinātu sistēmas nulles punktu pie patronas vai gala virsmas.
3. Pievienojiet **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** un **Part** šādā secībā, katru ar savu instrumentu.
4. **Generate** katrai pēc kārtas, **Simulate**, pēc tam **Post** ar Fanuc Lathe postprocesoru.

## Detaļas izgriešana no loksnes

Uz frēzēšanas rūtera: izpildiet pilnu soli pa solim aprakstu lapā [Jūsu pirmā rūtera detaļa](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, stūris `G54`, `Drill`, `2D Pocket` un `2D Contour` ar noturēšanas tiltiņiem — **Tab count**, **Tab width** un **Tab height** sadaļā **Passes** — kā arī piezīmes par darbnīcas rūteri ar RichAuto DSP A11).

Uz plazmas griešanas galda: noklikšķiniet uz darbgalda režīma pogas un izvēlieties **Plasma cutting**, pievienojiet **Plasma Profile** un tās lapā iestatiet **Compensation** un **Direction**. Izveidojiet degļa instrumentu ar **Kerf width**; **Pierce height** ir operācijas lapā.

**Simulate** un **Post** kā parasti.

## Uzdevuma atkārtota postprocesēšana citam darbgaldam

1. Atveriet uzstādījuma lapu **Machine** un noklikšķiniet uz **Load machine (.mch)** vai izvēlieties citu darbgaldu, pēc tam lapā **Post** izvēlieties tā postprocesoru.
2. Ģenerējiet novecojušās operācijas no jauna (**Regenerate all stale** vai **Generate** katrai).
3. **Post**. Izlasiet, kas tiek atteikts: atteikumā darbgalda robežas dēļ ir nosaukta ass vai iestatījums un robeža. Labojiet uzstādījumu, nevis robežu.

## Instrumentu bibliotēkas izmantošana

**Tools** var eksportēt bibliotēku (**Export library…**), un **Import library…** to nolasa atpakaļ, tāpēc instrumentus var izmantot atkārtoti dažādos uzdevumos.

## Paneļu izkārtojuma saglabāšana

Pēc paneļu sakārtošanas atveriet **View > Panels > Panel setups...**. Ievadiet nosaukumu un izvēlieties **Save current setup**. Izvēlieties **Load** blakus saglabātam izkārtojumam, lai to atjaunotu, vai **Delete**, lai to noņemtu. **Reset layout** atgriež noklusējuma izkārtojumu.

Saglabātajā izkārtojumā tiek paturēti atvērtie paneļi, sadalījuma izmēri, ciļņu secība, aktīvās cilnes, sakļautie paneļi un peldošo logu pozīcijas.

Lai paneļi paliktu tur, kur tos novietojāt, saglabāts izkārtojums nav vajadzīgs. Kad CamCraft tiek aizvērts, tas patur tā brīža izkārtojumu, un nākamajā palaišanas reizē tas tiek atvērts: Properties rūts, ko pārvietojāt pa kreisi zem Browser, joprojām ir tur. **Open with the panels as they were at the last close** pēc noklusējuma ir ieslēgts. Izslēdziet to, lai sāktu ar noklusējuma izkārtojumu. Atiestatīšana (**Reset layout** vai **Reset to default** šajā logā) pirms aizvēršanas nākamajā palaišanas reizē dod noklusējuma izkārtojumu. Ja pēdējās aizvēršanas izkārtojumu nevar nolasīt, tiek izmantots pēdējais jūsu saglabātais vai ielādētais izkārtojums, citādi noklusējuma izkārtojums, un statusa rindā ir norādīts iemesls.

Paneļu izkārtojumi ir lietotnes iestatījumi failā `panel-setups.json`, atsevišķi no projekta. Izkārtojuma ielāde maina skata stāvokli un netiek ierakstīta atsaukšanas vēsturē.

## Vēl nav

Instrumentu bibliotēkas importēšana no citas sistēmas un rūtera darbgalda režīms (materiāla tiltiņi jau darbojas frēzmašīnas kontūru frēzēšanas operācijā Contour) šeit nav aprakstīti, jo to vēl nav zarā `main`.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
