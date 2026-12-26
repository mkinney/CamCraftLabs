+++
title = "ყველაფრის ხელახლა გენერირება აგენტიდან"
description = "პროგრამის ყველა ინსტრუმენტის ტრაექტორიის ხელახლა აგება MCP-ის მეშვეობით, გაუქმების ერთ ნაბიჯად."
weight = 4
+++

> **მუშაობა მიმდინარეობს.** ეს თარგმანის საცდელი ვერსიაა და არა ოფიციალური დოკუმენტაცია. ნამდვილი დოკუმენტაციისთვის გადადით მისამართზე <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> ეს გვერდი მანქანური თარგმანია. ის ჯერ არცერთ მშობლიურ ენაზე მოლაპარაკეს არ შეუმოწმებია. თუ ის განსხვავდება ინგლისური გვერდისგან, სწორია ინგლისური გვერდი. ამ ენის საამქრო ტერმინები ნაკლებად სანდოა, ვიდრე სხვა ენებისა.

[MCP სერვერთან](@/guide/automate/mcp.md) დაკავშირებულ აგენტს შეუძლია მთელი პროგრამის ხელახლა აგება, როგორც **Regenerate all** აკეთებს აპლიკაციაში:

```
generate { "all": true }
```

- პროგრამის ყველა ოპერაცია ხელახლა გენერირდება პროგრამის თანამიმდევრობით, აქტუალურია ის თუ არა.
- მთელი გამოძახება გაუქმების ერთი ნაბიჯია: ერთი `undo` აბრუნებს ყველა წინა შედეგს.
- უარყოფილი ოპერაცია გამოძახებას არ აჩერებს. შეცდომა ასახელებს თითოეულ უარყოფილ ოპერაციას, თითოს ცალკე სტრიქონზე, შემდეგ კი `generated: A, B` გენერირებული ოპერაციების ჩამონათვალით.
- `all`-ის მითითება `name`-თან ერთად შეუძლებელია. `all: false` იგივეა, რაც ჩვეულებრივი `generate`, რომელიც გამოტოვებს უკვე აქტუალურ ოპერაციებს.

**Headless** რეჟიმში (`camcraft-cli mcp`) გამოძახება სრულდება ფონურ პროცესში, ერთ ჯერზე ერთი ოპერაცია, და არაფერს წერს, სანამ ბოლო ოპერაცია არ დასრულდება:

- ამ გამოძახებისთვის გაგზავნილი `notifications/cancelled` დოკუმენტს ისეთს ტოვებს, როგორიც იყო.
- მისი შესრულების დროს გაკეთებული ცვლილება ან გაუქმება მთელ გამოძახებას აუქმებს (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- მისი შესრულების დროს მეორე `generate` უარყოფილია.

მიერთებულ რეჟიმში (`--connect`) გამოძახება სინქრონულად სრულდება.

---

**შემოგვთავაზეთ ცვლილება:** [გაასწორეთ თარგმანი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ka%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ან [გაასწორეთ ინგლისური ტექსტი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ka%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
