+++
title = "Windows problēmu novēršana"
description = "Izmēģiniet citu grafikas aizmugursistēmu, pārbaudiet datoru, kas sastingst, un apkopojiet noderīgu problēmas ziņojumu."
weight = 6
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Lietotne nestartējas vai uzreiz aizveras

Izmēģiniet citu grafikas aizmugursistēmu: veidu, kādā CamCraft zīmē savu logu. Aizveriet CamCraft, ar peles labo pogu noklikšķiniet uz tās Windows saīsnes, izvēlieties **Properties** un rediģējiet **Target**. Izpildfaila ceļu atstājiet pēdiņās un aiz aizverošās pēdiņas pievienojiet opciju. Piemēram, ceļu aizstājot ar savas instalācijas ceļu:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Noklikšķiniet uz **Apply** un palaidiet šo saīsni. Izmēģiniet aizmugursistēmas pa vienai:

- `--gpu-backend vulkan` izmanto Vulkan. Integrētā AMD adapterī CamCraft jau mēģina Vulkan pirms Direct3D 12. Ja ar automātisko izvēli ekrāns kļūst melns, palaidiet ar šo opciju.
- `--gpu-backend dx12` izmanto Direct3D 12, Windows vietējo grafikas saskarni. Diskrēta videokarte un hibrīda portatīvais dators joprojām vispirms mēģina šo aizmugursistēmu.
- `--gpu-backend gl` izmanto OpenGL, vēl vienu grafikas saskarni, kas var palīdzēt, ja draiverim ir problēmas ar pārējām aizmugursistēmām.

Šīs opcijas nesalabo draiveri un negarantē, ka kāda aizmugursistēma darbosies jūsu datorā. Pierakstiet, kuras startējas veiksmīgi. Lai atgrieztos pie automātiskās izvēles, noņemiet opciju. Ja redzat konkrētu kļūdas ziņojumu, skatiet [Problēmu novēršana](@/guide/reference/troubleshooting.md).

## Viss dators sastingst vai ekrānā redzams “sniegs”

Sastingusi darbvirsma vai bojāts attēls var liecināt par grafikas draivera vai aparatūras uzkāršanos, kas rodas laikā, kad CamCraft zīmē savu 3D skatu. Tas atšķiras no gadījuma, kad aizveras tikai CamCraft logs. Pēc šī simptoma vien nevar noteikt bojāto komponentu. Viens ziņojums bija par galddatoru ar Ryzen 5 un iebūvētu Radeon grafiku; tas nepierāda, ka katram līdzīgam datoram ir tāda pati problēma.

Pirms testēšanas saglabājiet savu darbu. Veiciet šīs pārbaudes norādītajā secībā, katrā reizē mainot tikai vienu lietu:

