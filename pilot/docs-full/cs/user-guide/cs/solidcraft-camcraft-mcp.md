> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Ovládání SolidCraft a CamCraft jedním externím agentem

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Jeden externí klient MCP, například Claude Code, se může v jedné konverzaci připojit k oběma desktopovým aplikacím. SolidCraft vytvoří součást. CamCraft importuje uloženou geometrii a naprogramuje její řezy. Nejde o to, že by vestavěný AI Chat aplikace CamCraft vystupoval jako klient SolidCraft.

Tento návod používá místní soubory a dvě viditelná okna desktopových aplikací. Končí ověřením v softwaru. Nespouští stroj ani neprokazuje bezpečnost stroje. Příklady příkazů byly zkontrolovány podle zdrojového kódu a nápovědy, ale nebyly vyzkoušeny jako úplná relace se dvěma aplikacemi. Použijte schémata nástrojů z nainstalovaných verzí.

## Připojení obou oken

Nejprve nainstalujte obě desktopové aplikace a k nim odpovídající CLI. Umístěte CLI do `PATH`, nebo níže použijte úplné cesty k jejich spustitelným souborům. Pro tento příklad vytvořte vyhrazenou místní složku. Složka musí existovat ještě před spuštěním SolidCraft. Všude níže nahraďte `/home/USER/cad-cam-demo` absolutní cestou k této složce. Nedávejte agentovi přístup k celé své domovské složce.

