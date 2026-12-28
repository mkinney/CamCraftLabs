+++
title = "AI एजेंट (MCP)"
description = "AI एजेंट को CamCraft चलाने दें: सेटअप, रन मोड, टूल, अनडू और सुरक्षा।"
weight = 2
aliases = ["guide/mcp/"]
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

CamCraft में एक [Model Context Protocol](https://modelcontextprotocol.io) (MCP) सर्वर शामिल है। इससे जुड़ा AI एजेंट उसी तरह जॉब बना सकता है जैसे आप विंडो में बनाते हैं: मॉडल इम्पोर्ट करना, स्टॉक सेट करना, टूल और ऑपरेशन जोड़ना, टूलपाथ जनरेट करना, उन्हें सत्यापित करना, NC प्रोग्राम पोस्ट करना, और अपने किए हुए को अनडू करना। एजेंट का हर बदलाव वही अनडू-योग्य कमांड चलाता है जिसे विंडो इस्तेमाल करती है, इसलिए जाँचें और अनडू इतिहास एक जैसा व्यवहार करते हैं।

## सर्वर शुरू करना

सर्वर कमांड-लाइन टूल का हिस्सा है:

```
camcraft-cli mcp
```

यह स्टैंडर्ड इनपुट और आउटपुट पर JSON-RPC 2.0 में संवाद करता है, प्रति लाइन एक संदेश (MCP stdio ट्रांसपोर्ट), इसलिए stdout पर और कुछ भी कभी प्रिंट नहीं होता। सामान्यतः आप इसे हाथ से नहीं चलाते: MCP क्लाइंट इसे चाइल्ड प्रोसेस के रूप में शुरू करता है और इससे संवाद करता है।

### रन मोड

| मोड | शुरू करना | एजेंट क्या चलाता है |
|---|---|---|
| **हेडलेस** | `camcraft-cli mcp` | सर्वर द्वारा मेमरी में रखा गया एक डॉक्यूमेंट। कोई विंडो नहीं। |
| **खुले ऐप से अटैच्ड** | ऐप को `camcraft-ui --mcp-port <port>` के साथ शुरू करें (या `CAMCRAFT_MCP_PORT` सेट करें), फिर क्लाइंट `camcraft-cli mcp --connect 127.0.0.1:<port>` चलाता है | खुली विंडो का डॉक्यूमेंट, लाइव: आप एजेंट को काम करते देखते हैं, और उसके स्टेप विंडो के अनडू इतिहास में दर्ज होते हैं। |

जब तक आप न कहें, अटैच्ड मोड बंद रहता है। ऐप केवल लूपबैक पते (127.0.0.1) पर सुनता है, एक समय में एक क्लाइंट को सेवा देता है, और डिफ़ॉल्ट रूप से 300 सेकंड तक कोई पूरी लाइन न भेजने वाले क्लाइंट को डिस्कनेक्ट कर देता है। यदि कोई दूसरा क्लाइंट कनेक्ट होने की प्रतीक्षा कर रहा हो, तो सक्रिय `--mcp-port` सेशन भी 30 मिनट के बाद (या `--mcp-idle-timeout` इससे लंबा हो तो उसके बाद) जगह छोड़ देता है। कतार में लगा वह क्लाइंट, जिसने साफ़ तरीके से बंद होने से पहले कोई संदेश भेजा था, अब भी प्रतीक्षारत गिना जाता है, क्योंकि TCP साफ़ क्लोज़ और उत्तर की प्रतीक्षा करने वाले write-side half-close में अंतर नहीं कर सकता। पोर्ट `0` कोई खाली पोर्ट चुनता है।

लंबी आइडल अवधि के लिए `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` सेट करें। `CAMCRAFT_MCP_IDLE_TIMEOUT` भी यही मान देता है; दोनों होने पर विकल्प को प्राथमिकता मिलती है। ऐसे गैर-ऋणात्मक पूर्ण सेकंड इस्तेमाल करें जो 64-bit unsigned integer में फिट हों। `0` आइडल समय-समाप्ति को बंद करता है, UI लिंक पर प्रमाणीकरण के बाद भी, और 30 मिनट पर सेशन का जगह छोड़ना भी बंद करता है। खाली एनवायरनमेंट वेरिएबल होने पर डिफ़ॉल्ट इस्तेमाल होता है। अमान्य मान होने पर स्टार्टअप नाम वाली त्रुटि के साथ रुक जाता है। UI लिंक पर अब भी पाँच सेकंड के भीतर एक मान्य hello आवश्यक है। लाइन सीमाएँ, एक-क्लाइंट स्वामित्व और शटडाउन पहले जैसे ही हैं। यह विकल्प ऐप पर सेट करें, stdio ब्रिज पर नहीं। जब ऐप कनेक्शन बंद करता है, तो ब्रिज अपने-आप दोबारा कनेक्ट नहीं होता।

<a id="setting-up-an-mcp-client"></a>

### MCP क्लाइंट सेट करना

अपने क्लाइंट में **लोकल stdio** सर्वर इस्तेमाल करें। क्लाइंट `camcraft-cli` शुरू करता है; ऐप का TCP पता HTTP या SSE URL के रूप में न डालें। अटैच्ड मोड में भी CLI stdio ब्रिज के रूप में इस्तेमाल होता है।

ये निर्देश v0.26.0 के बाद के CamCraft सोर्स और लिंक किए गए क्लाइंट दस्तावेज़ों से मिलाकर जाँचे गए हैं। क्लाइंट के मेनू बदल सकते हैं।

#### इंस्टॉल की गई executable खोजें

पूरा पथ इस्तेमाल करें, ऐसा केवल कमांड नाम नहीं जो क्लाइंट के PATH पर निर्भर हो। पूरी इंस्टॉलेशन को उसके assets सहित बनाए रखें।

| OS और इंस्टॉलेशन | CLI पथ | अटैच्ड मोड के लिए ऐप पथ |
|---|---|---|
| macOS, ऐप `/Applications` में ले जाया गया | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows इंस्टॉलर, डिफ़ॉल्ट प्रति-उपयोगकर्ता फ़ोल्डर | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows पोर्टेबल zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB या RPM | `/usr/lib/camcraft/camcraft-cli` (`/usr/bin/camcraft-cli` रैपर से भी उपलब्ध) | `/usr/lib/camcraft/camcraft-ui` (`/usr/bin/camcraft` रैपर से भी उपलब्ध) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS पर ऐप का स्थान अलग होने से पथ का शुरुआती भाग बदल जाता है। Windows इंस्टॉलर डिफ़ॉल्ट रूप से प्रति-उपयोगकर्ता इंस्टॉल करता है। इसका **all users** मोड इसके बजाय `%ProgramFiles%\camcraft` सुझाता है। दोनों में से कोई भी फ़ोल्डर बदला जा सकता है। शॉर्टकट के target में दिया गया वास्तविक फ़ोल्डर इस्तेमाल करें। क्लाइंट एंट्री में डालने से पहले `%LOCALAPPDATA%` या `%ProgramFiles%` को पूरे पथ में विस्तारित करें; तालिका के ये संक्षिप्त रूप पोर्टेबल क्लाइंट वेरिएबल नहीं हैं। पोर्टेबल आर्काइव को कहीं भी एक्सट्रैक्ट किया जा सकता है। AppImage, Flatpak या Snap के लिए उस पैकेज का लॉन्च तरीका इस्तेमाल करें; यह न मानें कि उसकी आंतरिक executable का पथ tarball वाला पथ है।

Windows और Linux फ़ोल्डरों में executable के साथ `assets/posts` और `assets/machines` होने चाहिए। macOS बंडल इन्हें `Contents/Resources/assets` के अंतर्गत रखता है। इंस्टॉल की गई executable के सिम्बॉलिक लिंक v0.25.0 से समर्थित हैं। केवल बाइनरी की **कॉपी** इंस्टॉलेशन नहीं है: वह इन assets को नहीं खोज सकती। इसे इसके फ़ोल्डर से बाहर न ले जाएँ।

नीचे के उदाहरण macOS पथ का उपयोग करते हैं। इस्तेमाल से पहले इसे अपने इंस्टॉल किए गए पथ से बदलें। JSON में Windows बैकस्लैश को एस्केप करें, उदाहरण के लिए `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`। TOML में `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` जैसी literal string को दोहरे बैकस्लैश की ज़रूरत नहीं होती। JSON या TOML के command मान के अंदर शेल कोट न लगाएँ।

#### हेडलेस या अटैच्ड चुनें

| क्लाइंट | हेडलेस कॉन्फ़िगरेशन | अटैच्ड कॉन्फ़िगरेशन |
|---|---|---|
| Claude Code | अंतिम आर्ग्युमेंट `mcp` के साथ `claude mcp add`, नीचे दिखाया गया है | वही कमांड, `mcp --connect 127.0.0.1:7777` के साथ |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | वही एंट्री, `args: ["mcp", "--connect", "127.0.0.1:7777"]` के साथ |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | वही टेबल, `args = ["mcp", "--connect", "127.0.0.1:7777"]` के साथ |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | वही एंट्री, `args: ["mcp", "--connect", "127.0.0.1:7777"]` के साथ |

**अटैच्ड** मोड के लिए पहले इंस्टॉल किया गया ऐप शुरू करें। macOS Terminal में:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linux पर, इंस्टॉल किए गए ऐप का पूरा पाथ इसी तरह कोट में लिखें। Windows PowerShell में कॉल ऑपरेटर और अपना वास्तविक पाथ इस्तेमाल करें, उदाहरण के लिए:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

इस ऐप को खुला रखें। क्लाइंट कॉन्फ़िगरेशन में वही पोर्ट इस्तेमाल करें। अटैच किए गए दूसरे क्लाइंट डिस्कनेक्ट करें: ऐप एक समय में एक ही क्लाइंट को सेवा देता है। पोर्ट `0` के लिए, ऐप के लॉग से चुना गया पोर्ट पढ़ें और नीचे `7777` की जगह उसे लिखें। हेडलेस मोड को ऐप की ज़रूरत नहीं होती और वह खुली विंडो के डॉक्यूमेंट या अनडू हिस्ट्री को साझा नहीं करता। हर हेडलेस प्रोसेस अपना डॉक्यूमेंट मेमोरी में रखती है। यदि प्रोसेस के बंद होने के बाद भी बाद के संपादन रखने हैं, तो प्रोजेक्ट को स्पष्ट रूप से सेव करें।

#### Claude Code

अपने शेल में इनमें से **एक** कमांड चलाएँ। `--` से पहले के विकल्प Claude Code के हैं; उसके बाद के कमांड और आर्ग्युमेंट CamCraft के हैं। यूज़र स्कोप एंट्री को `~/.claude.json` में रखता है, जो सभी प्रोजेक्ट पर लागू होती है।

हेडलेस:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

अटैच्ड:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windows पर, यही कमांड कोट में लिखे Windows एक्ज़ीक्यूटेबल पाथ के साथ इस्तेमाल करें। उस पाथ के आगे `&` न लगाएँ: उसे Claude Code लॉन्च करता है, PowerShell नहीं। मोड बदलने के लिए, पुरानी एंट्री को `claude mcp remove --scope user camcraft` से हटाएँ, फिर दूसरा रूप जोड़ें। नया Claude Code सेशन शुरू करें। कनेक्शन की स्थिति और टूल अनुमतियाँ देखने के लिए `claude mcp get camcraft` या `/mcp` इस्तेमाल करें। [Claude Code MCP संदर्भ](https://code.claude.com/docs/en/mcp) देखें।

#### Claude Desktop

**Settings > Developer > Edit Config** खोलें। `camcraft` एंट्री को मौजूदा `mcpServers` ऑब्जेक्ट में मिलाएँ; अपने दूसरे सर्वर बनाए रखें।

| OS | कॉन्फ़िगरेशन फ़ाइल |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

हेडलेस:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

अटैच्ड, ऐप लिसनर शुरू करने के बाद:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

सेव करें, Claude Desktop को पूरी तरह बंद करें, फिर उसे दोबारा खोलें। CamCraft के टूल के लिए **Connectors** देखें। CamCraft को खुद किसी Node.js या `npx` रैपर की ज़रूरत नहीं होती। आधिकारिक [लोकल-सर्वर सेटअप गाइड](https://modelcontextprotocol.io/docs/develop/connect-local-servers) देखें।

#### Codex

**एक** टेबल को `~/.codex/config.toml` (या अपने कस्टम `CODEX_HOME` के अंदर के कॉन्फ़िगरेशन) में मिलाएँ। एक ही टेबल को दो बार घोषित न करें। किसी विश्वसनीय (trusted) प्रोजेक्ट की `.codex/config.toml` में भी यह एंट्री रखी जा सकती है।

हेडलेस:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

अटैच्ड:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

नया Codex सेशन शुरू करें। `codex mcp list` रजिस्टर किए गए सर्वर दिखाता है; उपलब्ध टूल देखने के लिए टर्मिनल क्लाइंट में `/mcp` इस्तेमाल करें। [Codex MCP संदर्भ](https://developers.openai.com/codex/mcp) देखें।

#### Cursor

प्रोजेक्ट में `.cursor/mcp.json` इस्तेमाल करें, या इस कंप्यूटर के सभी प्रोजेक्ट के लिए `~/.cursor/mcp.json` इस्तेमाल करें। सर्वर को मौजूदा ऑब्जेक्ट में मिलाएँ। ये लोकल एडिटर/CLI सेटिंग हैं, होस्टेड Cloud Agent सेटअप नहीं।

हेडलेस:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

अटैच्ड:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

फ़ाइल सेव करें। Cursor की MCP सेटिंग में सर्वर को देखें, उसे सक्षम करें और ज़रूरत हो तो दोबारा कनेक्ट करें। पहली जाँच के दौरान टूल अनुमोदन (approval) चालू रखें। [Cursor MCP संदर्भ](https://cursor.com/docs/context/mcp) देखें।

<a id="connection-diagnostics"></a>

#### कनेक्शन डायग्नोस्टिक्स

| लक्षण | जाँच और कार्रवाई |
|---|---|
| एक्ज़ीक्यूटेबल नहीं मिला, `ENOENT`, या प्रोसेस शुरू नहीं होती | क्लाइंट के एनवायरनमेंट से पूरा पाथ जाँचें। स्पेस को एक ही कमांड स्ट्रिंग के अंदर रखें। Windows पर `camcraft-cli.exe` इस्तेमाल करें। टर्मिनल का PATH डेस्कटॉप क्लाइंट के PATH से अलग हो सकता है। |
| `no posts folder found` या `no machines folder found` | पूरा पैकेज बहाल करें। उसका इंस्टॉल किया गया एक्ज़ीक्यूटेबल या सिम्बॉलिक लिंक इस्तेमाल करें, कॉपी की गई बाइनरी नहीं। केवल टूल सूची का सफलतापूर्वक मिलना यह साबित नहीं करता कि पोस्ट एसेट मौजूद हैं। |
| `camcraft-cli: mcp --connect ...` कनेक्शन अस्वीकार (connection refused) होने की सूचना देता है | पहले ऐप को `--mcp-port 7777` के साथ शुरू करें। पोर्ट का मिलान करें। HTTP/SSE कॉन्फ़िगर न करें। |
| अटैच्ड क्लाइंट इंतज़ार करता रहता है या डिस्कनेक्ट हो जाता है | दूसरे क्लाइंट को डिस्कनेक्ट करें। पाँच मिनट के निष्क्रियता टाइमआउट के बाद दोबारा कनेक्ट करें। ऐप लॉग और क्लाइंट का MCP लॉग जाँचें। |
| कॉन्फ़िगरेशन बदलने के बाद कोई टूल नहीं दिखता | JSON/TOML सिंटैक्स जाँचें, क्लाइंट को रीस्टार्ट या दोबारा कनेक्ट करें, और उसमें सर्वर की स्थिति और अनुमतियाँ देखें। |
| कोई टूल किसी फ़ाइल पाथ को अस्वीकार करता है | संदेश में बताया गया कारण पढ़ें। सर्वर चलाने वाले कंप्यूटर का एब्सोल्यूट पाथ इस्तेमाल करें। एक्सेस और टूल की पाबंदियाँ जाँचें। लाइव `open_project` और `new_document` खुले डॉक्यूमेंट को बदलकर उसकी जगह दूसरा रखने से इनकार करते हैं; ऐप में File > Open या File > New इस्तेमाल करें। कोई टेस्ट पास कराने के लिए किसी अस्वीकृति को कमज़ोर न करें। |

## एजेंट क्या कर सकता है

सामान्य क्रम है `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`। क्लाइंट के पहले संदेश के जवाब में सर्वर यही बताता है, और `get_job` किसी भी समय पूरा डॉक्यूमेंट लौटाता है। मौजूदा, आधिकारिक टूल सूची वही है जो क्लाइंट की `tools/list` कॉल लौटाती है; नीचे के समूह मौजूदा `main` में मौजूद टूल हैं।

| क्षेत्र | टूल |
|---|---|
| डॉक्यूमेंट और हिस्ट्री | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| सहायता | `list_tips` |
| मॉडल, मॉडल समूह और साझा ज्योमेट्री | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF और SVG प्रोफ़ाइल | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| एनग्रेविंग टेक्स्ट | `insert_text` |
| क्विक ऑपरेशन (डाइमेंशन से आकृतियाँ) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| आउटलाइन-फ़ॉन्ट टेक्स्ट (बंद आकृतियाँ) | `insert_outline_text` |
| सेटअप और वर्क ऑफ़सेट | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| फिक्सचर और वर्कहोल्डिंग | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| टूल और टूल होल्डर | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| मटीरियल और कटिंग डेटा | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| सेटअप शीट | `export_setup_sheet_pdf` |
| सिम जॉब | `export_sim_job` |
| टूल बॉडी और नंबर | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| टूल कंपोनेंट और असेंबली | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| ऑपरेशन | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| पैटर्न फ़ोल्डर | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| संख्याओं से होल पैटर्न (बिना मॉडल) | `add_hole_pattern` |
| शीट नेस्टिंग (स्टेटलेस लेआउट) | `nest_sheet` |
| चुने गए एक होल को होल सूची में जोड़ना या उससे हटाना | `add_picked_hole`, `remove_picked_hole` |
| चुने गए एक सपाट फ़ेस से किसी प्लेनर ऑपरेशन का झुका हुआ समतल (3+2) | `set_tilt_from_face` |
| ज्योमेट्री चुनना | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| जनरेट, वेरिफ़ाई, पोस्ट | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie नॉमिनल निरीक्षण | `create_agie_inspection`, `export_agie_inspection` |
| प्रोब माप का इम्पोर्ट | `import_probe_results` |

डॉक्यूमेंट टैब वाले टूल केवल अटैच की गई लाइव विंडो में काम करते हैं। `list_documents` स्थिर ID लौटाता है और सक्रिय टैब की पहचान बताता है। जब कोई पोस्ट चल रहा हो या रुक रहा हो, तब `activate_document` और `close_document` इनकार कर देते हैं। बाकी MCP टूल सक्रिय टैब पर काम करते हैं; GUI में टैब बदलने की सूचना एजेंट को नहीं दी जाती। रोका हुआ (parked) काम तब तक इंतज़ार करता है जब तक उसका टैब फिर से सक्रिय न हो।

साझा ज्योमेट्री एक नाम वाली पिक सूची है, जिसे आगे चलकर ऑपरेशन साझा कर सकेंगे; अभी ऑपरेशन इससे लिंक नहीं हो सकते। `create_shared_geometry` `picks` (पार्ट मॉडल या DXF प्रोफ़ाइल पर `list_features` की ID; हूबहू दोहराव हटा दिए जाते हैं) और एक वैकल्पिक लेबल लेता है, और ज्योमेट्री को एक स्थिर `GeometryN` कुंजी देता है। नाम बदलने और हटाने वाले टूल कुंजी या लेबल लेते हैं। नाम बदलने पर कुंजी और पिक बने रहते हैं; हटाने से कोई मॉडल नहीं बदलता, और अनडू उसके पिक वापस लाता है। हर बदलाव एक अनडू स्टेप होता है, और गलत पिक, खाली या पहले से इस्तेमाल हो रहा लेबल, या अज्ञात नाम होने पर अनुरोध अस्वीकार कर दिया जाता है, संदेश में उस चीज़ का नाम बताया जाता है और कोई बदलाव नहीं होता। `list_shared_geometries` केवल पढ़ने के लिए है। साझा ज्योमेट्री प्रोजेक्ट फ़ाइल में सेव होती हैं; जिस प्रोजेक्ट में कोई साझा ज्योमेट्री हो, उसे पुराने बिल्ड में नहीं खोला जा सकता।

`list_tips` Help के टिप्स को डेटा के रूप में लौटाता है। यह केवल पढ़ने के लिए है और न डॉक्यूमेंट को बदलता है, न अनडू हिस्ट्री को। यही चार टिप्स विंडो में **Help > Tips** में हैं, और स्टार्ट पेज सामान्य क्रियाओं के नीचे एक टिप दिखा सकता है। जब कोई जनरेशन, इम्पोर्ट, AI का काम या स्टॉक की पूर्व-गणना चल रही हो, तब स्टार्ट-पेज टिप छिपी रहती है। **Don't show again** हर यूज़र की अपनी प्राथमिकताओं में सहेजा जाता है, और **Help > Tips** उपलब्ध रहता है तथा स्टार्ट-पेज टिप को वापस ला सकता है। **Show me** किसी टिप का गाइड पेज खोलता है।

`finish_setup_guide` एक ही कॉल में नया सेटअप बनाता है। इसका वैकल्पिक `builtin` या `path` सेटअप को उसकी अपनी मशीन देता है, और इसका वैकल्पिक `post` (`list_posts` से किसी बिल्ट-इन पोस्ट का नाम) उसे उसका अपना पोस्ट प्रोसेसर देता है; `post` न देने पर डॉक्यूमेंट का पोस्ट लागू होता है। पोस्ट सेट करने वाली कॉल पहले पूछती है, जैसा पोस्ट के किसी भी बदलाव पर होता है।

`list_operation_types` हर प्रकार के ऑपरेशन के पैरामीटर, उनके टाइप और डिफ़ॉल्ट लौटाता है; `list_tool_catalog` और `list_holder_library` वे बिल्ट-इन टूल और टूल होल्डर लौटाते हैं जिन्हें एजेंट जोड़ सकता है। `list_tool_catalog` एक फ़िल्टर लेता है: `kind` (उदाहरण के लिए `"drill"`), mm में `min_diameter` / `max_diameter` की रेंज, `query` (नाम में टेक्स्ट) और छोटी पंक्तियों के लिए `compact: true`। पूरा कैटलॉग AI चैट पैनल की जवाब-सीमा के लिए बहुत लंबा है।

`import_model` पहली बार इम्पोर्ट करने पर और अपडेट पर `source` के साथ जवाब देता है, यानी उस फ़ाइल का `path` और `sha256` जिससे मॉडल लिंक है। यह SolidCraft की `.sc` और `.solidcraft` फ़ाइलें स्वीकार करता है। अपडेट `changes` भी देता है, मॉडल के ऑपरेशन को पुराना (stale) कर देता है, और न जनरेट करता है, न पोस्ट। `set_model_link` उस मुख्य टूल सेट का हिस्सा है जिसे AI Chat पैनल लोकल मॉडल को भेजता है।

`turn_part` सेटअप के पार्ट को वैसे ही घुमाता है जैसे Setups पेज की टर्न पंक्तियाँ घुमाती हैं। `deg` X, Y और Z के इर्द-गिर्द तीन कोण हैं: पार्ट मॉडल की गई स्थिति से गिने गए उन कोणों **तक** घूमते हैं, या `by: true` के साथ, अपनी अभी की स्थिति से उन कोणों **जितना** और घूमते हैं। `pivot` पार्ट के उस बिंदु को WCS ओरिजिन पर बनाए रखता है (`wcs_origin`, डिफ़ॉल्ट) या पार्ट की सीमाओं (bounds) के केंद्र को उसकी जगह पर रखता है (`part_centre`)। `setup` सेटअप का नाम बताता है; इसके बिना सक्रिय सेटअप इस्तेमाल होता है। एक कॉल एक अनडू स्टेप होती है। अज्ञात सेटअप, तीन संख्याओं से अलग `deg`, कोई और पिवट, बिना पार्ट वाला सेटअप, और ऐसा घुमाव जिससे कुछ न बदले, इन सबमें कॉल अस्वीकार होती है और संदेश में समस्या वाली चीज़ का नाम बताया जाता है।

`add_operation` और `edit_operation` `rest.source` को `list_operation_types` में दिए गए दोनों में से किसी भी शब्द, `entered_tool` या `previous_operations`, के साथ लेते हैं। जो कुंजी rest समूह में नहीं है, जैसे `rest.previous_tool`, वह अब भी अस्वीकार होती है और संदेश में उसका नाम बताया जाता है।

`Drill` ऑपरेशन में, `top_z` ड्रिलिंग साइकिल का R समतल है (जहाँ रैपिड मूव रुकती है और फ़ीड मूव शुरू होती है, होल का मुँह नहीं)। नया `Drill` `top_z` को डिफ़ॉल्ट रूप से मॉडल के टॉप से 2 mm ऊपर रखता है (या `add_hole_pattern` के लिए स्टॉक के टॉप से 2 mm ऊपर)। `top_z` को होल के टॉप पर सेट करने पर भी जनरेट और पोस्ट होता है, और साथ में `R plane on hole top:` नोट आता है।

`Contour` ऑपरेशन के लिए, `add_operation` और `edit_operation` वैकल्पिक `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, डिफ़ॉल्ट `0.25`, `1`, `0`) और `finish_feed` (धनात्मक mm/min) लेते हैं। `"finish": {}` देने पर यह क्रम अपने डिफ़ॉल्ट मानों के साथ चालू होता है, `"finish": null` इसे हटाता है, `"finish_feed": null` फ़ीड ओवरराइड को हटा देता है ताकि फ़िनिशिंग और स्प्रिंग पास `feed` को अपनाएँ, और इनमें से कोई कुंजी न देने पर उसका मौजूदा मान बना रहता है।

`add_accessory` सॉफ्ट जॉ के लिए `preset` लेता है, जो जॉ के नौ मानक (बाज़ार में तैयार मिलने वाले) साइज़ में से एक होता है ([वर्कहोल्डिंग](@/guide/set-up/workholding.md) देखें)। `add_accessory` और `set_accessory` सॉफ्ट जॉ के लिए `bolt_centres`, `screw` और `material` लेते हैं; `null` बोल्ट सेंटर या स्क्रू को हटा देता है। अज्ञात प्रीसेट, किसी दूसरे प्रकार की एक्सेसरी पर `preset` और अज्ञात मटीरियल अस्वीकार किए जाते हैं और संदेश में उनका नाम बताया जाता है।

### टूल संदर्भ और लोकल-मॉडल प्रॉम्प्ट

`camcraft-cli mcp reference` हर टूल की एक Markdown तालिका प्रिंट करता है, उसके आर्ग्युमेंट और पूरे विवरण के साथ। यह वही तालिका पढ़ता है जो `tools/list` पढ़ता है, इसलिए यह कभी पुरानी नहीं पड़ती। `camcraft-cli mcp prompt` लोकल मॉडल के लिए एक संक्षिप्त प्रॉम्प्ट प्रिंट करता है (उदाहरण के लिए Ollama, LM Studio या `llama-server` के ज़रिए): पहले काम करने के नियम, फिर हर टूल के लिए एक पंक्ति। AI Chat पैनल का Local Prompt-JSON प्रीसेट यही नियम भेजता है।

### अलाइनमेंट और ओरिजिन

`align_part_cylinder`, `list_features` से मिला सिलिंडर-दीवार का एक `pick` लेता है। `target: "x"`, `"y"` या `"z"` चुनें (डिफ़ॉल्ट Z)। वैकल्पिक `flip` अक्ष को उलट देता है; `angle_deg` अलाइन किए गए पार्ट को उसके चारों ओर घुमाता है। इससे पार्ट का अलाइनमेंट बदलता है, WCS नहीं।

`place_setup_origin` WCS का रोटेशन बनाए रखता है। `source` को `model_box` या `stock_box` पर सेट करें, साथ में `point: "corner"` या `"centre"` दें। ओरिजिन को किसी फ़ीचर पर रखने के लिए वर्टेक्स `pick` के साथ `source: "vertex"` का उपयोग करें। दोनों टूल नाम से बताया गया `setup` स्वीकार करते हैं; न देने पर सक्रिय सेटअप का उपयोग होता है। हर बदलाव एक अनडू स्टेप है।

### पोस्ट विकल्प

`get_post_options {}` डॉक्यूमेंट के विकल्प पढ़ता है। किसी नाम वाले सेटअप के लागू विकल्प और `follows_document` की स्थिति पढ़ने के लिए `setup` दें। `set_post_options` में भी लक्ष्य इसी तरह स्पष्ट रूप से तय होता है: `setup` न देने पर डॉक्यूमेंट बदलता है, तब भी जब कोई दूसरा सेटअप सक्रिय हो। जो फ़ील्ड नहीं दिए जाते, उनके मौजूदा मान बने रहते हैं।

उदाहरण के लिए, `set_post_options {"setup":"Finish","per_op":true}` Finish को उसके अपने विकल्प देता है। `set_post_options {"setup":"Finish","follow":true}` उसे फिर से डॉक्यूमेंट के विकल्पों का अनुसरण करने पर लौटा देता है। `follow: true` को विकल्प फ़ील्ड के साथ न मिलाएँ। विकल्पों में `skip_stops`, `per_op`, `threading` (`g32` या `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` और `explain` शामिल हैं। स्वीकार किए जाने वाले मानों के लिए `tools/list` पढ़ें।

`detect_holes` जिन होल के लिए ऑपरेशन नहीं बनाता, उन्हें अपने `skipped` फ़ील्ड में बताता है: यह मानने से पहले कि हर होल का ऑपरेशन बन गया है, इसे पढ़ें। अस्वीकार हुए बोरिंग ऑपरेशन को चुपचाप Drill से नहीं बदला जाता। `model` के साथ, हर होल का एक `floor` होता है: `through`, `confirmed` या `unresolved` (हवा में, यानी खाली जगह में निकास, तल नहीं)।

### बाहरी NC सिमुलेशन

`simulate_gcode` लोकल stdio पर हेडलेस MCP के ज़रिए उपलब्ध है। सर्वर की वर्किंग डायरेक्टरी के अंदर की एक भरोसेमंद लोकल UTF-8 सामान्य फ़ाइल दें। पाथ की जाँच भरोसेमंद इनपुट के लिए एक परिपाटी भर है। जाँच और फ़ाइल खोलने के बीच डायरेक्टरी एंट्री बदल सकती है। फ़ाइलें 16 MiB तक और पार्सर 100,000 मूव के बजट तक सीमित है। कैन्ड साइकल, चलने से पहले, अपने अनुमानित विस्तार के हिसाब से गिने जाते हैं। `path` और पहली गति के वर्क फ़्रेम में वास्तविक `initial_position_mm` को `[X, Y, Z]` के रूप में दें। प्रोग्राम के टूल नंबर को डॉक्यूमेंट के टूल से जोड़ने के लिए `tool_map` का उपयोग करें, उदाहरण के लिए `{"7":"EM-0400-2FL"}`। बाकी T नंबर डॉक्यूमेंट के टूल नंबरों का उपयोग करते हैं। नाम वाला सेटअप चुनने के लिए `setup` दें, या सक्रिय सेटअप का उपयोग करने के लिए इसे छोड़ दें। `dialect` का डिफ़ॉल्ट `rs274` है। समर्थित मिलिंग ISO G-code डायलेक्ट के लिए `tools/list` देखें। PICOMAX Klartext इस टूल के दायरे से बाहर है।

जवाब में सेक्शन और मूव की संख्या, सैंपल किया गया स्टॉक और, जब सेटअप में कोई टारगेट हो, तो विचलन शामिल होता है। निष्कर्षों के साथ, उपलब्ध होने पर, सोर्स लाइन नंबर होते हैं। पूरे प्रोग्राम से जुड़ी समस्याएँ और नोट उन जाँचों के बारे में बताते हैं जिनकी कोई सोर्स लाइन नहीं है या जो की नहीं जा सकीं। फिक्सचर को `verify` की तरह उनकी बंद मेश से परखा जाता है, इसलिए टूल वाइस के बीच की खाली जगह से गुज़र सकता है। बिना बंद मेश वाले फिक्सचर को उसके बाउंडिंग बॉक्स से परखा जाता है। रिपोर्ट डॉक्यूमेंट और उसके जनरेट किए गए ऑपरेशनों में कोई बदलाव नहीं करती।

### पोस्ट स्क्रिप्ट

`list_posts {}` बिल्ट-इन पोस्ट और उपयोगकर्ता की `.cps` फ़ाइलें सूचीबद्ध करता है। हर पंक्ति में समर्थित मशीन प्रकार, प्रोग्राम की इकाइयाँ, फ़ाइल एक्सटेंशन और घोषित विकल्प होते हैं। `select_post {"post":"Haas"}` एक अनडू स्टेप में डॉक्यूमेंट का पोस्ट चुनता है। कस्टम स्क्रिप्ट के लिए `.cps` पाथ दें या डिफ़ॉल्ट के लिए `null` दें।

`preview_post` कोई स्क्रिप्ट चलाता है और फ़ाइल लिखे बिना प्रोग्राम टेक्स्ट लौटाता है। `source` या `path` दें, और एक `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`) दें। डॉक्यूमेंट के ऑपरेशन और उन पर माउंट की गई मशीनें इस्तेमाल करने के लिए `sample` छोड़ दें। `machine` केवल सैंपल के लिए दें। स्क्रिप्ट में त्रुटि होने पर `ok: false` और त्रुटि वाली लाइन लौटती है, जिसकी गिनती एक से शुरू होती है। `findings` चेतावनियाँ `verify` की फ़ाइंडिंग के रूप में देता है।

जब प्रोग्राम गेट या कोई चेतावनी `post` या `preview_post` को अस्वीकार करती है, तो उत्तर अपना टेक्स्ट बनाए रखता है और संरचित सामग्री जोड़ता है: `reason` (वही टेक्स्ट) और `findings`, `verify` की फ़ाइंडिंग के रूप में। लिखा गया `post` अपनी चेतावनियाँ `findings` में सूचीबद्ध करता है।

`save_post_script {"file":"my-post","source":"..."}` फ़ाइल को `CAMCRAFT_POSTS` के अंतर्गत, या उपयोगकर्ता डेटा फ़ोल्डर में `camcraft/posts` के अंतर्गत सेव करता है। सादा फ़ाइल नाम दें। मौजूदा फ़ाइल को बदलने के लिए `"overwrite": true` का उपयोग करें। चालू ऐप पोस्ट को सेव करने या चुनने से पहले पूछता है। सेव करना सक्षम करने के लिए हेडलेस सर्वर (`camcraft-cli mcp`) को `--allow-post-save` के साथ शुरू करें।

`get_readback {}` फ़ाइल लिखे बिना डॉक्यूमेंट का माउंट किया हुआ पोस्ट चलाता है। यह समर्थित फ़्रेम में बिल्ट-इन Heidenhain Klartext पोस्ट के एक प्रोग्राम की जाँच कर सकता है। सलाहकारी रिपोर्ट में `verdict`, `blocks_post`, `findings` और छोड़े गए निष्कर्षों की संख्या (`more`) होती है। हर निष्कर्ष में एक नियम, गंभीरता, प्रोग्राम लाइन या `null`, और संदेश होता है। असमर्थित आउटपुट के लिए निर्णय `not-checked` होता है और रिपोर्ट कारण बताती है। यदि पोस्ट प्रोग्राम को अस्वीकार करता है, तो टूल वही अस्वीकृति लौटाता है। `post` के जवाब में उसके लिखे प्रोग्राम की `readback` रिपोर्ट शामिल होती है, तब भी जब पोस्ट ओवरराइड का उपयोग किया गया हो।

<a id="agie-nominal-inspection"></a>

### Agie नॉमिनल निरीक्षण

Classic 2S टेम्पलेट को सक्रिय सेटअप पर माउंट करें। 10 mm के रेफ़रेंस बॉक्स के ऊपरी फलक पर एक DXF रखें और वर्क का Z ओरिजिन उसके ऊपरी फलक पर सेट करें। बंद चेन की पहचान के लिए `list_features` का उपयोग करें। उसका ID, ड्राइंग का नाम, ऑपरेशन का नाम, 0.25 mm का वायर टूल और 3 mm होल का केंद्र `create_agie_inspection` को दें। स्टार्ट के निर्देशांक मिलीमीटर में वर्ल्ड XY हैं। ऑपरेशन में कोई मशीनिंग कंडीशन नहीं होती, और इसे सेव करके दोबारा खोला जा सकता है।

सेव किए गए ऑपरेशन के नाम और एक नई डायरेक्टरी के साथ `export_agie_inspection` को कॉल करें। डायरेक्टरी नाम का आखिरी हिस्सा अपरकेस DOS फ़ाइल स्टेम देता है। CLI में इसका समकक्ष `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>` है। डेस्कटॉप पर बनाने का फ़ॉर्म **Setup → Post → Agie nominal inspection** के अंतर्गत है। **Export Agie inspection setup** का उपयोग करने के लिए सेव किया गया ऑपरेशन चुनें।

ISO ज्योमेट्री इंपोर्ट करें और स्क्रिप्ट इंपोर्ट के दौरान उसके SBR को SBL के साथ रखें। एक नया पीस बनाएँ और पुष्टि करें कि वर्किंग स्टेप शून्य हैं। नेटिव पीस की लंबाई और चौड़ाई शून्य होती है, क्योंकि भौतिक स्टॉक का XY अज्ञात है। कंटूर प्रोजेक्ट के वर्क डेटम (वर्क ज़ीरो) का उपयोग करता है। भौतिक स्टॉक का Z, और मशीन की सीमाएँ बताए बिना ट्रैवल, असत्यापित रहते हैं। वर्क, कंट्रोलर का लंबवत लीड वाला डिफ़ॉल्ट चुनता है। वर्क की पकड़, वास्तविक प्रवेश और निकास पाथ, और प्रभावी इरोज़न सेटिंग असत्यापित रहती हैं।

ऑफ़लाइन Classic 2S पर, वर्क की औपचारिक जाँच अपरिभाषित टेक्नोलॉजी (`Technologie: te definiëren`) बताती है। पूरे पीस की जाँच यह भी बताती है कि उसके डाइमेंशन बहुत छोटे हैं (`Dimensions X, Y, Z: Waarde te laag`), क्योंकि इंस्पेक्शन पीस अपनी अज्ञात लंबाई और चौड़ाई के लिए शून्य दर्ज करता है।

### सिम जॉब

`export_sim_job` एक सेटअप का सिम जॉब किसी नई या खाली `directory` में लिखता है; जब प्रोजेक्ट में एक से ज़्यादा सेटअप हों, तो `setup` देना ज़रूरी है। यह वही एक्सपोर्ट है जो [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job) करता है, जहाँ फ़ाइलें और अस्वीकृतियाँ सूचीबद्ध हैं। यह किसी डॉक्यूमेंट में बदलाव नहीं करता।

### टूल लाइब्रेरी और मशीन की टूल तालिकाएँ

`import_tool_library` और `export_tool_library` नेटिव `.camtools` फ़ाइलों के साथ-साथ Tormach PathPilot की `.csv` टूल तालिकाएँ और Hurco WinMax की `.TCM` लाइब्रेरी भी स्वीकार करते हैं। वैकल्पिक `format` (`"auto"`, `"camtools"`, `"pathpilot"` या `"hurco"`) और `units` (`"mm"` या `"inch"`; कंट्रोलर तालिकाओं के लिए डिफ़ॉल्ट डॉक्यूमेंट की इकाइयाँ हैं) दें। Hurco `.TCM` एक्सपोर्ट उस टूल को अस्वीकार करता है जिसका टूल होल्डर कोई गेज लंबाई नहीं बताता (ड्रॉ की गई प्रोफ़ाइल, इम्पोर्ट की गई बॉडी, घटक स्टैक): ऐसे टूल को `.camtools` में एक्सपोर्ट करें। फ़ील्ड मैपिंग और अस्वीकृतियों के लिए [टूल और टूल लाइब्रेरी](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) देखें।

### टूल कंपोनेंट और असेंबली

इंडेक्सेबल टूल को कंपोनेंट से बनाया जा सकता है: एक टूल होल्डर या अडैप्टर, इन्सर्ट सीट वाली कटर बॉडी, और एक इन्सर्ट। `list_tool_components` बिल्ट-इन कंपोनेंट, आपकी कंपोनेंट लाइब्रेरी और डॉक्यूमेंट के कंपोनेंट सूचीबद्ध करता है। `compatible_with` के साथ यह केवल वे कंपोनेंट रखता है जो दिए गए कंपोनेंट में फिट होते हैं, उदाहरण के लिए वे कटर बॉडी जिनमें कोई इन्सर्ट लगता है। `set_tool_assembly` डॉक्यूमेंट के कंपोनेंट को एक टूल पर एक के ऊपर एक जोड़ता है, और टूल का व्यास, कॉर्नर रेडियस और टूल होल्डर बॉडी इसी स्टैक से तय होते हैं। `get_tool_assembly` स्टैक को वापस पढ़ता है। `upsert_tool_component` किसी साझा कंपोनेंट को बदलता है, और उससे बना हर टूल उसी अनडू स्टेप में बदल जाता है। `set_tool_component_mesh` किसी कंपोनेंट को STEP, STL या OBJ फ़ाइल से उसकी बॉडी देता है, जिसे स्पिंडल या लेथ बॉडी की तरह उसके माउंटिंग फ़्रेम से रखा जाता है। `edit_user_holder` टूल होल्डर को उसके आकार (टेपर, क्लैम्प, बोरिंग होल, गेज लेंथ, नोज़ और सबसे बड़ा व्यास) से एक अनडू स्टेप में बदलता है, जैसे होल्डर फ़ॉर्म करता है। `sync_tool_component` किसी कंपोनेंट की लाइब्रेरी वाली कॉपी को डॉक्यूमेंट में लाता है। `save_library_component` और `delete_library_component` आपकी कंपोनेंट लाइब्रेरी फ़ाइल को बदलते हैं। ये फ़ाइल में किए गए बदलाव हैं और इनका अनडू नहीं होता। बिल्ट-इन कंपोनेंट केवल पढ़ने के लिए हैं।

### बैकग्राउंड में जनरेशन और रद्द करना

**Headless** मोड (`camcraft-cli mcp`) में, `generate` एक बैकग्राउंड वर्कर थ्रेड पर चलता है (बिना नाम वाले `generate {}` के लिए प्रोग्राम क्रम में एक बार में एक ऑपरेशन, और वे ऑपरेशन छोड़ दिए जाते हैं जो पहले से अद्यतन हैं या अपनी बारी से पहले हटा दिए गए)। अटैच्ड मोड (`--connect`) सिंक्रोनस ही रहता है।

कोई अस्वीकार हुआ ऑपरेशन बिना नाम वाले `generate` को नहीं रोकता: बाद का हर ऑपरेशन फिर भी जनरेट होता है, और हर जनरेशन ऐप की तरह एक असली, अनडू करने योग्य स्टेप होता है। इसके बाद कॉल एक त्रुटि के साथ जवाब देता है, जिसमें प्रोग्राम क्रम में हर अस्वीकार हुए ऑपरेशन का नाम एक-एक पंक्ति में होता है, और आखिरी पंक्ति `generated: A, B` में वे ऑपरेशन होते हैं जिन्हें इसने जनरेट किया। नाम वाला `generate` बताए गए ऑपरेशनों को दोबारा जनरेट करता है, उनकी स्थिति चाहे जो हो। स्क्रिप्ट में `cam.generate()` इसी तरह काम करता है। हर ऑपरेशन को, चाहे वह अद्यतन हो या नहीं, दोबारा बनाने के लिए [सब कुछ दोबारा जनरेट करें](@/guide/automate/mcp-regenerate-all.md) देखें।

जब हेडलेस `generate` वर्कर चल रहा हो:

- दूसरे कॉल सेशन थ्रेड पर तुरंत जवाब देते हैं, इसलिए JSON-RPC जवाब अनुरोधों के क्रम से अलग क्रम में आ सकते हैं (मिलान `id` से होता है)।
- `get_job` चालू डॉक्यूमेंट को तुरंत पढ़ता है और वर्कर के काम पूरा करके पाथ को डॉक्यूमेंट में डालने (`"ok"`) तक ऑपरेशन की मौजूदा स्थिति (`"never"` या `"stale"`) बताता है।
- `save_project` तुरंत जवाब देता है और डॉक्यूमेंट को उसकी मौजूदा हालत में, अभी तक डॉक्यूमेंट में न डाले गए टूलपाथ के बिना, लिखता है (रीड-ओनली और पुरानी पड़ चुकी फ़ाइल के `overwrite` वाले सामान्य नियम तब भी लागू होते हैं)।
- जब तक कोई वर्कर सक्रिय है, दूसरा `generate` अस्वीकार कर दिया जाता है, उस समय भी जब रद्द किया गया वर्कर अभी रुक ही रहा हो (`generate: another generate is running (<name>) - wait for its worker to finish`)।
- वर्कर के चलते समय `open_project` और `new_document` अस्वीकार कर दिए जाते हैं (`open_project: refused while generate runs (<name>) - wait for its worker to finish`)।
- लक्ष्य ऑपरेशन का वर्कर चलते समय उस ऑपरेशन को एडिट या undo करने की अनुमति है, लेकिन वर्कर के पूरा होने पर CamCraft जाँचता है कि ऑपरेशन और कैश किया हुआ पाथ अब भी उससे मेल खाते हैं जिसे स्टेज किया गया था; यदि वे बदल गए हों, तो परिणाम हटा दिया जाता है और `generate` एक त्रुटि के साथ उत्तर देता है (`generate: <name> - discarded: the operation changed while it generated - generate it again`)।
- लक्ष्य ऑपरेशन का वर्कर चलते समय उस ऑपरेशन को डिलीट करने से (`delete_operation`, उसे जोड़ने का `undo`, या नाम बदलना) generate रुक जाता है। जिस कॉल ने उसे हटाया, उसका उत्तर पहले आता है। फिर `generate` तुरंत एक त्रुटि के साथ उत्तर देता है (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), और कतार में लगे जिन ऑपरेशन को वह छोड़ देता है, उनके लिए `not generated: A, B` वाली एक पंक्ति भी देता है। वर्कर को नीचे बताए अनुसार रद्द किया जाता है और अपने अगले रद्दीकरण बिंदु पर पहुँचने पर वह अपना स्लॉट खाली कर देता है।
- `{ "requestId": <id> }` के साथ JSON-RPC नोटिफ़िकेशन `notifications/cancelled` भेजने से उससे मेल खाता हेडलेस `generate` रद्द हो जाता है: कतार में बचे ऑपरेशन हटा दिए जाते हैं, नोटिफ़िकेशन या रद्द की गई अनुरोध id के लिए कोई उत्तर नहीं भेजा जाता, और जो भी परिणाम अभी प्रक्रिया में हो, उसे दस्तावेज़ या undo इतिहास को छुए बिना छोड़ दिया जाता है। समर्थित जनरेटर जल्दी रुकने और वर्कर स्लॉट खाली करने के लिए सहयोगात्मक तरीके से रद्दीकरण की जाँच करते हैं: हर Z लेवल पर 3D Pocket लैडर और वॉटरलाइन रिंग, रास्टर परिवार (Parallel, Scallop, Blend और Swarf) अपनी अगली लाइन पर, Morph लॉफ़्ट अपने अगले लेवल पर, Pencil और Corner पास अपने अगले एज या रन पर, हर कट ऊँचाई पर वेरिफ़ायर की शैंक और टूल होल्डर जाँच, तथा जनरेशन जॉब की आरंभ और पोस्ट-रेस्ट सीमाएँ। रद्द किया गया जनरेटर कोई टूलपाथ नहीं लौटाता। अन्य पास स्लॉट छोड़ने से पहले अपना मौजूदा चरण पूरा करते हैं, इसलिए दूसरा `generate` कुछ समय तक अस्वीकार हो सकता है। स्टैंडर्ड इनपुट पर EOF मिलने पर, सर्वर बाहर निकलने से पहले ऐसे सक्रिय वर्कर के काम पूरा करने और अपना उत्तर लिखने की प्रतीक्षा करता है जिसे रद्द नहीं किया गया है।

### शीट नेस्टिंग

`nest_sheet` 2D पार्ट को आयताकार शीट पर बिछाता है और लेआउट को एक स्टेटलेस प्रस्ताव के रूप में लौटाता है: हर शीट के प्लेसमेंट, गिनतियाँ और उपयोग-दर, तथा न रखे जा सके पार्ट, सॉल्वर के बताए कारण के साथ। हर प्लेसमेंट में `tx`, `ty`, `angle_deg` और `mirrored` बताए जाते हैं। इन्हें इस क्रम में लागू करें: `mirrored` सेट होने पर X को मिरर करें (`x` से `-x`), फिर पार्ट निर्देशांकों के मूल बिंदु के चारों ओर `angle_deg` जितना वामावर्त घुमाएँ, फिर `tx` और `ty` जितना खिसकाएँ। यदि मिरर किए गए पार्ट का घुमाव कोण 90 या 270 डिग्री हो, तो अलग क्रम से अलग स्थिति मिलती है।

## उदाहरण सत्र

हर कॉल एक `tools/call` है; नीचे दिए गए उत्तर संक्षिप्त किए गए हैं।

1. `import_model { "path": "bracket.step" }` - मॉडल दस्तावेज़ में जोड़ा जाता है।
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - सक्रिय सेटअप के लिए स्टॉक। बॉक्स या सिलिंडर, सेटअप के बॉक्स या सिलिंडर स्टॉक की जगह बनाए रखता है (उदाहरण के लिए `fit_stock` के बाद); उसे रखने की जगह तय करने के लिए `origin` ([x, y, z], mm) दें। जिस सेटअप में अभी कोई स्टॉक नहीं है, या जिसका स्टॉक किसी मॉडल से बना है, उसमें यह मूल बिंदु से शुरू होता है। मॉडल से बना स्टॉक अपने मॉडल पर टिका रहता है और `origin` को अस्वीकार करता है।
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - टूल दस्तावेज़ में शामिल हो जाता है।
4. `list_operation_types {}`, फिर `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - उस प्रकार के डिफ़ॉल्ट मानों से बना एक ऑपरेशन। यह अभी जनरेट नहीं हुआ है।
5. `generate {}` - हर उस ऑपरेशन के टूलपाथ जो अद्यतन नहीं है।
6. `verify {}` - हर ऑपरेशन के निष्कर्ष और प्रोग्राम-स्तर का पोस्ट गेट; `"ok"` तभी true होता है जब पोस्ट लिखा जाता।
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - लिखी गई फ़ाइलों के नाम, या अस्वीकार करने के कारण।
8. `undo {}` - यदि परिणाम वैसा नहीं है जैसा आप चाहते थे, तो पिछला बदलाव वापस लेता है।

## AI Chat पैनल

विंडो में एक डॉक पेन है, जिससे आप ऐप छोड़े बिना किसी AI मॉडल से बात कर सकते हैं। इसे **View > Panels > AI Chat** से खोलें; यह Properties के बगल में खुलता है। यह वही MCP टूल कॉल करता है जो कोई बाहरी एजेंट करता है, इसलिए हर एडिट उन्हीं जाँचों वाला एक undo करने योग्य कमांड होता है।

पेन में ये सुविधाएँ हैं:

- **Provider** और **Model**। प्रोवाइडर हैं: Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON और Local Q&A (Read-Only)। **Choose model** प्रोवाइडर के मॉडलों की सूची दिखाता है। इसके नीचे की पंक्तियाँ बताती हैं कि प्रोवाइडर कहाँ चलता है और मॉडल क्या कर सकता है।
- **Offline only** कुछ भी भेजे जाने से पहले हर क्लाउड प्रीसेट को अस्वीकार करता है।
- **Attach selection** आपके मौजूदा चयन को प्रॉम्प्ट के साथ भेजता है। जब तक आप इस पर टिक न लगाएँ, यह बंद रहता है। **Attach screenshot** निष्क्रिय है: पेन बताता है कि व्यूपोर्ट का स्क्रीनशॉट लेना उपलब्ध नहीं है।
- एक **Prompt** बॉक्स, जिसके साथ **Send** और **Cancel** हैं। मॉडल जो भी टूल कॉल करता है, वह अपनी स्थिति के साथ एक कार्ड के रूप में दिखता है।
- टूल वाला मॉडल उनमें से अधिकतर को सीधे चलाता है, लेकिन ऐसे टूल के लिए पहले पूछता है जो पोस्ट करता है, कुछ डिलीट करता है (हर `delete_` टूल), दस्तावेज़ को बदलकर दूसरा रखता है, कोई फ़ाइल पढ़ता या लिखता है (`path` या `output` वाली कोई भी कॉल), या मशीन, पोस्ट, ट्रनियन, शीट जॉब, पार्ट-इन-स्पिंडल मोड या वर्कहोल्डिंग रेटिंग बदलता है। उदाहरण: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** और **load_machine**। बिना टूल वाला लोकल मॉडल, और **Local Prompt-JSON**, दस्तावेज़ बदलने वाले हर टूल से पहले पूछते हैं। **Local Q&A (Read-Only)** कोई टूल नहीं चलाता और एक बैनर दिखाता है। पूछने वाले प्रॉम्प्ट में **Confirmation required**, टूल और उसके आर्ग्युमेंट दिखते हैं, साथ में **Allow** और **Deny**। Deny मॉडल को बताता है कि उपयोगकर्ता ने मना कर दिया।
- **Undo Turn** एक चैट टर्न के सभी बदलाव एक क्लिक में वापस कर देता है। उसके बाद आपने हाथ से कोई एडिट कर दिया हो, तो यह निष्क्रिय हो जाता है और अस्वीकार करता है।

नेटिव डेस्कटॉप पेन क्लाउड प्रोवाइडर और लोकल Ollama से जुड़ता है। कुंजियाँ पहले एनवायरनमेंट वेरिएबल से ली जाती हैं, या पैनल में **Set API key...** के ज़रिए OS कीचेन से। पैनल के सभी लोकल प्रीसेट Ollama का उपयोग करते हैं, और पैनल में एंडपॉइंट का कोई फ़ील्ड नहीं है। प्रोवाइडर सेटअप, बाहरी क्लाइंट, मौजूदा सीमाओं और चार हल किए हुए CAM कार्यों के लिए [CamCraft के साथ AI का उपयोग करें](@/guide/automate/ai.md) देखें।

## Undo और redo

बदलाव करने वाला हर टूल एक undo चरण होता है, और `undo` / `redo` उसी इतिहास पर चलते हैं जिस पर Ctrl+Z / Ctrl+Y चलते हैं। अटैच मोड में यह खुली विंडो का इतिहास होता है, इसलिए आप एजेंट के किसी चरण को हाथ से undo कर सकते हैं, और एजेंट आपके चरण को undo कर सकता है।

## अस्वीकृतियाँ

जो टूल माँगा गया काम नहीं कर सकता, वह टूल के नाम और कारण वाली त्रुटि के साथ उत्तर देता है, उदाहरण के लिए `edit_operation: ...`, और दस्तावेज़ अपरिवर्तित रहता है। जिस आर्ग्युमेंट को टूल नहीं पहचानता, उसे अनदेखा करने के बजाय अस्वीकार किया जाता है, इसलिए टाइप की गलती कभी "done" जैसी नहीं पढ़ी जाती। वही कारण लागू होते हैं जो विंडो बताती है: [अस्वीकृति को पढ़ना](@/guide/reference/refusals.md) देखें। कोई अप्रत्याशित आंतरिक गड़बड़ी पकड़ ली जाती है और अस्वीकृति के रूप में बताई जाती है; इससे सत्र समाप्त नहीं होता।

आख़िरी बार खोली या सेव की गई फ़ाइल के ऊपर `save_project` तब अस्वीकार किया जाता है जब सत्र के उसे खोलने या सेव करने के बाद डिस्क पर वह फ़ाइल बदल गई हो। उदाहरण के लिए, उसे किसी दूसरी CamCraft विंडो, `git pull` या साझा फ़ोल्डर में किसी सहकर्मी ने लिखा हो। त्रुटि में फ़ाइल का नाम होता है। किसी अलग पाथ पर सेव करें, या फ़ाइल को बदलने के लिए `overwrite: true` के साथ टूल को दोबारा कॉल करें। विंडो में इसी स्थिति के लिए Save एक प्रॉम्प्ट दिखाता है।

कुछ एडिट अस्वीकृति के बजाय शीर्ष-स्तर के `warning` फ़ील्ड के साथ सफल होते हैं। **2D Pocket** के लिए, जब टूल के पास उस सटीक क्षेत्र के भीतर कोई स्थिति नहीं होती जिसे `generate` काटेगा (टूल त्रिज्या और `stock_to_leave` घटाने के बाद), तब `add_operation`, `edit_operation`, `set_tool` और `set_operation_area` में `"warning"` शामिल होता है, जो चेतावनी देता है कि `generate` उसे टूल से संकरा मानकर अस्वीकार कर देगा। इसके विपरीत, ऐसा **Slot** `edit_operation` जो `width`, `stock_to_leave` या `floor_radius` को इस तरह बदलता है कि टूल `width - 2 * stock_to_leave` से चौड़ा हो जाए, सीधे अस्वीकार कर दिया जाता है और दस्तावेज़ को अपरिवर्तित छोड़ता है।

## सुरक्षा

एजेंट पर वही नियम लागू होते हैं जो आप पर। `verify` बताता है कि कौन-सी चीज़ पोस्ट को रोकेगी, और `post` तब अपने कारणों के साथ अस्वीकार करता है जब कोई ऑपरेशन पुराना (stale) हो, किसी ऑपरेशन की अपनी जाँचों को कुछ असुरक्षित मिला हो, सिमुलेशन को गॉज मिले, या मशीन की कोई सीमा पार हो। एजेंट के पास इन जाँचों को छोड़ने का कोई तरीका नहीं है। पोस्ट किए गए प्रोग्राम को फिर भी सामान्य तरीके से परखा जाता है: मटीरियल काटने से पहले उसे G-code व्यूअर में ध्यान से देखें, और मशीन पर परखें (एयर कट, सिंगल ब्लॉक, फ़ीड ओवरराइड कम करके)। [पोस्ट करना](@/guide/check-and-post/posting.md) देखें।

<a id="first-check"></a>

## पहली जाँच

पहले क्लाइंट में CamCraft सर्वर की स्थिति और टूल सूची जाँचें। टूल की सूची लेने (`tools/list`) के लिए किसी मॉडल अनुरोध या सशुल्क प्रोवाइडर कॉल की ज़रूरत नहीं होती। यदि आप एजेंट प्रॉम्प्ट का उपयोग करते हैं, तो उसका प्रोवाइडर उस बातचीत का शुल्क ले सकता है:

> केवल CamCraft सर्वर का उपयोग करें। उसके टूल की सूची बनाएँ, फिर `{}` के साथ `list_operation_types` कॉल करें। उपलब्ध ऑपरेशन प्रकार बताएँ। कुछ भी इम्पोर्ट, संपादित, जनरेट, सेव या पोस्ट न करें।

सफलता का अर्थ है एक गैर-खाली टूल सूची और ऑपरेशन के प्रकारों, पैरामीटरों और डिफ़ॉल्ट मानों वाला परिणाम, केवल मॉडल का यह कहना नहीं कि वह जुड़ गया है। अटैच मोड में `get_job` भी कॉल करें और उसके सेटअप की तुलना खुली विंडो से करें। यह केवल पढ़ता है, कुछ बदलता नहीं। हेडलेस मोड में खाली, स्वतंत्र जॉब होना सामान्य है। इनमें से कोई भी जाँच यह साबित नहीं करती कि मशीनिंग प्रोग्राम सुरक्षित है। यदि यह विफल हो, तो कोई भी एडिट माँगने से पहले [कनेक्शन डायग्नोस्टिक्स](#connection-diagnostics) पढ़ें।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=hi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)।