1. Instalējiet jaunāko piemēroto grafikas draiveri no [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) vai [NVIDIA](https://www.nvidia.com/en-us/drivers/), kas atbilst jūsu grafikas aparatūrai un Windows versijai. Restartējiet datoru un mēģiniet vēlreiz.
2. Integrētā grafika izmanto to pašu datora galveno operatīvo atmiņu (RAM). Ja BIOS ir iespējots **XMP** vai **EXPO** atmiņas profils, pamēģiniet to izslēgt, lai pārbaudītu darbību ar standarta RAM iestatījumiem. Pierakstiet sākotnējo iestatījumu, lai to varētu atjaunot. Ja mātesplate piedāvā **UMA Frame Buffer Size**, sāciet ar tā parasto iestatījumu **Auto**. Manuālu 2–4 GB piešķīrumu izmēģiniet tikai tad, ja plates ražotājs to atbalsta un jums ir pietiekami daudz RAM; pieejamās iespējas un piemērotie apjomi ir atkarīgi no uzstādītās RAM. Tas ir diagnostikas mēģinājums, nevis pierādīts risinājums sasalšanai. Tas rezervē RAM grafikai un atstāj mazāk atmiņas Windows. Skatiet [AMD norādījumus par UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Datora vai mātesplates ražotāja atbalsta lapā pārbaudiet, vai ir pieejams BIOS atjauninājums. Ievērojiet šī ražotāja norādījumus tieši savam modelim un nodrošiniet, lai barošana netiktu pārtraukta visā atjaunināšanas laikā.
4. Salīdziniet procesora un grafikas temperatūru ar aparatūras ražotāja noteiktajām robežvērtībām. Pārtrauciet testēšanu, ja temperatūra pārsniedz šīs robežvērtības. Pārbaudiet dzesēšanu un, ja dators joprojām ir nestabils, meklējiet aparatūras atbalstu.

## Paša datora testēšana

Vispirms saglabājiet darbu un aizveriet citas lietotnes. Slodzes testi var izraisīt nestabila datora sasalšanu vai restartēšanos. Šiem instrumentiem ir bezmaksas versijas personīgai lietošanai; tie ir minēti kā diagnostikas iespējas, un CamCraft tos neiesaka kā apstiprinātus:

| Instruments | Ko tas pārbauda |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testē RAM pēc sāknēšanas no USB diska. Ievērojiet tā norādījumus par USB sagatavošanu; testa attēla ierakstīšana izdzēš izvēlēto USB disku. |
| [OCCT](https://www.ocbase.com/occt) | Testē procesora, RAM un grafikas stabilitāti, uzraugot temperatūru. Veiciet pa vienam testam. |
| [HWiNFO64](https://www.hwinfo.com/) | Rāda aparatūras sensoru datus, tostarp procesora un grafikas temperatūru; pats tas tos slodzes testam nepakļauj. |

Sekmīgi izturēts tests nepierāda, ka visas sastāvdaļas un draiveri ir kārtībā. Pierakstiet kļūdas un temperatūras, nevis atkārtoti lieciet datoram, kas sasalst, veikt to pašu testu.

## Ko mums nosūtīt

Norādiet CamCraft **version**, savu Windows versiju, kuru aizmugursistēmu izmēģinājāt un tieši kurā solī radās kļūme. Uzrakstiet, vai aizvērās tikai CamCraft, vai arī viss dators pārstāja reaģēt. Pievienojiet kļūdas tekstu un nelielu projektu, ar kuru problēmu var atkārtot, ja varat ar to dalīties.

Nospiediet **Windows+R**, ierakstiet `dxdiag`, nospiediet **Enter** un pēc tam izvēlieties **Save All Information**. Atskaitē ir aprakstīta jūsu grafikas aparatūra un draiveri. Tajā ir iekļauts **PC name**. Pirms kopīgošanas izlasiet atskaiti un izņemiet personisko informāciju, kuru nevēlaties publicēt.

CamCraft uztur žurnālfailu `%APPDATA%\camcraft\camcraft.log` un to pašu diagnostikas informāciju izvada terminālī, no kura programma palaista. Katra palaišanas reize papildina failu. Lai to atrastu, nospiediet **Windows+R**, ierakstiet `%APPDATA%\camcraft` un nospiediet **Enter**.

Lai izmēģinātu citu grafikas aizmugursistēmu, atveriet **Command Prompt** (`cmd.exe`) un izpildiet tālāk norādīto komandu, izmantojot ceļu uz savu izpildāmo failu:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Atkārtojiet problēmu un aizveriet CamCraft. Pirms žurnāla kopīgošanas pārbaudiet, vai tajā nav personiskas informācijas. Ja sasalst viss dators, pēdējie ziņojumi var netikt ierakstīti.

Nosūtiet atskaiti un pieejamo žurnālu kā [GitHub problēmas ziņojumu](https://github.com/NeoTech/Camcraft/issues) vai [CamCraft Discord](https://discord.gg/bBWjkAgX5) serverī. Tur iesniegtie ziņojumi var būt publiski.

## Windows uz ARM un virtuālās mašīnas

Windows laidiens ir x64 būvējums. Windows 11 uz ARM to darbina ar x64 emulāciju, kas rada papildu slodzi. Virtuālās mašīnas ir atkarīgas arī no grafikas adapteriem un draiveriem, ko tās nodrošina Windows sistēmai.

Ir ziņots par vienu Parallels ARM virtuālo mašīnu, kurā CamCraft darbojās ar programmatūras renderētāju, kas zīmē ar procesoru un bija lēnāks. Tas ir ziņots rezultāts no šīs konfigurācijas, nevis saderības garantija citām virtuālajām mašīnām vai ARM datoriem. Atskaitē norādiet virtuālās mašīnas produktu, Windows versiju un grafikas adapteri.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
