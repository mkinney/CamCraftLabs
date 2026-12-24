+++
title = "प्रोबिंग"
description = "Probe ऑपरेशन: यह क्या ढूँढता है, इसकी सेटिंग और डिफ़ॉल्ट, यह प्रोग्राम में क्या लिखता है, और स्टाइलस से जुड़े सुरक्षा उपाय।"
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

यह पृष्ठ [ऑपरेशन](@/guide/operations/_index.md) रिबन के **Drilling** समूह में मौजूद **Probe** का संदर्भ है। टैब के बारे में और क्लिक से क्या चुना जाता है, यह जानने के लिए वह पृष्ठ देखें; सामान्य रूप से अस्वीकृति का क्या अर्थ है, इसके लिए [अस्वीकृति को पढ़ना](@/guide/reference/refusals.md) देखें।

लंबाइयाँ mm में हैं (इंच डॉक्यूमेंट में इंच में), फ़ीड mm/min (in/min) में।

नीला रंग ऑपरेशन की चाल दिखाता है; डैश वाली नारंगी रेखा अप्रोच और रिट्रैक्ट दिखाती है; धूसर रंग वर्कपीस दिखाता है। ये रेखाचित्र जनरेट किए गए NC पथ नहीं हैं और इनका कोई पैमाना नहीं है।

## Probe

