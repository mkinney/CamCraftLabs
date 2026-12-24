> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# SolidCraft un CamCraft vadīšana ar vienu ārēju aģentu

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Viens ārējs MCP klients, piemēram, Claude Code, vienā sarunā var savienoties ar abām darbvirsmas lietotnēm. SolidCraft izveido detaļu. CamCraft importē saglabāto ģeometriju un ieprogrammē tās griešanu. Tas nav CamCraft iebūvētais AI Chat, kas darbotos kā SolidCraft klients.

Šajā pamācībā izmanto lokālus failus un divus redzamus darbvirsmas logus. Tā beidzas ar programmatūras pārbaudi. Tā nedarbina darbgaldu un neapliecina darbgalda drošību. Komandu piemēri ir pārbaudīti pēc pirmkoda un palīdzības, bet nav izmēģināti kā pilna divu lietotņu sesija. Izmantojiet savu instalēto versiju instrumentu shēmas.

## Abu logu savienošana

Vispirms instalējiet abas darbvirsmas lietotnes un tām atbilstošos CLI. Pievienojiet CLI mainīgajam `PATH` vai tālāk norādiet to pilnos izpildfailu ceļus. Izveidojiet šim piemēram atsevišķu lokālu mapi. Mapei jāpastāv, pirms tiek palaists SolidCraft. Visur tālāk aizstājiet `/home/USER/cad-cam-demo` ar šīs mapes absolūto ceļu. Nedodiet aģentam piekļuvi visai savai mājas mapei.

