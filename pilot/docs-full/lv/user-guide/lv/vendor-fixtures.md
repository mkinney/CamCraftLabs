> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Ražotāja palīgierīces vai skrūvspīļu STEP modeļa izmantošana

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Stiprinājumu plākšņu, pamatplākšņu un moduļu skrūvspīļu ražotāji publicē savu izstrādājumu STEP modeļus. Šajā lapā parādīts, kā šādu modeli ienest CamCraft kā palīgierīci, pagriezt to pareizajā orientācijā, novietot uz mašīnas un saglabāt palīgierīču bibliotēkā. Turpmāk minētie nosaukumi ir tie, ko rāda lietotne.

## 1. Atveriet modeli: mērvienības un mērogs

1. Izvēlieties **File > Model** (Ctrl+O) un atlasiet `.step` (vai `.stp`) failu.
2. STEP fails, kurā deklarētas collas, tiek nolasīts collās un parādīts milimetros. Pārbaudiet vienu zināmu izmēru pēc ražotāja rasējuma (piemēram, plāksnes kopējo garumu). Ja tas atšķiras 25.4 reizes, faila mērvienība nav tāda, kā norādīts rasējumā; pirms turpināt, palūdziet ražotājam metrisku vai izlabotu modeli.
3. Uzstādījuma lapā **Post** ir izvēle **Program units**: **Millimeters** vai **Inches**. Tā maina to, kā skaitļi tiek rādīti un ievadīti, un postprocesētās programmas mērvienību. Pats modelis vienmēr tiek glabāts milimetros.
4. STEP kopsalikums, kas ar detaļas eksemplāriem (occurrences) to pārvieto, pagriež vai atkārto, tiek noraidīts, un ziņojumā ir nosaukts ķermenis. CamCraft pagaidām nepiemēro kopsalikuma izvietojumus (#6707). Pirms #6707 šāda detaļa tika ielādēta nepareizā vietā vai tikai vienā eksemplārā. Palūdziet ražotājam modeli kā vienu detaļu vai eksportējiet to no CAD programmas kā vienu detaļu bez kopsalikuma struktūras.

## 2. Orientējiet to tā, lai tas stāvētu uz galda

Modelim jāstāv uz mašīnas galda ar montāžas skaldni uz leju.

1. Atlasiet importēto modeli pārlūka kokā, lai atvērtu tā lapu **Model**. Pogas **Turn X+ / X- / Y+ / Y- / Z+ / Z-** pagriež modeli par ceturtdaļapgriezienu ap globālajām asīm un tiek piemērotas uzreiz.
2. Jebkuram citam leņķim ievadiet **Tilt about X (roll)**, **Tilt about Y (pitch)** un **Turn about Z (yaw)** grādos (un **X**, **Y**, **Z**, lai to pārvietotu), pēc tam nospiediet **Apply**. Katra izmaiņa ir viens atsaukšanas solis. (Pagriešanas vadīklas un **Align WCS (3-2-1)** vadīklas sadaļā **Setup > Origin** pārvieto uzstādījuma sagataves koordinātu sistēmu, nevis modeli. Neizmantojiet tās, lai pieceltu palīgierīci.)
3. Pirms turpināt, apskatiet modeli no augšas: detaļai jāstāv tā, kā tā atradīsies uz mašīnas.

## 3. Atzīmējiet to kā palīgierīci

1. Pārlūka kokā atveriet modeļa izvēlni un izvēlieties **Use as fixture** (vai **Stop using as fixture**, lai atceltu palīgierīces statusu).
2. Palīgierīcei tiek pārbaudītas sadursmes ar instrumenta trajektorijām. Tā netiek apstrādāta: CamCraft noraida operāciju, kuras avots ir palīgierīce.
3. Lai pievienotu palīgierīci tieši no faila, atveriet uzstādījuma mezglu **Fixtures** un izvēlieties **Import fixture…**.

## 4. Novietojiet to uz mašīnas

1. Atveriet **Setup > Setups**, atrodiet palīgierīci sadaļā **Fixtures** un tās rindā izvēlieties **Locate part…** (detaļas novietošana).
2. Izvēlieties no viena līdz trim salāgojumiem: detaļas skaldni vai virsotni, pēc tam palīgierīces skaldni vai virsotni, uz kuras tā balstās. Tipiski salāgojumi ir pamatne, nekustīgais žoklis un atdure (trīs punkti, 3-2-1).
3. Ja nepieciešams, iestatiet nobīdi milimetros vai pagriezienu grādos, pēc tam izvēlieties **Apply locate**. CamCraft noraida novietojumu, kas ievieto detaļu palīgierīces iekšpusē, un paskaidro, kāpēc.
4. To pašu novietošanu var sākt no detaļas rindas **Locate in fixture** (novietot palīgierīcē) modeļa lapā.

## 5. Saglabājiet to bibliotēkā un izmantojiet atkārtoti

1. Uzstādījuma mezglā **Fixtures** izvēlieties **Save fixture to library…** (saglabāt palīgierīci bibliotēkā). CamCraft pajautā, pirms aizstāj ierakstu ar tādu pašu nosaukumu.
2. Citā uzstādījumā vai dokumentā atveriet mezglu **Fixtures**, izvēlieties **Insert from library…** un pēc tam atlasiet ierakstu.

## 6. Ierobežojumi, kas jāzina

- **Nemainīgs žokļu atvērums.** Ražotāja skrūvspīļu modelim ir viens žokļu atvērums. Modelējiet to ar atvērumu, kādu izmantosiet, vai izmantojiet iebūvētās parametriskās skrūvspīles (ieviestas ar PR #802, #788).
- **Stiprinājumu plāksnes urbumu tīkls.** Iebūvētās stiprinājumu plāksnes novieto palīgierīces uz urbumu tīkla vienā solī (ieviests ar PR #823, #819). Izmantojiet **Locate part…**, lai novietotu palīgierīci, kas neatrodas uz plāksnes urbumu tīkla.
- **Pārbaudiet drošības attālumus.** Modelis ir tikai tik precīzs, cik precīzs ir ražotāja fails. Pirms pirmās griešanas pārbaudiet drošības attālumu uz reālā aprīkojuma.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
