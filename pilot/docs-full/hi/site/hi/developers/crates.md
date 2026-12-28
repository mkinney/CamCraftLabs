+++
title = "क्रेट का नक्शा"
description = "वर्कस्पेस के क्रेट और वे एक-दूसरे पर कैसे निर्भर हैं।"
weight = 1
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

CamCraft एक Cargo वर्कस्पेस है। हर क्रेट एक ही विषय संभालता है।

| क्रेट | पैकेज | भूमिका |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | मेश, स्लाइसिंग, 2D क्षेत्र, मेश की मरम्मत |
| `crates/cl` | `camcraft-cl` | कटर-लोकेशन (CL) मूव स्ट्रीम |
| `crates/tools` | `camcraft-tools` | टूल लाइब्रेरी और टूल के नियम |
| `crates/motion` | `camcraft-motion` | टूलपाथ जनरेटर: 2D, 3D, ड्रिलिंग, मल्टी-ऐक्सिस, टर्निंग |
| `crates/sim` | `camcraft-sim` | स्टॉक सिमुलेशन और वेरिफ़ायर |
| `crates/simview` | `camcraft-simview` | स्वतंत्र `camcraft-sim` बाइनरी: `cl` एक स्टॉक बॉक्स में CLFile को काटता है; `check` पोस्ट की गई 3-axis G-code फ़ाइल को मशीन फ़ाइल, पोस्ट और स्टॉक के आधार पर परखता है। फ़ीचर `window` इसमें `camcraft-sim-window` जोड़ता है, जो वह जाँच प्रोग्राम के साथ दिखाता है |
| `crates/post` | `camcraft-post` | `.cps` पोस्ट-प्रोसेसर इंजन और स्वतंत्र `post` बाइनरी |
| `crates/kernel` | `camcraft-kernel` | B-rep कर्नेल का जोड़-बिंदु: एक पतला `Kernel` ट्रेट (प्रिमिटिव, बूलियन, ऑफ़सेट, ब्लेंड, माप) और वह बेंच जो उम्मीदवार इंजनों की तुलना करता है |
| `crates/gcode` | `camcraft-gcode` | 3-axis मिलिंग G-code (RS-274/NGC, ISO 6983) को CL टूलपाथ में बदलने वाला पार्सर |
| `crates/nclint` | `camcraft-nclint` | पोस्ट किए गए G-code को कंट्रोल की बोली (डायलेक्ट) के नियमों से जाँचता है (कंट्रोल मैनुअलों का हवाला देने वाला JSON डेटा); निश्चित डेटा-टाइप वाली (typed) लिंट कमांड और `nclint` CLI बाइनरी |
| `crates/pathkernel` | `camcraft-pathkernel` | एक 2D पाथ प्लानर के चरण-टाइप (क्षेत्र, गाइड कर्व, लोड कंट्रोल, क्रम, लिंक, एंट्री और एग्ज़िट) और उनके नियम |
| `crates/gpu` | `camcraft-gpu` | बिना डिस्प्ले वाली GPU कंप्यूट का जोड़-बिंदु: डिवाइस नीति, क्षमता की जाँच, CPU फ़ॉलबैक |
| `crates/i18n` | `camcraft-i18n` | इंटरफ़ेस की भाषाएँ: कैटलॉग, उसका पार्सर और `tr!` लुकअप का जोड़-बिंदु |
| `crates/ui-kit` | `camcraft-ui-kit` | शेल का डिज़ाइन सिस्टम: थीम टोकन और फ़ाइलें, कंट्रास्ट जाँच, `ui-kit-gallery` बाइनरी |
| `crates/app` | `camcraft-app` | Flecs ECS वर्ल्ड पर डॉक्यूमेंट मॉडल, undo/redo वाली कमांड, ऑपरेशन, पोस्टिंग, `camcraft-cli` बाइनरी और उसका MCP सर्वर |
| `crates/ui` | `camcraft-ui` | egui डेस्कटॉप इंटरफ़ेस |
| `xtask` | `xtask` | प्रोजेक्ट के सहायक साधन: टेस्ट गेट, पैकेजिंग और रिलीज़ के चरण |

`assets/` में पोस्ट प्रोसेसर (`assets/posts/*.cps`), मशीन परिभाषाएँ (`assets/machines/*.mch`), UI आइकन, फ़ॉन्ट और थीम रहते हैं। `testdata/` में टेस्ट मॉडल रहते हैं।

## परतों की व्यवस्था

परतों की व्यवस्था सख्त है: **ui → app → flecs**। UI पैनल, विजेट और डायलॉग ECS वर्ल्ड को कभी सीधे नहीं छूते; वे कमांड को कतार में डालते हैं, और केवल app-परत की कमांड और सिस्टम ही सीधे Flecs कॉल करते हैं। ECS कंपोनेंट एक ही जगह, `crates/app/src/schema.rs` में, घोषित किए जाते हैं, और स्टार्टअप पर हर बाइनरी के लिए रजिस्टर किए जाते हैं।

## कोड का ढाँचा

- सोर्स फ़ाइलें लगभग 400 पंक्तियों से कम रहती हैं; बढ़ती हुई फ़ाइल को उसके विषय की विभाजन-रेखा पर बाँटा जाता है। पोस्ट-प्रोसेसर स्क्रिप्ट को छूट है: `.cps` फ़ाइल एक ही स्क्रिप्ट होती है जिसे पोस्ट इंजन पूरा चलाता है।
- हर मॉड्यूल एक पंक्ति की स्रोत-टिप्पणी से शुरू होता है: वह क्या लागू करता है और किस सार्वजनिक स्रोत से लिखा गया है।
- कोर कोड में किसी विशेष प्लेटफ़ॉर्म से जुड़ी कोई धारणा नहीं: वही सोर्स Windows, Linux और macOS पर बिल्ड होता है।

## कभी क्रैश नहीं, कभी गॉज नहीं

प्रोजेक्ट का पहला नियम: आउटपुट सही होता है, या उसे डायग्नोस्टिक के साथ अस्वीकार किया जाता है। `unwrap()`, `expect()` और `panic!()` टेस्ट के बाहर इस्तेमाल नहीं किए जाते; त्रुटियाँ संभाली जाती हैं या आगे भेजी जाती हैं। विकृत इनपुट (शून्य क्षेत्रफल वाले त्रिभुज, टूटी STEP फ़ाइलें, छूट के बेतुके मान) पर साफ़ त्रुटि मिलती है, क्रैश या हैंग नहीं। टक्कर जाँच या सिमुलेशन जिसे भी असुरक्षित बताए, वह पोस्ट को रोक देता है।

## क्लीन रूम

CamCraft उपयोगकर्ता को दिखने वाले व्यवहार (ऑपरेशन के प्रकार, पैरामीटर, वर्कफ़्लो) को सार्वजनिक दस्तावेज़ों, G-code मानकों (RS-274, ISO 6983) और मशीनिंग हैंडबुक से दोबारा लागू करता है। किसी वेंडर का कोड, टेक्स्ट, आइकन, टूल लाइब्रेरी या पोस्ट प्रोसेसर न पढ़ा जाता है, न कॉपी किया जाता है, और नए टूलपाथ एल्गोरिद्म प्रकाशित तकनीकी साहित्य से लिखे जाते हैं। पूरा प्रोटोकॉल `AGENTS.md` में है।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)।