Palaidiet lietotnes atsevišķos termināļos:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Tie ir divi dažādi atgriezeniskās cilpas (loopback) porti, nevis HTTP URL. Atstājiet tos lokālus; nepāradresējiet tos uz citu datoru un nepadariet tos publiski pieejamus. SolidCraft nolasa vadības marķieri no faila, ko tā lietotne ieraksta šim portam. Nekopējiet marķieri sarunā vai klienta konfigurācijā. Par pakotnēm smilškastē un marķiera faila atrašanu skatiet publisko [MCP dokumentāciju](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Claude Code gadījumā apvienojiet šos ierakstus ar projekta failu `.mcp.json`. Saglabājiet visus esošos ierakstus. Ja nepieciešams, aizstājiet izpildfailu nosaukumus ar pilniem ceļiem. Operētājsistēmā Windows atpakaļvērstās slīpsvītras JSON ceļos ekranējiet kā `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Restartējiet klientu un apstipriniet abus servera ierakstus. Katrs serveris, ar ko sazinās klients, izmanto MCP caur stdio. Katrs CLI veido tiltu uz savas lietotnes logu. Citam MCP klientam izmantojiet tā stdio serveru konfigurācijas formātu ar tām pašām komandām un argumentu masīviem; `.mcp.json` attiecas tikai uz Claude Code. Nereģistrējiet šos portus kā Streamable HTTP galapunktus.

Ar klienta instrumentu sarakstu pārliecinieties, ka abi savienojumi darbojas. Pieprasiet no SolidCraft `version {}` un `inspect_design {}`. Pieprasiet no CamCraft `get_job {}`. Pirms veicat izmaiņas, pārliecinieties, ka atbildes apraksta paredzētos logus. Klients var pievienot instrumentu nosaukumiem servera nosaukumu kā priedēkli. Šajā pamācībā **SolidCraft** un **CamCraft** apzīmē serveri; koda pierakstā dotie nosaukumi ir instrumenti, ko publicē katrs serveris, bez klientam specifiskajiem priedēkļiem.

Bez `--connect` CamCraft izveido atsevišķu dokumentu bez grafiskās saskarnes (headless). Tā logā šīs izmaiņas nebūs redzamas. Tā serveris bez grafiskās saskarnes reģistrē modeļu saites, bet nedarbina loga failu uzraudzītāju.

## Piemērs: plāksne ar vienu caurejošu caurumu

Izmantojiet tukšus piemēra dokumentus, nevis esošu uzdevumu. Pirms sākat, saglabājiet visu esošo darbu. Pasakiet aģentam:

> Izmantojiet SolidCraft, lai milimetru mērvienībās izveidotu vienu plāksni 40 × 30 × 10 ar vienu 6 mm caurejošu caurumu pozīcijā X20 Y15. Saglabājiet to lokāli. Importējiet to CamCraft un sagatavojiet vienu urbšanas operāciju iepriekš izmērā sagatavotai sagatavei. Ģenerējiet un pārbaudiet, bet nepalaidiet postprocesoru. Pirms darbgalda vai postprocesora izmaiņām jautājiet. Apstājieties pie jebkuras kļūdas vai negaidīta izmēra. Bez manas nepārprotamas atļaujas nesūtiet ekrānuzņēmumus vai CAD datus mākoņpakalpojumu sniedzējam.

### 1. Detaļas izveide un saglabāšana programmā SolidCraft

Pārbaudiet, vai SolidCraft dokumenta mērvienības ir milimetri. Izmantojiet tā instrumentu `describe_command` ar `{"id":"solid.box"}` un `{"id":"solid.hole"}`, lai pārbaudītu instalēto komandu specifikācijas. Publiskajā [modelēšanas uzziņā](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) ir dokumentētas šo komandu formas. Nosūtiet katru rindu serverim **SolidCraft** norādītajā secībā:

| Instruments | Argumenti |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Paralēlskaldnis sākas savā apakšējā stūrī, nevis centrā. Caurums bez `depth` iet cauri visam. Pārbaudiet, vai ir viens gala ķermenis, robežas no [0,0,0] līdz [40,30,10] un caurums caur augšējo skaldni. Pirms saglabāšanas pārbaudiet elementu kļūdas. Saglabājot `.sc`, atstājiet ieslēgtu natīvā modeļa kešatmiņu. Neuzskatiet instrumenta ziņojumu par veiksmīgu izpildi par formas pierādījumu.

CamCraft nolasa `.sc` un `.solidcraft` konteinerus, bet tikai to kešatmiņā saglabāto gala ģeometriju. Tas neatkārto SolidCraft parametrus, skices vai elementu vēsturi. Pašreizējam lasītājam nepieciešams:

- viens gala B-rep ķermenis, nevis vairāki ķermeņi, režģa ķermenis vai kopsalikuma instance;
- ķermenis konstrukcijas saknē, nevis ķermenis komponentā. CamCraft noraida saistītas konstrukcijas, izvietotas kopijas vai pārvietota komponenta ķermeni un ziņojumā to nosauc vārdā. Tas vēl nepiemēro komponenta izvietojumu (#6707).
- dokumenta mērvienības `mm`, `cm`, `m`, `in` vai `ft` (katrā no tām modelim ir patiesais izmērs);
- derīga kešatmiņa, kuras dokumenta un datu satura SHA-256 kontrolsummas sakrīt;
- atbalstīts konteinera/kešatmiņas izkārtojums un `SCBREP05` ķermeņa kodējums.

Pašreizējie kešatmiņas izkārtojumi ir `solidcraft-model-cache/8` un `solidcraft-model-cache/10` ar veidotāju `solidcraft-truck-adapter/4`. Ar jaunāku SolidCraft versiju saglabāts fails var būt nesaderīgs pat tad, ja tā paplašinājums ir `.sc`. Izlasiet atteikuma ziņojumu; neapejiet atteikumu un nepārdēvējiet paplašinājumu.

Ja natīvais imports tiek noraidīts, izmantojiet **SolidCraft** `export` ar `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Pēc tam izmantojiet šo STEP faila ceļu tālāk aprakstītajam CamCraft importam un saitei. Ja konstrukcijā ir citi ķermeņi, eksportējiet tikai paredzēto detaļu; izmantojiet SolidCraft eksporta filtru `bodies` ar faktiskajiem ķermeņu nosaukumiem. STEP nodod tikai ģeometriju, tas nepārnes parametrus vai vēsturi starp lietotnēm. Konstrukcijas ar komponentiem (saistīta konstrukcija, izvietota kopija vai pārvietots komponents) STEP kopija ir kopsalikuma STEP fails. CamCraft to noraida un ziņojumā nosauc vārdā, ja kopsalikums pārvieto, pagriež vai atkārto detaļu, jo tas vēl nepiemēro kopsalikuma izvietojumus (#6707).

### 2. Modeļa importēšana un saites pārbaude programmā CamCraft

Nosūtiet šos izsaukumus serverim **CamCraft**. Kad logā tiek prasīts, atļaujiet nolasīt tikai tieši šo vienu failu:

| Instruments | Argumenti |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Imports no faila jau izveido modeļa saiti. Ar `get_job` pārbaudiet `models[].source`: tur ir reģistrēti `path` un `sha256`. Logā pārbaudiet izmērus un orientāciju. Ja nosaukumu jau izmanto kāds modelis, tiek atjaunināts šis modelis, tāpēc neizmantojiet `Plate` atkārtoti nesaistītai detaļai.

Lai tieši sasaistītu esošu modeli, izmantojiet **CamCraft** `set_model_link` ar `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Tas reģistrē pašreizējā faila kontrolsummu; tas **neimportē** failu. Ja ģeometrija atšķiras, pirms saites iestatīšanas sinhronizējiet to ar `import_model`. Lai pārtrauktu uzraudzību, ar to pašu rīku izmantojiet `{"model":"Plate","path":null}`. `set_model_link` atrodas reģistrā, ko sastāda `tools.rs::all()`. `LinkWatch` ir iekšējs loga pakalpojums, nevis izsaucams MCP rīks.

### 3. Urbšanas operācijas izveide programmā CamCraft

Šis piemērs sākas ar sagatavi, kuras izmērs jau atbilst plāksnes ārējam gabarītam. Tajā nenofrēzē sagataves augšējo virsmu (face) un neapfrēzē (mill) tās ārpusi. Vispirms pārbaudiet un manuāli apstipriniet piemēra darbgalda izvēli. Tā ir programmatūras sagatavne, nevis apstiprināts jūsu fiziskā darbgalda apraksts.

| Instruments | Argumenti |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Pārliecinieties, ka `DR-0600` instalētajā katalogā ir 6 mm urbis. Pirms ģenerēšanas pārbaudiet tā izmantojamo garumu, turētāju, padeves, vārpstas ātrumu, caurumu koordinātas, dziļumus, izeju cauri detaļai, sagatavi un WCS. Šeit WCS ir plāksnes augšējais stūris. `detect_holes` aizpilda esošu urbšanas, urbuma izvirpošanas vai vītnes operāciju; tā arguments ir operācijas `name`, nevis modelis. Pārbaudiet, vai tas atrada tieši paredzēto caurumu. Neturpiniet, ja caurumu saraksts ir tukšs vai negaidīts.

Ja detaļai ir kabatas, tad **CamCraft** `detect_pockets` ar `{"model":"Plate"}` parāda atpazītās kabatas un rievas, neizveidojot operāciju. Pēc pārbaudes izsauciet to, norādot atgriezto elementa `index` kā `create`, saderīgu dokumenta instrumentu `tool` un operācijas `name`. Piemēram, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` ir derīgs tikai pēc tam, kad šis instruments ir pievienots un elements 0 ir apstiprināts. Plāksnei ar caurejošo caurumu kabatas operācija nav nepieciešama. Atpazīšana balstās uz ģeometriju; tā nesola, ka katram CAD elementam atbilst CAM operācija.

### 4. Ģenerēšana, pārbaude un saglabāšana programmā CamCraft

| Instruments | Argumenti |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Izlasiet visas ģenerēšanas piezīmes un pārbaudes konstatējumus. `verify` ziņo `ok`, `held_by`, operāciju konstatējumus un programmas līmeņa `gate`. Veiksmīga MCP datu apmaiņa nenozīmē, ka pārbaude ir izturēta. Apstājieties, ja ir atteikums, novecojusi trajektorija, bloķējošs brīdinājums vai neizturēta kontrole (gate). Novērsiet cēloni un pārbaudiet vēlreiz; neizņemiet drošības pārbaudi, lai panāktu, ka pārbaude ir izturēta. Kad tiek prasīts, apstipriniet projekta ierakstīšanu. Glabājiet saglabāto `.cc` projektu atsevišķi no CAD faila.

## CAD faila mainīšana, nemainot programmu nemanāmi

Apzinātu ģeometrijas izmaiņu programmā SolidCraft saglabājiet tajā pašā `.sc` faila ceļā. Ja izmantojat STEP rezerves variantu, vēlreiz eksportējiet STEP tajā pašā sasaistītajā STEP faila ceļā; `.sc` saglabāšana pati par sevi šo STEP failu nemaina.

Kamēr CamCraft projekts ir atvērts darbvirsmas logā, `LinkWatch` aptuveni reizi sekundē pārbauda saistītos failus. Ja mainās faila lielums vai izmaiņu laiks, tas pārbauda faila jaucējvērtību. Jauna SHA-256 vērtība ar `UpdateModel` ieliek rindā atkārtotu importu ar to pašu modeļa nosaukumu. Skartās operācijas kļūst **Stale**; atjaunojas arī no šī modeļa izveidotā sagatave. Nekas pats no sevis netiek ne pārģenerēts, ne apstrādāts ar postprocesoru. Ja avota fails trūkst vai nav nolasāms, vecais modelis paliek savā vietā, un par problēmu tiek ziņots. Pirms turpināt, sagaidiet importa beigas un ar `get_job` apskatiet modeļa un operāciju stāvokli.

Pēc urbuma labošanas vēlreiz pārbaudiet elementu izvēles un palaidiet `detect_holes`. Ja labota kabata, vēlreiz apskatiet `detect_pockets` un pārskatiet tās operācijas ģeometriju un dziļumus. Pēc tam pats vēlreiz palaidiet ģenerēšanu un pārbaudi. CamCraft bezloga režīmā nav automātiska vērotāja: pats atkārtojiet `import_model` ar to pašu modeļa nosaukumu. Absolūtie ceļi novērš neskaidrības; saites, kas logā ir relatīvas, tiek atrisinātas attiecībā pret saglabātā projekta mapi.

## Skaldņu izvēles seko SolidCraft nosaukumiem

SolidCraft `.sc` konstrukcija (modeļa kešatmiņas 10. formāts) blakus modeļa facetēm saglabā katras skaldnes SolidCraft nosaukumu. 10. formāta fails, kura nosaukumi neatbilst facetēm, tiek importēts tāpat kā iepriekš, ar vienu piezīmi.

Atkārtoti importējot modeli, operācijas skaldnes vai virsmas ielāpa izvēle seko savai skaldnei pēc SolidCraft nosaukuma. Izvēle seko tikai tad, ja nosaukumi neatstāj šaubas: tieši vienai jaunai tāda paša veida skaldnei ir tie paši nosaukumi. Šī sekošana ietilpst atjauninājuma atsaukšanas solī.

Operācijai, kuras izvēle ir sekojusi, tiek pievienota pārskatīšanas rinda. Šī pārskatīšanas rinda neļauj palaist postprocesoru, līdz atzīmējat operāciju kā pārskatītu. Katra izvēle, kas nevar sekot, tiek nosaukta atkārtotā importa ziņojumā un `import_model` rezultāta atslēgā `picks`. Izvēlieties šīs skaldnes vēlreiz. Projekta fails saglabā modeļa avota skaldņu ierakstu neobligātajā atslēgā `source_faces`.

## Atsaukšanas, apstiprināšanas un privātuma robežas

- **Divi atsaukšanas steki:** CamCraft `undo {}` maina tikai CamCraft vēsturi. SolidCraft `undo {}` maina tikai SolidCraft vēsturi. Saruna nav sadalīta transakcija. CamCraft AI Chat **Undo Turn** neatsauc ārēja klienta veiktās izmaiņas SolidCraft. Pirms atsaukšanas apskatiet abas lietotnes; starp aģenta izsaukumiem cilvēks var būt veicis labojumus.
- **Faili ir atsevišķi:** importa atsaukšana neatsauc SolidCraft veikto saglabāšanu. Loga vērotājs pēc atsaukšanas uzreiz nepielieto atkārtoti to pašu faila jaucējvērtību; ja fails mainās vēlreiz, tas var izraisīt vēl vienu importu. Ja atjaunotajai CAD ģeometrijai jābūt kopīgajam stāvoklim, saglabājiet to nepārprotami.
- **Manuāla apstiprināšana:** atstājiet ieslēgtus ārējā klienta apstiprināšanas mehānismus. Pieprasiet nepārprotamu apstiprinājumu izsaukumiem `post`, `load_machine` un `edit_machine` ar redzamiem precīziem argumentiem. CamCraft aktīvā loga vārteja šos izsaukumus nekad neapstiprina automātiski. Apstiprinājumu var prasīt arī failu un ierobežojumu izmaiņas. Kad izsaukums, kam vajag apstiprinājumu, tiek izpildīts pret aktīvo logu, CamCraft savā logā atver dialoglodziņu `"Approve <tool>?"` un atsaka izsaukumu, līdz to tur apstiprināt; pēc tam klientam vēlreiz jānosūta tas pats izsaukums ar tiem pašiem argumentiem (ja ir atvērts cits CamCraft dialoglodziņš, vispirms aizveriet to un mēģiniet vēlreiz). Bezloga serveris šādu apstiprināšanas saskarni logā nenodrošina; neuzskatiet, ka tas to dara. Šajā aprakstītajā piemērā `post` izsaukums netiek veikts. Pirms jebkuras vēlākas postprocesora palaišanas cilvēkam jāapstiprina darbgalds, vadības sistēma, postprocesors, sagataves nostiprināšana, instrumenti, nulles punkti un instrumentu korekcijas, kā arī izvades ceļš. Programmatūras veikta pārbaude nevar sertificēt darbgaldu.
- **Mākoņa privātums:** lokāls MCP savienojums nepadara ārējo aģentu lokālu. Rīku argumenti un atbildes var nosūtīt tā modeļa pakalpojumu sniedzējam CAD parametrus, nosaukumus, izmērus, failu ceļus un ekrānuzņēmumus. Pirms mākoņa modeļa izmantošanas saņemiet nepārprotamu atļauju šiem datiem. Citādi izmantojiet patiešām lokālu/bezsaistes aģentu un modeli. Pārbaudiet paša klienta tīkla, žurnalēšanas un datu glabāšanas iestatījumus. CAD nodošanas failus glabājiet lokālajā diskā; neielīmējiet sarunā to neapstrādātos baitus.
- **Privātuma vārteja netiek mantota:** CamCraft lietotnes iekšējais `ai_offline_only`, atlases/ekrānuzņēmumu slēdži un pakalpojumu sniedzēja atbilžu ierobežojumi nekontrolē ārēju klientu. Neuzskatiet, ka tas izņem attēlu blokus vai nodrošina ierosinātas mākoņa politikas ievērošanu katram serverim. Ārējā klientā atspējojiet rīkus, kas atgriež attēlus, ja vien tie nav apstiprināti. Pārskatiet arī tikai lasīšanas izsaukumus: konstrukcijas nolasīšana var to atklāt pat tad, ja neviens fails nemainās.

## Avoti un papildu lasāmviela

CamCraft saskarnes līgumi pārbaudīti versijā `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Rīku reģistrs un shēmas](../../crates/app/src/mcp/tools.rs), tā [modeļa saites rīks](../../crates/app/src/mcp/model_link_tools.rs) un [ģenerētā rīku uzziņa](../agents/mcp-tools.md).
- [CLI tilts](../../crates/app/src/mcp/bridge.rs), [palaišanas opcijas](start-options.md) un [aktīvā loga apstiprināšanas vārteja](../../crates/app/src/mcp/live.rs).
- [Iebūvētais SolidCraft lasītājs](../../crates/kernel/src/solidcraft/mod.rs), [kešatmiņas ierobežojumi](../../crates/kernel/src/solidcraft/cache.rs) un [loga saišu vērotājs](../../crates/ui/src/model_link_watch.rs).

Saites uz SolidCraft publisko MCP dokumentāciju un modelēšanas uzziņu ir norādītas iepriekš, versijā `69ac4646de58dc64befd804157e95120a1622803`. Izlasiet tās, lai uzzinātu par izmaiņām instalētajā versijā. Tās ir saskarnes uzziņas, nevis pierādījums, ka šis piemērs ir izpildīts abās lietotnēs.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
