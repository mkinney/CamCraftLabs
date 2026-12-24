+++
title = "कमांड लाइन"
description = "बिना विंडो के प्रोजेक्ट और स्क्रिप्ट प्रोसेस करें, या चल रही विंडो को MCP कॉल भेजें।"
weight = 1
aliases = ["guide/cli/"]
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

`camcraft-cli` सामान्यतः हेडलेस चलता है: विंडो वाले ही कमांड और वही पोस्ट गेट, बिना UI के। `--ui` के साथ वह इसके बजाय किसी मौजूदा विंडो को नियंत्रित करता है। इसे [इंस्टॉल](@/guide/getting-started/install.md) में बताए अनुसार बिल्ड करें (डिबग बिल्ड `target/debug/camcraft-cli` है; रिलीज़ बिल्ड `target/release/camcraft-cli` है)। नीचे दिए गए हेडलेस आउटपुट के उदाहरण इस रिपॉज़िटरी के 0.18.0 बिल्ड पर, रिपॉज़िटरी रूट से चलाए गए थे, और जहाँ बताया गया है वहाँ आउटपुट छाँटा गया है। लॉग पंक्तियों (टाइमस्टैम्प) को छोटा करके केवल उनका संदेश रखा गया है।

<a id="open-a-file-in-the-window"></a>

## विंडो में फ़ाइल खोलें

कमांड लाइन से एक फ़ाइल खोलने के लिए डेस्कटॉप एक्ज़ीक्यूटेबल `camcraft-ui` इस्तेमाल करें। इससे एक नई विंडो शुरू होती है; यह नीचे बताए गए, मौजूदा विंडो से `--ui` कनेक्शन से अलग है।

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

विंडो `.stl`, `.obj`, `.step`, `.stp`, नेटिव `.sc` और `.solidcraft` Solidcraft डिज़ाइन, और प्रोजेक्ट (`.cc`, या पुरानी `.camproj` फ़ाइल) स्वीकार करती है। मॉडल सामान्य इम्पोर्ट कमांड से जाता है; प्रोजेक्ट सामान्य ओपन कमांड से जाता है। किसी विकल्प के मान को फ़ाइल पाथ नहीं माना जाता।

एक से अधिक फ़ाइलें, अज्ञात एक्सटेंशन या ऐसा पाथ जो फ़ाइल नहीं है, अस्वीकार कर दिया जाता है और संदेश (`open refused: ...`) में उसका नाम बताया जाता है। विंडो फिर भी खाली प्रोजेक्ट के साथ शुरू होती है। इससे फ़ाइलें पहले से चल रही विंडो को नहीं भेजी जातीं। macOS पर बाइनरी को पाथ देना काम करता है; यह स्टार्टअप आर्ग्युमेंट वाला तरीका `open -a` फ़ाइल इवेंट को सपोर्ट नहीं करता।

`camcraft-ui --read-only job.cc` प्रोजेक्ट को केवल-पढ़ने (read-only) के रूप में खोलता है। इसे साथ दिए गए उदाहरण, जारी किए गए जॉब या साझा फ़ोल्डर पर रखी संदर्भ कॉपी के लिए इस्तेमाल करें। आप बदलाव कर सकते हैं। Save खोली गई फ़ाइल पर नहीं लिखता: वह Save As खोलता है। अपनी कॉपी लिखने और उसे आगे संपादित करने के लिए कोई अलग पाथ चुनें। Save As में खोली गई फ़ाइल को ही चुनना अस्वीकार किया जाता है। जब तक आप किसी अलग फ़ाइल में सेव नहीं करते, टाइटल बार में **(read-only)** दिखता है। मॉडल फ़ाइल सामान्य रूप से इम्पोर्ट होती है, क्योंकि इम्पोर्ट एक नया प्रोजेक्ट बनाता है। एजेंट को यही परिणाम MCP टूल `open_project` और `read_only: true` से मिलता है।

## चल रही विंडो को नियंत्रित करें

पहले CamCraft शुरू करें। `--ui` लेन वही [MCP टूल](@/guide/automate/mcp.md) उस विंडो को भेजती है। हर कॉल विंडो के अपने डॉक्यूमेंट और अनडू हिस्ट्री पर चलती है: बदलाव वहीं दिखते हैं, और **Ctrl+Z** उन्हें अनडू करता है। यह कभी भी किसी अलग हेडलेस डॉक्यूमेंट पर वापस नहीं जाती।

