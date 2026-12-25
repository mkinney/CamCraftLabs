+++
title = "टूलपाथ रणनीति"
description = "Adaptive और पारंपरिक रफ़िंग, डाउन मिलिंग और अप मिलिंग, फिनिशिंग रणनीतियाँ और रेस्ट मशीनिंग।"
weight = 3
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

## सिद्धांत

**पारंपरिक रफ़िंग** पॉकेट को ऑफ़सेट रिंग या रास्टर में साफ़ करती है। कोनों पर और रिंग के बंद होते समय टूल अचानक अधिक मटीरियल में लग जाता है, इसलिए लोड एकदम से बढ़ जाता है। फ़ीड और गहराई सबसे खराब बिंदु के हिसाब से तय करनी पड़ती है।

**Adaptive (स्थिर एंगेजमेंट) रफ़िंग** पथ को ऐसा आकार देती है कि टूल का एंगेजमेंट हर जगह एक तय सीमा के आसपास रहे, और इसमें तीखे मोड़ों की जगह आर्क होते हैं। लोड स्थिर रहने के कारण इसमें अधिक गहरा अक्षीय कट और अधिक फ़ीड संभव है, और घिसावट पूरी फ़्लूट लंबाई पर फैलती है।

**डाउन मिलिंग बनाम अप मिलिंग।** डाउन मिलिंग में संपर्क बिंदु पर टूल फ़ीड की दिशा में घूमता है: चिप शुरू में मोटी और अंत में पतली होती है। इससे आम तौर पर बेहतर सतह फिनिश मिलती है और रगड़ कम होती है, और यह टूल को कट के अंदर खींचती है, इसलिए इसके लिए बिना बैकलैश वाली मशीन चाहिए। अप मिलिंग में चिप शुरू में पतली और अंत में मोटी होती है, और यह टूल को दूर धकेलती है। सख्त सतह वाली पपड़ी (स्केल) की रफ़िंग में कभी-कभी यह बेहतर रहती है। आम तौर पर डाउन मिलिंग डिफ़ॉल्ट होती है।

**सतह के अनुसार फिनिशिंग रणनीति चुनना।** खड़ी दीवारों के लिए स्थिर Z स्तरों पर चलने वाले पास (वॉटरलाइन) ठीक रहते हैं। कम ढलान वाले और सपाट क्षेत्रों के लिए सतह पर रास्टर में चलने वाले पास ठीक रहते हैं, क्योंकि वॉटरलाइन पास में सतह जितनी सपाट होती है, पासों के बीच की दूरी उतनी बढ़ती है। तल के लिए एक सपाट पास ठीक रहता है। अधिकतर 3D पार्ट को दोनों की ज़रूरत होती है: ढलान के अनुसार बाँटें, ताकि हर रणनीति वही सतहें काटे जिनमें वह अच्छी है।

**रेस्ट मशीनिंग।** बड़े टूल के बाद कोनों और संकरे क्षेत्रों में मटीरियल बचा रहता है। बाद में छोटे टूल वाले ऑपरेशन को सब कुछ दोबारा काटने के बजाय केवल उन्हीं क्षेत्रों तक सीमित किया जा सकता है।

## CamCraft क्या करता है

- **Adaptive** एक ऑपरेशन प्रकार (2D) है। इसका **Method** **Spiral** या **Trochoidal** चुनता है, और Passes टैब पर **Optimal load** और **Stock to leave** होते हैं। Trochoidal विधि में **Max engagement**, **Loop width** और **Return** (**Auto**, **Microlift** या **Retract**) भी मिलते हैं। **Forward step** अलग Trochoidal Slot ऑपरेशन का हिस्सा है। 3D पॉकेट में भी हर लेवल के लिए एक adaptive रणनीति है।
- **Climb milling** मिलिंग प्रकारों के फ़ीड (Feeds) टैब पर एक चेक बॉक्स है।
- **3D Finish** में Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph और Flow मिलते हैं। **Steep and shallow** सतह को ढलान के अनुसार बाँटता है, और हर भाग के लिए अलग सेटिंग होती है।
- **Rest roughing** 3D पॉकेट पर एक चेक बॉक्स है: लेवल जो मटीरियल खड़ा छोड़ देते हैं, उसे अंत में एक क्लोज़िंग लैडर काटता है। सेटअप के बीच, स्टॉक को पिछले सेटअप से आगे ले जाया जा सकता है, ताकि बाद की जाँचें देख सकें कि पहले वाले ने क्या छोड़ा।
- पेंसिल फिनिशिंग उन अवतल कोनों पर चलती है जिन्हें बड़ा रेफ़रेंस बॉल टूल बिना कटा छोड़ देता है।

सभी प्रकारों और उनकी सेटिंग की पूरी सूची [ऑपरेशन](@/guide/operations/_index.md) पेज पर है; उनका क्रम तय करना [ऑपरेशन का क्रम](@/guide/check-and-post/order-of-operations.md) में बताया गया है।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