Spusťte aplikace v samostatných terminálech:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Jsou to dva různé porty zpětné smyčky (loopback), nikoli adresy HTTP URL. Ponechte je místní; nepřesměrovávejte je na jiný počítač ani je nezpřístupňujte veřejně. SolidCraft čte řídicí token ze souboru, který jeho aplikace pro daný port zapíše. Nekopírujte token do chatu ani do konfigurace klienta. Informace o balíčcích v sandboxu a o vyhledávání souboru s tokenem najdete ve veřejné [dokumentaci MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Pro Claude Code slučte tyto položky se souborem `.mcp.json` projektu. Zachovejte všechny stávající položky. V případě potřeby nahraďte názvy spustitelných souborů úplnými cestami. Ve Windows zapisujte zpětná lomítka v cestách v JSON jako `\\`.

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

Restartujte klienta a schvalte obě položky serverů. Každý server na straně klienta komunikuje protokolem MCP přes stdio. Každé CLI tvoří most k oknu své aplikace. U jiného klienta MCP použijte jeho formát konfigurace serveru stdio se stejnými příkazy a poli argumentů; `.mcp.json` je specifický pro Claude Code. Neregistrujte tyto porty jako koncové body Streamable HTTP.

Obě připojení ověřte ve výpisu nástrojů klienta. Požádejte SolidCraft o `version {}` a `inspect_design {}`. Požádejte CamCraft o `get_job {}`. Než začnete provádět změny, ověřte, že odpovědi popisují zamýšlená okna. Klient může před názvy nástrojů přidávat název serveru. V tomto návodu označují **SolidCraft** a **CamCraft** server; názvy v kódu jsou nástroje, které jednotlivé servery publikují, bez předpon specifických pro klienta.

Bez `--connect` vytvoří CamCraft samostatný dokument bez okna (headless). Jeho okno tyto úpravy nezobrazí. Jeho headless server zaznamenává propojení modelů, ale nespouští sledování souborů, které provádí okno.

## Příklad: deska s jednou průchozí dírou

Použijte prázdné cvičné dokumenty, ne existující zakázku. Než začnete, uložte veškerou rozdělanou práci. Řekněte agentovi:

> Pomocí SolidCraft vytvoř jednu desku v milimetrech, 40 krát 30 krát 10, s jednou průchozí dírou 6 mm na X20 Y15. Ulož ji místně. Importuj ji do CamCraft a připrav jednu operaci s vrtákem na předem rozměrově připraveném polotovaru. Vygeneruj a ověř, ale nespouštěj postprocesing. Před změnami stroje nebo postprocesoru se zeptej. Zastav se při každé chybě nebo neočekávaném rozměru. Bez mého výslovného svolení neposílej snímky obrazovky ani data CAD poskytovateli cloudových služeb.

### 1. Vytvoření a uložení součásti v SolidCraft

Zkontrolujte, že jednotky dokumentu v SolidCraft jsou milimetry. Nainstalované kontrakty příkazů zkontrolujte jeho nástrojem `describe_command` s `{"id":"solid.box"}` a `{"id":"solid.hole"}`. Tvary těchto příkazů dokumentuje veřejná [referenční příručka modelování](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md). Posílejte jednotlivé řádky do **SolidCraft** v uvedeném pořadí:

| Nástroj | Argumenty |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kvádr začíná ve svém dolním rohu, ne ve svém středu. Díra bez `depth` prochází skrz vše. Zkontrolujte, že výsledkem je jedno konečné těleso, že jeho meze jsou od [0,0,0] do [40,30,10] a že díra prochází horní plochou. Před uložením zkontrolujte chyby prvků. Při ukládání `.sc` ponechte zapnutou nativní mezipaměť modelu. Nepovažujte hlášení nástroje o úspěchu za důkaz správného tvaru.

CamCraft čte kontejnery `.sc` a `.solidcraft`, ale jen jejich konečnou geometrii uloženou v mezipaměti. Nepřehrává parametry, náčrty ani historii prvků ze SolidCraft. Současná čtečka vyžaduje:

- jedno konečné těleso B-rep, ne více těles, síťové těleso ani instanci v sestavě;
- těleso z kořene návrhu, ne těleso v komponentě. CamCraft odmítne těleso propojeného návrhu, umístěné kopie nebo přesunuté komponenty a v hlášení ho jmenuje. Umístění komponenty zatím neuplatňuje (#6707).
- jednotky dokumentu `mm`, `cm`, `m`, `in` nebo `ft` (model má v každé z nich svou skutečnou velikost);
- platnou mezipaměť, jejíž kontrolní součty SHA-256 dokumentu a datového obsahu souhlasí;
- podporované uspořádání kontejneru a mezipaměti a kódování těles `SCBREP05`.

Současná uspořádání mezipaměti jsou `solidcraft-model-cache/8` a `solidcraft-model-cache/10`, s producentem `solidcraft-truck-adapter/4`. Soubor uložený novější verzí SolidCraft může být nekompatibilní, i když má příponu `.sc`. Přečtěte si hlášení o odmítnutí; neobcházejte ho a nepřejmenovávejte příponu.

Pokud je nativní import odmítnut, použijte v **SolidCraft** `export` s `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Potom tuto cestu k souboru STEP použijte pro níže uvedený import a propojení v CamCraft. Pokud návrh obsahuje další tělesa, exportujte jen zamýšlenou součást; použijte exportní filtr `bodies` v SolidCraft se skutečnými názvy těles. STEP slouží k předání geometrie, ne k přenosu parametrů nebo historie mezi aplikacemi. STEP kopie návrhu s komponentami (propojený návrh, umístěná kopie nebo přesunutá komponenta) je sestavový soubor STEP. Když sestava některou součást přesouvá, otáčí nebo opakuje, CamCraft ho odmítne a v hlášení ho jmenuje, protože umístění v sestavě zatím neuplatňuje (#6707).

### 2. Import a kontrola propojení v CamCraft

Pošlete tato volání do **CamCraft**. Po výzvě v okně povolte čtení právě tohoto souboru:

| Nástroj | Argumenty |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Import ze souboru model rovnou propojí. V `get_job` zkontrolujte `models[].source`: zaznamenává `path` a `sha256`. V okně ověřte rozměry a orientaci. Název, který už některý model používá, tento model aktualizuje, proto `Plate` nepoužívejte znovu pro nesouvisející součást.

Chcete-li výslovně propojit existující model, použijte v **CamCraft** `set_model_link` s `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Tím se zaznamená aktuální kontrolní součet souboru; soubor se tím **neimportuje**. Než nastavíte propojení, synchronizujte odlišnou geometrii pomocí `import_model`. Chcete-li sledování ukončit, použijte `{"model":"Plate","path":null}` se stejným nástrojem. `set_model_link` je v registru sestaveném pomocí `tools.rs::all()`. `LinkWatch` je interní služba okna, ne nástroj MCP, který by se volal.

### 3. Vytvoření operace s vrtákem v CamCraft

Tento příklad začíná polotovarem, který už má rozměry vnějšího kvádru desky. Neprovádí čelní frézování polotovaru ani neobrábí jeho vnějšek. Nejprve zkontrolujte a ručně schvalte výběr vzorového stroje. Je to softwarová šablona, ne potvrzená definice vašeho fyzického stroje.

| Nástroj | Argumenty |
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

Ověřte, že `DR-0600` je v nainstalovaném katalogu vrták 6 mm. Před generováním zkontrolujte jeho dosah, držák nástroje, posuvové rychlosti, otáčky vřetena, souřadnice děr, hloubky, přesah při provrtání, polotovar a souřadný systém obrobku. Souřadným systémem obrobku je zde horní roh desky. `detect_holes` naplní existující operaci vrtání, operaci vyvrtávání otvoru nebo operaci závitu; jeho argumentem je `name` operace, ne model. Zkontrolujte, že našel přesně zamýšlenou díru. Nepokračujte s prázdným nebo neočekávaným seznamem děr.

U součásti s kapsami místo toho `detect_pockets` v **CamCraft** s `{"model":"Plate"}` vypíše rozpoznané kapsy a drážky, aniž by vytvořil operaci. Po kontrole ho zavolejte s vráceným `index` prvku jako `create`, s kompatibilním `tool` z dokumentu a s `name` operace. Například `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` je platné až po přidání tohoto nástroje a potvrzení prvku 0. Deska s průchozí dírou operaci pro kapsu nevyžaduje. Rozpoznávání vychází z geometrie a neslibuje, že každému prvku CAD odpovídá operace CAM.

### 4. Generování, ověření a uložení v CamCraft

| Nástroj | Argumenty |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Přečtěte si každou poznámku z generování a každé zjištění z ověření. `verify` hlásí `ok`, `held_by`, zjištění k operacím a `gate` na úrovni programu. Úspěšná výměna MCP neznamená úspěšné ověření. Zastavte se při odmítnutí, zastaralé dráze, blokujícím varování nebo nesplněné kontrolní bráně. Odstraňte příčinu a ověřte znovu; neodstraňujte bezpečnostní kontrolu, abyste ověřením prošli. Po výzvě schvalte zápis projektu. Uložený projekt `.cc` uchovávejte odděleně od souboru CAD.

## Změna souboru CAD bez nepozorované změny programu

Záměrnou změnu geometrie v SolidCraft uložte do stejné cesty `.sc`. U náhradního postupu přes STEP znovu exportujte STEP do stejné propojené cesty k souboru STEP; samotné uložení `.sc` tento soubor STEP nezmění.

Když je projekt CamCraft otevřený v okně desktopové aplikace, `LinkWatch` přibližně jednou za sekundu kontroluje propojené soubory. Po změně velikosti nebo času úpravy zkontroluje hash souboru. Nový hash SHA-256 zařadí do fronty opětovný import pod stejným názvem modelu pomocí `UpdateModel`. Dotčené operace přejdou do stavu **Stale**; aktualizuje se také polotovar vytvořený z tohoto modelu. Nic se samo znovu negeneruje ani neprojde postprocesorem. Pokud zdroj chybí nebo jej nelze přečíst, starý model zůstane na místě a problém se nahlásí. Než budete pokračovat, počkejte na dokončení importu a zkontrolujte stav modelu a operací pomocí `get_job`.

Po úpravě díry znovu zkontrolujte výběry prvků a znovu spusťte `detect_holes`. Po úpravě kapsy znovu projděte výstup `detect_pockets` a zkontrolujte geometrii a hloubky její operace. Potom znovu výslovně spusťte generování a ověření. CamCraft bez okna (headless) nemá automatické sledování souborů: `import_model` se stejným názvem modelu zopakujte sami. Absolutní cesty vylučují nejednoznačnost; odkazy relativní z pohledu okna se vyhodnocují vůči složce uloženého projektu.

## Výběry ploch se řídí názvy ze SolidCraft

Návrh SolidCraft `.sc` (formát mezipaměti modelu 10) uchovává u facet modelu název, který má každá plocha v SolidCraft. Soubor formátu 10, jehož názvy neodpovídají facetám, se importuje jako dříve, s jednou poznámkou.

Při opětovném importu modelu sleduje výběr plochy nebo záplaty (patch) v operaci svou plochu podle názvu ze SolidCraft. Výběr ji následuje jen tehdy, když názvy nenechávají žádnou pochybnost: stejné názvy má právě jedna nová plocha stejného druhu. Toto následování je součástí kroku zpět dané aktualizace.

Operace s výběrem, který následoval svou plochu, dostane řádek ke kontrole. Tento řádek blokuje spuštění postprocesoru, dokud operaci neoznačíte jako zkontrolovanou. Každý výběr, který následovat nemůže, je uveden ve zprávě o opětovném importu a v klíči `picks` výsledku `import_model`. Tyto plochy vyberte znovu. Soubor projektu ukládá záznam o zdrojových plochách modelu pod volitelným klíčem `source_faces`.

## Vrácení změn, schvalování a hranice soukromí

- **Dva zásobníky vrácení změn:** `undo {}` v CamCraft mění pouze historii CamCraft. `undo {}` v SolidCraft mění pouze historii SolidCraft. Konverzace není distribuovaná transakce. Funkce **Undo Turn** v AI Chat aplikace CamCraft nevrací změny, které v SolidCraft provedl externí klient. Před vrácením změn zkontrolujte obě aplikace; mezi voláními agenta mohl úpravy provést člověk.
- **Soubory jsou oddělené:** vrácením importu se nevrátí uložení v SolidCraft. Sledování souborů v okně po vrácení změn nepoužije ihned znovu soubor se stejným hashem; další změna souboru může vyvolat další import. Pokud má být zamýšleným společným stavem obnovená geometrie CAD, výslovně ji uložte.
- **Ruční potvrzení:** ponechte v externím klientovi zapnuté schvalovací dotazy. Pro `post`, `load_machine` a `edit_machine` vyžadujte výslovné potvrzení, přičemž musí být vidět přesné argumenty. Schvalovací brána živého okna CamCraft tato volání nikdy neschvaluje automaticky. Dotaz mohou vyvolat také změny souborů a mezí. Když se volání podléhající schválení spustí proti živému oknu, CamCraft v okně CamCraft otevře dialog `"Approve <tool>?"` a volání odmítá, dokud je v něm neschválíte; potom musí klient odeslat stejné volání znovu se stejnými argumenty (pokud je otevřený jiný dialog CamCraft, nejprve jej zavřete a akci opakujte). Server bez okna (headless) toto schvalovací rozhraní v okně neposkytuje; nepředpokládejte, že je poskytuje. Tento postup žádné volání `post` neprovádí. Před jakýmkoli pozdějším spuštěním postprocesoru musí člověk potvrdit stroj, řídicí systém, postprocesor, upínání obrobku, nástroje, ofsety a výstupní cestu. Softwarové ověření nemůže certifikovat stroj.
- **Soukromí v cloudu:** místní připojení MCP nedělá z externího agenta místního agenta. Argumenty nástrojů a odpovědi mohou odeslat poskytovateli jeho modelu parametry CAD, názvy, rozměry, cesty k souborům a snímky obrazovky. Než použijete cloudový model, získejte k těmto datům výslovné svolení. Jinak použijte skutečně místního/offline agenta a model. Zkontrolujte vlastní nastavení sítě, protokolování a uchovávání dat daného klienta. Předávací soubory CAD uchovávejte na místním disku; nevkládejte jejich nezpracované bajty do konverzace.
- **Ochrana soukromí se nepřenáší:** nastavení `ai_offline_only` v aplikaci CamCraft, přepínače pro výběr a snímky obrazovky ani omezení odpovědí poskytovatele neřídí externího klienta. Nepředpokládejte, že odstraňuje obrazové bloky nebo vynucuje navrhovaná cloudová pravidla pro jednotlivé servery. V externím klientovi zakažte nástroje vracející obrázky, pokud nejsou schválené. Kontrolujte i volání pouze pro čtení: čtení návrhu jej může zpřístupnit, i když se žádný soubor nezmění.

## Zdroje a další čtení

Kontrakty CamCraft zkontrolované ve verzi `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registr a schémata nástrojů](../../crates/app/src/mcp/tools.rs), jeho [nástroj pro propojení modelů](../../crates/app/src/mcp/model_link_tools.rs) a [vygenerovaná referenční příručka nástrojů](../agents/mcp-tools.md).
- [Most CLI](../../crates/app/src/mcp/bridge.rs), [volby spuštění](start-options.md) a [schvalovací brána živého okna](../../crates/app/src/mcp/live.rs).
- [Nativní čtečka SolidCraft](../../crates/kernel/src/solidcraft/mod.rs), [omezení mezipaměti](../../crates/kernel/src/solidcraft/cache.rs) a [sledování propojených souborů v okně](../../crates/ui/src/model_link_watch.rs).

Veřejná dokumentace MCP a referenční příručka modelování aplikace SolidCraft jsou odkazovány výše ve verzi `69ac4646de58dc64befd804157e95120a1622803`. Přečtěte si je kvůli změnám v nainstalované verzi. Jde o referenční popisy rozhraní, nikoli o důkaz, že tento postup byl spuštěn v obou aplikacích.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