इन कमांड रूपों का उपयोग करें (यह कैप्चर किया गया आउटपुट नहीं है):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` डिस्कवरी फ़ाइलों से प्रोसेस ID, वर्शन और खुले प्रोजेक्ट के पाथ की सूची देता है। क्रैश हुई विंडो कोई पुरानी (stale) फ़ाइल छोड़ सकती है। कई विंडो होने पर, `--window` और उसकी प्रोसेस ID या खुले प्रोजेक्ट के पाथ से एक विंडो चुनें। `call` एक MCP टूल का नाम और एक वैकल्पिक JSON ऑब्जेक्ट लेता है। यह टूल का उत्तर प्रिंट करता है। `mcp` किसी एजेंट के stdio MCP सेशन को विंडो से जोड़ता है; यह कोई दूसरा डॉक्यूमेंट शुरू नहीं करता। `script` और `process` `--ui` नहीं लेते।

- कोई चलती विंडो नहीं (या केवल पुरानी या अप्रमाणित लिंक फ़ाइलें): एग्ज़िट 3, और कुछ भी नहीं चलता।
- कई विंडो हों और कोई चुनी न गई हो, या आर्ग्युमेंट अमान्य हों: एग्ज़िट 2।
- अस्वीकार की गई टूल कॉल: एग्ज़िट 1।
- विंडो किसी दूसरी कमांड में व्यस्त हो: एग्ज़िट 4। लिंक एक समय में एक ही क्लाइंट को सेवा देता है। जब कोई सक्रिय कमांड (जैसे लंबा `generate`) या कोई खुला `--ui mcp` सेशन लिंक को रोके हुए हो, तब दूसरा `call` या `mcp` कनेक्शन हैंडशेक के लिए 5 सेकंड तक प्रतीक्षा करता है, विंडो की प्रोसेस ID और प्रोजेक्ट (या `an unsaved document`) के साथ `is busy with another call (nothing ran)` प्रिंट करता है, और 4 के साथ एग्ज़िट करता है। विंडो को रीस्टार्ट करने या लिंक फ़ाइलें हटाने के बजाय सक्रिय कॉल के पूरा होने की प्रतीक्षा करें और फिर से कोशिश करें।
- सफल कॉल: एग्ज़िट 0।

विंडो खोजने (discovery) के लिए मौजूदा यूज़र के लोकल लिंक फ़ोल्डर का उपयोग होता है। उसकी फ़ाइलें साझा न करें: उनमें कनेक्शन टोकन होता है। `CAMCRAFT_UI_LINK_DIR` उस फ़ोल्डर को ओवरराइड करता है। `CAMCRAFT_UI_LINK=off` के साथ शुरू की गई विंडो का कोई लिंक नहीं होता।

## सहायता और वर्शन

कमांड की सूची के लिए `camcraft-cli help` का उपयोग करें, या किसी कमांड को चलाए बिना उसके फ़्लैग पढ़ने के लिए उसमें `--help` जोड़ें। `camcraft-cli --ui --help` लाइव-विंडो लेन का वर्णन करता है। नीचे दिया गया पुराना हेडलेस कैप्चर 0.18.0 की उपयोग (usage) स्क्रीन दिखाता है, मौजूदा कमांड की पूरी सूची नहीं।

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## प्रोजेक्ट जनरेट और पोस्ट करें

`process` एक प्रोजेक्ट (`.cc`, या पुराना `.camproj`) लोड करता है, उसके टूलपाथ जनरेट करता है, वही जाँचें चलाता है जो Post चलाता है, और `-o` के साथ NC प्रोग्राम लिखता है। `-o` के साथ, `--post-option <key=value>` पोस्ट स्क्रिप्ट के एक विकल्प को ओवरराइड करता है; और विकल्पों के लिए इसे दोहराएँ।

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

`-o` के बिना यह केवल जनरेट और वेरिफ़ाई करता है, कुछ भी नहीं लिखता (यहाँ भी एग्ज़िट 0)।

`--cps` से पोस्ट चुनें: कोई बिल्ट-इन नाम (अक्षरों का छोटा-बड़ा होना मायने रखता है, जैसा नीचे की त्रुटि में सूचीबद्ध है) या किसी `.cps` फ़ाइल का पाथ।

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## सिम जॉब एक्सपोर्ट करें

सिम जॉब वह है जो एक सेटअप के लिए सिमुलेशन को चाहिए: पार्ट, स्टॉक, वर्कहोल्डिंग, टूल और हर ऑपरेशन का नियोजित टूलपाथ। यह एक `camcraft.sim-bundle.v1` डायरेक्टरी होती है।

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` सेटअप का नाम बताता है, और प्रोजेक्ट में एक से अधिक सेटअप होने पर इसकी ज़रूरत होती है। डायरेक्टरी नई या खाली होनी चाहिए। टूलपाथ जनरेट किए हुए और अद्यतन होने चाहिए: `sim-job` जनरेट नहीं करता। एग्ज़िट: 0 लिखा गया, 1 अस्वीकार, 2 उपयोग (usage)।