<!-- catalog:examples:start -->
**उदाहरण केस**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![एक प्रोब का दृश्य जो सतह के पास जाता है, माप लेता है और पीछे हटता है।](../../../operation-paths.svg#Probe)

**उपयोग:** स्पिंडल टच प्रोब से मशीन पर पार्ट को मापना, और फिर या तो मिले हुए माप से वर्क ऑफ़सेट सेट करना या पार्ट को मॉडल से मिलाकर जाँचना। यह कुछ नहीं काटता और कोई स्टॉक नहीं हटाता।

**टूल।** टच प्रोब; इसके अलावा कुछ भी अस्वीकार किया जाता है: "a probe operation mounts a touch probe, not a ..."। स्टाइलस बॉल का व्यास ही टूल का व्यास है।

**पिक।** Geometry टैब पर चुना गया एक फ़ीचर ऑपरेशन की शुरुआती सेटिंग भरता है; पिक मोड, दिशाएँ और अपेक्षित संपर्क लिखता है, और एक ही undo से यह वापस हो जाता है:

- समतल फ़ेस: उसके बाहर की ओर वाले नॉर्मल के विरुद्ध दिशा में **Face** टच;
- सीधा किनारा: उसके नीचे वाले साइड फ़ेस पर **Edge** टच;
- कोना: **Outside corner**, एक X टच और एक Y टच;
- गोल ऊर्ध्वाधर दीवार या रिम: **Bore centre** या **Boss centre**।

जिसे प्रोब सही ढंग से छू नहीं सकता, उसे अस्वीकार किया जाता है: "the picked face is not planar - a face touch needs a flat face"; "the picked face looks down - the stylus only descends in Z; probe it from a side"; "the picked face stands ... off X, Y and Z - a probe touches along an axis"; "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (चुनी गई दीवार ऊर्ध्वाधर नहीं है (कोन, फिलेट या झुकी दीवार) - बोरिंग या बॉस का केंद्र ऊर्ध्वाधर गोल दीवार पर ही खोजा जाता है)।

| टैब | सेटिंग | डिफ़ॉल्ट |
|---|---|---|
| Geometry | क्या खोजें | फ़ेस (किनारा, बाहरी कोना, बोरिंग का केंद्र, बॉस का केंद्र, आयताकार बॉस / वेब, आयताकार पॉकेट / स्लॉट) |
| Geometry | टच की दिशा | -Z (कोना: X और Y टच दिशाएँ, Y के लिए +Y) |
| Geometry | त्रिज्या (बोरिंग / बॉस) | 10 |
| Geometry | X में लंबाई / Y में चौड़ाई (आयत) | 0 / 0 (0 उस अक्ष को छोड़ देता है) |
| Geometry | अपेक्षित संपर्क X / Y / Z | 0, 0, 0 (पिक इसे सेट करता है) |
| ऊँचाइयाँ | क्लीयरेंस (सुरक्षित समतल) | स्टॉक के ऊपरी तल से 25 ऊपर |
| पास | अप्रोच क्लीयरेंस | 5 |
| पास | प्रोब दूरी | 1 |
| पास | बैक-ऑफ़ | 1 |
| पास | किनारे से नीचे गहराई / कोने से अंदर की दूरी | 3 / 5 |
| फ़ीड | खोज फ़ीड / मापन फ़ीड | 300 / 30 |
| मशीन | परिणाम | G54 सेट करें (रिपोर्ट करें और रुकें, G54 से G59 सेट करें) |
| मशीन | छूट | 0.5 |

हर टच में एक तेज़ खोज, एक बैक-ऑफ़ और एक धीमा मापन री-प्रोब होता है; केंद्र आमने-सामने की दीवारों के टच का औसत होता है। **आयताकार बॉस** (या वेब) को बाहर से अंदर की ओर छुआ जाता है, दो टच X के आर-पार और दो Y के आर-पार; **आयताकार पॉकेट** (या स्लॉट) में उसके केंद्र पर प्रवेश किया जाता है और बाहर की ओर छुआ जाता है। 0 का साइज़ अपने अक्ष को छोड़ देता है, इसलिए वेब या स्लॉट को केवल एक अक्ष में प्रोब किया जाता है। आयत हर प्रोब किए गए अक्ष पर साइज़ त्रुटि भी देता है: दोनों ट्रिप के बीच की दूरी घटा नॉमिनल दूरी (स्टाइलस बॉल का प्रभाव कट जाता है)। धनात्मक मान का अर्थ बड़ा फ़ीचर है। साइज़ त्रुटि की केवल रिपोर्ट की जाती है; **Tolerance** केंद्र पर लागू होती है। **Probe distance** अपेक्षित संपर्क से आगे की खोज सीमा है, गंतव्य नहीं: प्रोब जहाँ छूता है वहीं रुकता है, और तब तक कुछ भी ट्रिप न हो तो अलार्म देता है।

**यह क्या लिखता है।** पोस्ट हर टच को प्रोबिंग (skip) मूव के रूप में, बैक-ऑफ़ को स्टाइलस जहाँ भी ट्रिप हुआ वहाँ से इन्क्रीमेंटल मूव के रूप में, और टच के बीच की मूव को ऐसी सुरक्षित मूव के रूप में लिखता है जो अनपेक्षित संपर्क पर रुक जाती हैं। उसके बाद परिणाम: **Set G54..G59** के साथ पाई गई स्थिति उस वर्क ऑफ़सेट में लिखी जाती है; **Report and stop** के साथ कुछ भी सेट नहीं होता। दोनों ही स्थितियों में, मॉडल से **Tolerance** से अधिक दूर पाई गई स्थिति प्रोग्राम को एक संदेश के साथ रोक देती है, और कुछ न पाने वाला टच अलार्म देता है।

**Tormach (PathPilot) प्रोग्राम जो मान रिपोर्ट करता है।** सभी मान प्रोग्राम की इकाई में होते हैं (G20 प्रोग्राम में इंच, G21 प्रोग्राम में mm)। हर मान के लिए स्टेटस डिस्प्ले में एक `DEBUG` लाइन होती है जो इकाई बताती है; प्रोग्राम इसके लिए नहीं रुकता।

| पैरामीटर | क्या खोजें | मान |
|---|---|---|
| `#190`, `#191` | हर मोड | हर पाए गए अक्ष का विचलन, X, Y, Z के क्रम में: पाई गई स्थिति घटा अपेक्षित स्थिति। बोरिंग या बॉस में केंद्र की त्रुटि X (`#190`) और Y (`#191`) में मिलती है |
| `#192` | बोरिंग का केंद्र, बॉस का केंद्र, X और Y में प्रोब किया गया आयत | X व्यास (या साइज़) त्रुटि: X टच के आर-पार मापा गया व्यास घटा **Radius** का दोगुना, या आयत के लिए मापी गई लंबाई घटा **Length in X** |
| `#193` | बोरिंग का केंद्र, बॉस का केंद्र, X और Y में प्रोब किया गया आयत | Y व्यास (या साइज़) त्रुटि, Y टच के आर-पार इसी तरह |

धनात्मक व्यास त्रुटि का अर्थ है कि बोरिंग या बॉस अपने नॉमिनल साइज़ से बड़ा है। व्यास दोनों आमने-सामने की ट्रिप के बीच की दूरी में स्टाइलस बॉल का व्यास जोड़ने (बोरिंग) या घटाने (बॉस) से मिलता है। बॉल का व्यास प्रोब टूल का व्यास है। व्यास त्रुटि की केवल रिपोर्ट की जाती है: उस पर कोई छूट (टॉलरेंस) सीमा लागू नहीं होती, और वह कभी वर्क ऑफ़सेट नहीं बदलती। आयत की साइज़ त्रुटि उसके दो आमने-सामने के टच के आर-पार वही मान है, और उसकी `DEBUG` लाइन में भी `DIA ERROR` लिखा होता है। केवल एक अक्ष में प्रोब किए गए आयत (वेब या स्लॉट) में एक ही पाया गया अक्ष होता है: उसका विचलन `#190` है और उसकी साइज़ त्रुटि `#191` है।

Fanuc, Haas, Sinumerik, Mazak, Doosan DNM और Tormach पोस्ट प्रोबिंग लिखते हैं। Heidenhain और Carvera पोस्ट प्रोबिंग को अस्वीकार करते हैं। जो पोस्ट स्क्रिप्ट प्रोबिंग मूव नहीं लिख सकती, उसे अस्वीकार किया जाता है और संदेश में उसका नाम बताया जाता है ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused")। Tormach पोस्ट बोरिंग, बॉस और आयत की साइज़ त्रुटियाँ रिपोर्ट करता है। बाकी पोस्ट केवल केंद्र सेट या चेक करते हैं।

**सुरक्षा जाँचें।**

- स्टाइलस की हर मूव को मॉडल के आधार पर जाँचा जाता है: यदि अपेक्षित संपर्क से पहले या बाद में कहीं भी बॉल और पार्ट के बीच की दूरी बॉल की त्रिज्या से कम हो जाती है, तो इसका अर्थ है कि स्टाइलस को मटीरियल के अंदर से चलाया गया है; इसे गूज के रूप में फ़्लैग किया जाता है और पोस्ट रोक दी जाती है। मॉडल की गई प्रोब बॉडी की जाँच स्टाइलस के ऊपर भी की जाती है।
- 2 mm से अधिक की प्रोब दूरी फ़्लैग की जाती है ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)")।

**आम अस्वीकृतियाँ:** "the back-off must not exceed the approach clearance"; "probe feeds must be positive and the measuring feed no faster than the seek" (प्रोब फ़ीड धनात्मक होनी चाहिए और मापन फ़ीड खोज फ़ीड से तेज़ नहीं होनी चाहिए); "an edge is probed along X or Y, not Z"; "a corner takes one X touch and one Y touch"; "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (इस त्रिज्या की बोरिंग में स्टाइलस बॉल और उसके बैक-ऑफ़ के लिए जगह नहीं है); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"; "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"; "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"; "the probe tolerance must be positive" (प्रोब की छूट धनात्मक होनी चाहिए); "the work offset to set must be one of G54..G59"।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
