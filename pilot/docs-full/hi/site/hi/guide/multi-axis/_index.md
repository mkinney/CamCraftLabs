+++
title = "मल्टी-अक्ष"
description = "इंडेक्स्ड और सिमल्टेनियस मल्टी-अक्ष काम: हर प्रकार के लिए CamCraft क्या करता है, उसे कैसे सेटअप करें, और क्या जाँचा जाता है।"
sort_by = "weight"
weight = 5
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

मल्टी-अक्ष मशीनिंग तीन लीनियर अक्षों में रोटरी अक्ष जोड़ती है। इस सेक्शन में मल्टी-अक्ष काम के चार प्रकार, हर एक के लिए CamCraft क्या करता है, आप क्या सेटअप करते हैं, और प्रोग्राम पोस्ट होने से पहले वह क्या जाँचता है, यह बताया गया है। यह `main` पर मौजूद प्रोग्राम का वर्णन करता है और जहाँ कोई फ़ीचर अभी मौजूद नहीं है, वहाँ साफ़-साफ़ बताता है।

| प्रकार | रोटरी अक्ष | CamCraft में इसका नाम | पेज |
|---|---|---|---|
| 4-अक्ष इंडेक्स्ड (3+1) | एक रोटरी अक्ष एक निश्चित कोण पर घूमता है, फिर 3-अक्ष कटाई होती है | केवल A कोण वाला टिल्टेड समतल (3+2) | [इंडेक्स्ड काम](@/guide/multi-axis/indexed.md) |
| 5-अक्ष इंडेक्स्ड (3+2) | दो रोटरी अक्ष एक निश्चित ओरिएंटेशन पर टिके रहते हैं, फिर 3-अक्ष कटाई होती है | A और B वाला टिल्टेड समतल (3+2) | [इंडेक्स्ड काम](@/guide/multi-axis/indexed.md) |
| 4-अक्ष निरंतर | कटाई के दौरान एक रोटरी अक्ष घूमता है | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [निरंतर 4-अक्ष](@/guide/multi-axis/continuous-4-axis.md) |
| 5-अक्ष सिमल्टेनियस | सभी अक्ष एक साथ चलते हैं | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [सिमल्टेनियस 5-अक्ष](@/guide/multi-axis/simultaneous-5-axis.md) |

पहले [मशीनें, काइनेमैटिक्स और TCP](@/guide/multi-axis/machines-and-tcp.md) पढ़ें: आप कौन-सी मशीन फ़ाइल माउंट करते हैं, इससे तय होता है कि किसकी अनुमति है, और आप कौन-सा पोस्ट चुनते हैं, इससे तय होता है कि टिल्टेड चालें पोस्ट होंगी भी या नहीं। [जाँचों](@/guide/multi-axis/checks.md) की सूची बताती है कि क्या अस्वीकार होता है और किस पर केवल चेतावनी मिलती है।

## रोटरी अक्ष के साथ आने वाली मशीनें

`assets/machines/` की मशीन फ़ाइलों में से छह में रोटरी अक्ष बताया गया है। साथ आने वाली बाकी हर मशीन 3-अक्ष (या लेथ) है।

| मशीन फ़ाइल | रोटरी अक्ष | टिप्पणियाँ |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + रोटरी टेबल) | X के चारों ओर A, ट्रैवल -360000 से 360000 डिग्री तक, कोई `nose_to_axis` नहीं | टेबल A। `doosan-dnm.cps` के साथ जोड़ी बनती है। कैटलॉग nose-to-axis का कोई मान नहीं देता, इसलिए जब तक सेटअप अपना मान (`SetSetupNoseToAxis`) नहीं बताता, हर ऑपरेशन अस्वीकार होता है। सादी 3-अक्ष मशीन `doosan-dnm-3axis.mch` (Doosan DNM 5700) है। |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | X के चारों ओर A, A की कोई ट्रैवल सीमा नहीं बताई गई, `nose_to_axis` 10.6 इंच | टेबल A। `tormach.cps` के साथ जोड़ी बनती है, जो A को इंडेक्स करता है और ऑपरेशन के भीतर घूमने वाला A भी पोस्ट करता है (`G93`)। फ़ाइल में A की दर 360 डिग्री प्रति मिनट बताई गई है। |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | X के चारों ओर A (`table_rh`), A की कोई ट्रैवल सीमा नहीं बताई गई, `nose_to_axis` 457.6 mm | टेबल A। `haas.cps` के साथ जोड़ी बनती है, जो A को इंडेक्स करता है और ऑपरेशन के भीतर घूमने वाला A भी पोस्ट करता है (`G93`)। फ़ाइल में A की दर 4500 डिग्री प्रति मिनट बताई गई है। सादी 3-अक्ष मशीन `haas-vf2.mch` (Haas VF-2) है। |
| `tilthead.mch` (टिल्ट-हेड 5-अक्ष) | X के चारों ओर A और Y के चारों ओर B, प्रत्येक -120 से 120 डिग्री तक, जिन पर हेड लगा है | हेड-हेड टिल्ट। इस सेट की 5-अक्ष मशीन। |
| `ac-trunnion-mach4.mch` (AC ट्रनियन 5-अक्ष (Mach4, उदाहरण)) | X के चारों ओर A, -120 से 30 डिग्री तक, जिस पर Z के चारों ओर C लगा है, -720 से 720 डिग्री तक | `mach4.cps` के लिए टेबल-टेबल ट्रनियन, जिसमें टूल-टिप कंट्रोल नहीं है। यह एक उदाहरण है: हर संख्या मनगढ़ंत है, इसलिए ट्रैवल, A पिवट और C ऑफ़सेट को अपनी मशीन के मापे गए मानों से बदलें। |
| `millturn.mch` (मल्टीटास्किंग 5-अक्ष) | Z के चारों ओर C, -360 से 360 डिग्री तक | मिल-टर्न (लाइव टूलिंग); C अक्ष कुछ भी टिल्ट नहीं करता। |

अपनी मशीन फ़ाइल में रोटरी जोड़ने के लिए [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) का पालन करें: रोटरी घटक को उसकी `axis` दिशा, डिग्री में उसके `travel`, और (वर्क को घुमाने वाली टेबल के लिए) उसके `nose_to_axis` के साथ बताएँ।

## संबंधित पेज

- Tormach 770MX और microARC 4 पर एक पूरा इंडेक्स्ड जॉब, मॉडल से लेकर पोस्ट किए गए प्रोग्राम तक, [आपका पहला 4-अक्ष पार्ट](@/guide/getting-started/first-4axis-part.md) में है।
- उसी मशीन पर एक निरंतर जॉब, मॉडल से लेकर पोस्ट किए गए प्रोग्राम और एयर कट तक, [आपका पहला निरंतर 4-अक्ष प्रोग्राम](@/guide/getting-started/first-continuous-4axis-part.md) में है।
- मल्टी-अक्ष ऑपरेशनों का हर ऑपरेशन के अनुसार संदर्भ [मल्टी-अक्ष ऑपरेशन](@/guide/multi-axis/operations-multiaxis.md) में है।
- सेटअप और ऑपरेशनों के लिए हर मशीन प्रकार का क्या अर्थ है, यह [मशीन के प्रकार](@/guide/check-and-post/machines.md) में है।
- यदि कोई पोस्ट अस्वीकार हो जाए, तो [अस्वीकृति को पढ़ना](@/guide/reference/refusals.md) देखें।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