| फ़ाइल | सामग्री |
|---|---|
| `setup.json` | मैनिफ़ेस्ट, वर्क ऑफ़सेट का ओरिजिन और, बॉक्स या सिलिंडर के लिए, एनालिटिक स्टॉक |
| `tools.json` | ऑपरेशनों के टूल: कटर, शैंक और टूल होल्डर |
| `part.stl` | पार्ट, उसी तरह घुमाया हुआ जैसे सेटअप उसे पकड़ता है |
| `stock.stl` | स्टॉक, जब वह अक्षों के समानांतर बॉक्स या सीधा खड़ा सिलिंडर न हो |
| `workholding/NN.stl` | सेटअप के फिक्सचर और मशीन टेबल |
| `plan/NN.cl` | हर ऑपरेशन का कटर-सेंटर पाथ, प्रोग्राम के क्रम में |

सभी लंबाइयाँ सेटअप फ़्रेम में मिलीमीटर में होती हैं, प्लान की Z ऊँचाइयाँ भी। प्रोग्राम का निर्देशांक, सेटअप के निर्देशांक में से वर्क ऑफ़सेट का ओरिजिन घटाने पर मिलता है।

जब जॉब सही स्थिति नहीं बता सकता, तब `sim-job` कुछ भी नहीं लिखता और कारण बताता है: पुराना या गायब टूलपाथ, स्टॉक या पार्ट का न होना, किसी पहले के सेटअप से बचा स्टॉक, एंड, बॉल या बुल मिल के अलावा कोई टूल, लेथ, शीट, वायर, झुका हुआ या रोटरी ऑपरेशन, पोस्ट किया गया पैटर्न, या घुमाया या पलटा हुआ वर्क ऑफ़सेट। जॉब ज्यामिति और पाथ बताता है। यह इस बात का प्रमाण नहीं है कि प्रोग्राम में कोई टक्कर (collision) नहीं है।

<a id="run-a-script"></a>

## स्क्रिप्ट चलाएँ

`script` एक JavaScript जॉब (`.js` या `.camscript` फ़ाइल) को `cam` वर्ब के ज़रिए चलाता है (जिनके टाइप `assets/scripts/cam.d.ts` में दिए हैं; चलाने योग्य एक नमूना `assets/scripts/example-batch.js` है)। मॉडल-जगत में हर बदलाव उन्हीं अनडू की जा सकने वाली कमांड से होता है जिनका उपयोग विंडो करती है। `cam.log` लॉग में लिखता है, और स्क्रिप्ट के आखिरी वर्ब का उत्तर stdout पर JSON के रूप में प्रिंट होता है।

एक मॉडल और एक टूल लाइब्रेरी इम्पोर्ट करें (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` हर आर्ग्युमेंट को अलग लाइन पर प्रिंट करता है।) `importTools` मोड `"add"`, `"update"` या `"replace"` लेता है, वैकल्पिक `holders`, वैकल्पिक `format` (`"auto"`, `"camtools"`, `"pathpilot"` या `"hurco"`), और वैकल्पिक `units` (`"mm"` या `"inch"`)। `exportTools` भी वैकल्पिक `format` और `units` लेता है (या पाथ के एक्सटेंशन से PathPilot `.csv` और Hurco `.TCM` को पहचानता है)। इसके परिणाम में `warnings` होता है: हर वह टूल जिसकी गेज लंबाई Hurco `.TCM` फ़ाइल में शामिल नहीं होती। किसी लाइब्रेरी को बदलने से पहले [टूल और टूल लाइब्रेरी](@/guide/set-up/tools.md) पढ़ें। उस पेज पर समर्थित फ़ॉर्मैट, टूल नंबर और इम्पोर्ट अस्वीकार होने के मामले समझाए गए हैं। जब आपको मौजूदा लाइब्रेरी रखनी हो, तो बदलने से पहले उसकी एक कॉपी एक्सपोर्ट करें।

प्रोजेक्ट जनरेट और पोस्ट करें (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

बिना पाथ के `cam.save()` उसी फ़ाइल के ऊपर सेव करता है जिसे `cam.load` ने खोला था। जब डिस्क पर वह फ़ाइल लोड या पिछली सेव के बाद बदल गई हो, तो यह सेव करने से मना करता है और फ़ाइल का नाम बताता है। उदाहरण के लिए, CamCraft की किसी दूसरी विंडो, `git pull` या साझा फ़ोल्डर में किसी सहकर्मी ने उसे लिखा हो। किसी दूसरे पाथ पर सेव करें, या `cam.save(null, { overwrite: true })` से फ़ाइल को बदलें।

## एग्ज़िट कोड

| कोड | अर्थ | कहाँ देखा गया |
|---|---|---|
| 0 | सफल: रन पूरा हुआ और `process` के लिए वेरिफ़ाई पास हुआ | ऊपर के सभी रन |
| 1 | अस्वीकार या विफल: अस्वीकार किया गया पोस्ट, गायब फ़ाइल, अज्ञात पोस्ट नाम, स्क्रिप्ट त्रुटि | नीचे |
| 2 | उपयोग (usage): कोई कमांड नहीं या अज्ञात कमांड, कोई आर्ग्युमेंट गायब, न पढ़ी जा सकने वाली स्क्रिप्ट फ़ाइल, या कई विंडो के साथ `--ui` और कोई `--window` नहीं | नीचे |
| 3 | केवल `--ui`: किसी चलती विंडो ने जवाब नहीं दिया (या लिंक फ़ाइलें पुरानी या अप्रमाणित हैं); कुछ नहीं चला | लाइव-विंडो लेन |
| 4 | केवल `--ui`: विंडो किसी दूसरी कॉल में व्यस्त है; कुछ नहीं चला | लाइव-विंडो लेन |

अस्वीकृति के संदेश stderr पर प्रिंट होते हैं, और अस्वीकार किया गया पोस्ट कोई फ़ाइल नहीं लिखता।

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

ऊपर दी गई `script` के आर्ग्युमेंट वाली लाइन मौजूदा टेक्स्ट दिखाती है।

शेल स्क्रिप्ट में टेक्स्ट को नहीं, कोड को जाँचें: `camcraft-cli process job.cc -o out.nc || exit 1`।

## एजेंट स्किल इंस्टॉल करें

`camcraft-cli --skill <folder|claude|copilot> install` एक AI एजेंट स्किल लिखता है जो यह कमांड लाइन सिखाती है: लेन, एग्ज़िट कोड, उदाहरण और पूरा सहायता टेक्स्ट। `folder` उस फ़ोल्डर में `SKILL.md` लिखता है जिसका नाम `--dir` देता है; `claude` मौजूदा फ़ोल्डर में, या `--user` के साथ होम फ़ोल्डर में, `.claude/skills/camcraft-cli/SKILL.md` लिखता है; `copilot` एक `.github/instructions/camcraft-cli.instructions.md` फ़ाइल लिखता है। `--force` वहाँ पहले से मौजूद स्किल फ़ाइल को बदल देता है।

आपके बताए फ़ोल्डर पर या उसके नीचे कहीं भी सिम्बॉलिक लिंक होने पर इंस्टॉल मना कर देता है, डैंगलिंग लिंक और Windows जंक्शन पर भी, `--force` के साथ भी। डायग्नोस्टिक संदेश लिंक का पाथ बताता है। बताए गए फ़ोल्डर के ऊपर का सिम्बॉलिक लिंक स्वीकार्य है, जैसे macOS पर `/tmp`। `--force` फिर भी सामान्य फ़ाइल को बदल देता है।

## पोस्ट किए गए प्रोग्राम को camcraft-sim से जाँचें

`camcraft-sim` एक स्वतंत्र (stand-alone) प्रोग्राम है। `camcraft-sim check` पोस्ट की गई G-code फ़ाइल को वापस पढ़ता है और बिना विंडो के, स्टॉक, टूल, मशीन फ़ाइल और फिक्सचर के आधार पर उसका आकलन करता है। इसका एग्ज़िट कोड 0 होता है जब हर जाँच चली और पास हुई (इसके लिए `--start` चाहिए), गलत इनपुट पर 1, कोई जाँच विफल होने पर 2 (हर निष्कर्ष अपनी NC लाइन बताता है) और कोई जाँच न आँकी जाने पर 3।

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` और हर `--fixture` प्रोग्राम के पहले वर्क ऑफ़सेट के फ़्रेम में mm में एक बॉक्स `x0,y0,z0,x1,y1,z1` लेते हैं। `--tools` हर टूल नंबर को mm में उसके व्यास से जोड़ता है, इन वैकल्पिक शब्दों के साथ: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` और `holder=<diameter>x<length>`, उदाहरण के लिए `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`। स्पिंडल जाँच हर उस फ़ीड, आर्क या साइकल मूव को विफल करती है जो स्पिंडल के रुके रहते स्टॉक को काटता है (शुरुआत से, किसी `M5` या टूल बदलने के बाद से कोई `M3` या `M4` नहीं); `probe` एक टच प्रोब को चिह्नित करता है, जो कोई स्टॉक नहीं हटाता, और उस टूल को इस जाँच से छूट देता है। स्पिंडल रुके होने पर कोई मूव, जो मटीरियल से लगभग दो स्टॉक सेल के भीतर चलता है और जिसमें ऐसा कोई कट नहीं होता जिसे स्टॉक ग्रिड दिखा सके, न आँका गया बताया जाता है। `--wcs G54=x,y,z` किसी वर्क ऑफ़सेट की मशीन स्थिति देता है, G54 से G59 तक हर ऑफ़सेट के लिए एक। जिस जाँच को ऐसे ऑफ़सेट की मशीन स्थिति चाहिए जिसे कोई `--wcs` नहीं देता, उसे न आँका गया बताया जाता है। `--cell <mm>` स्टॉक ग्रिड का सेल तय करता है; इसके बिना सेल सबसे छोटे टूल से तय होता है। `--passive-m 10,11` (या `M10,M11`) मशीन के उन M कोड के नाम बताता है जो कोई अक्ष नहीं चलाते, जैसे क्लैम्प या दरवाज़े के कोड: हर कोड रखा जाता है और कुछ भी नहीं हिलाता। जो कोड रीडर पहले से जानता है (M0 से M9, M30, M88, M89) और M98 या M99 अस्वीकार किए जाते हैं।

CLFile का पुराना हेडलेस स्टॉक सिमुलेशन अब `camcraft-sim cl` है। `camcraft-sim cl --help` और `camcraft-sim check --help` हर एक के विकल्प प्रिंट करते हैं।

**डायलेक्ट।** `--dialect` इनमें से एक होता है: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` या `carvera`, या `--post` इसे किसी पोस्ट से लेता है। रीडर के ये नियम जोड़े गए हैं:

- `G84` पर `P`, FANUC डायलेक्ट (उसकी साइकिल P इकाई के मिलीसेकंड में), Tormach डायलेक्ट और LinuxCNC डायलेक्ट (सेकंड में) में टैप किए गए छेद के तल पर ड्वेल है। अन्य साइकिलों के ड्वेल की तरह यह ड्वेल छेदों की पूरी शृंखला पर लागू रहता है, और टैप मूव नहीं बदलता। बाकी हर डायलेक्ट अब भी `G84` पर `P` को लाइन बताकर अस्वीकार करता है। `linuxcnc` नाम पहले सादे `rs274` रीडर से जुड़ा था। इसलिए LinuxCNC डायलेक्ट वह टैप साइकिल पढ़ता है जिसे `linuxcnc.cps` लिखता है, और Tormach डायलेक्ट `tormach.cps` का टैप आउटपुट वापस पढ़ता है।
- `G97` को LinuxCNC, Tormach और FANUC डायलेक्ट में पढ़ा जाता है, जहाँ `S` rpm में ही रहता है, और बाकी डायलेक्ट में इसे नाम बताकर अस्वीकार किया जाता है। `G92.1` को RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG और Carvera डायलेक्ट में पढ़ा जाता है और FANUC तथा Haas डायलेक्ट में अस्वीकार किया जाता है। रीडर अन्य group 0 वर्ड के साथ `G92.1` के टकराव की जाँच करता है, और अलग से ऐसे ब्लॉक की भी जाँच करता है जिसमें दो स्पिंडल मोड वर्ड हों। `G96`, `G92`, `G92.2` और `G92.3` को नाम बताकर अस्वीकार किया जाता है। Carvera पर रीसेट ब्लॉक के अक्ष वर्ड से कोई मूव नहीं होता, और स्पष्ट मोशन कोड वाला रीसेट ब्लॉक अस्वीकार किया जाता है। इसलिए LinuxCNC पोस्ट जो प्रीएम्बल लिखता है, वह पूरा का पूरा वापस पढ़ा जाता है।

**इंडेक्स्ड A अक्ष।** `--indexed-a +X` (या उलटी घूर्णन दिशा के लिए `-X`) बताता है कि मशीन में वर्क ऑफ़सेट के Y0 Z0 से होकर X के परितः घूमने वाला A अक्ष है, जैसा CamCraft के 4th-axis ऑपरेशन मानते हैं। ब्लॉक पर अकेला A वर्ड (G0, G1 या बिना मोशन कोड के) पार्ट को घुमाता है और किसी टूल पॉइंट को नहीं चलाता; G91 इंडेक्स में जोड़ता है। नया इंडेक्स नया सेक्शन शुरू करता है। `--stock` A0 पर स्टॉक बताता है। 0 के अलावा किसी A इंडेक्स पर काटे गए मूव पार्ट फ्रेम में स्टॉक और होल्डर नियम पर जाँचे जाते हैं (जाँच का निष्कर्ष, उदाहरण के लिए, "part frame, A90" कहता है), और X, Y तथा Z ट्रैवल पर उनके प्रोग्राम वर्ड के अनुसार जाँचे जाते हैं। फिक्सचर और मशीन मॉडल को इन मूव पर नहीं जाँचा जाता, और जिस इंडेक्स्ड सेक्शन का वर्क ऑफ़सेट Y या Z में स्टॉक के वर्क ऑफ़सेट से अलग हो, उसे स्टॉक जाँच में 'जाँचा नहीं गया' बताया जाता है। इन ब्लॉकों को लाइन बताकर अस्वीकार किया जाता है: जिस ब्लॉक में A वर्ड के साथ उसी ब्लॉक में X, Y या Z, आर्क वर्ड, टूल चेंज, या समतल, इकाई या कटर कम्पनसेशन वर्ड भी हो; जिस ब्लॉक में 0 के अलावा किसी इंडेक्स पर आर्क या कैन्ड साइकिल हो; या जिस ब्लॉक में कोई भी B या C वर्ड हो।

**URDF मशीन मॉडल।** `--machine <file.mch>` मशीन फ़ाइल पढ़ता है। जब उस फ़ाइल में `kinematics.default.urdf` दिया हो, तो मशीन मॉडल URDF फ़ाइल से बनाया जाता है, जिसे `.mch` फ़ाइल के फ़ोल्डर से पढ़ा जाता है, और उसकी मेश URDF फ़ाइल के फ़ोल्डर से पढ़ी जाती हैं। लोडर box, cylinder, sphere और STL या OBJ मेश लिंक लेता है, मीटर को mm में और रेडियन को डिग्री में बदलता है, और अक्ष के अक्षर के अनुसार मॉडल की स्थिति तय करता है। URDF फ़ाइल या मेश न मिले, पढ़ी न जा सके या अमान्य हो, तो प्रोग्राम exit 1 के साथ मना करता है और कभी भी जनरेट किए गए मॉडल पर वापस नहीं जाता; `urdf` के बिना `.mch` में जनरेट किया गया मॉडल ही रहता है। मशीन के अपने हिस्सों की टक्कर की जाँच URDF बॉडी पर चलती है और हर मूव को स्वीप के रूप में जाँचती है, और निष्कर्ष में पहले संपर्क बिंदु का नाम दिया जाता है। मशीन फ़ाइल का `travel` ही प्रोग्राम की सीमा रहता है। URDF जॉइंट स्टॉप से आगे जाने वाला मूव यांत्रिक सीमा के रूप में लाइन बताकर विफल होता है, और किसी भी मान को सीमा पर क्लैम्प नहीं किया जाता। मशीन फ़ाइल से असहमत URDF सीमा पर एक नोट दिया जाता है।

## एजेंट सर्वर

`camcraft-cli mcp` AI एजेंट के लिए stdio पर एक Model Context Protocol सर्वर शुरू करता है; `--connect <host:port>` उस चल रही विंडो से ब्रिज करता है जिसे `--mcp-port` के साथ शुरू किया गया हो। यह ऊपर के उदाहरणों में शामिल नहीं है।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
