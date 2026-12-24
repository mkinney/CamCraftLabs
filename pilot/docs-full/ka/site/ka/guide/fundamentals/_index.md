+++
title = "CAM-ის საფუძვლები"
description = "დამუშავების ძირითადი სირთულეები, რომლებიც კარგი პროგრამის უკან დგას, და რას აკეთებს CamCraft თითოეულთან დაკავშირებით."
sort_by = "weight"
weight = 8
+++

> **მუშაობა მიმდინარეობს.** ეს თარგმანის საცდელი ვერსიაა და არა ოფიციალური დოკუმენტაცია. ნამდვილი დოკუმენტაციისთვის გადადით მისამართზე <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> ეს გვერდი მანქანური თარგმანია. ის ჯერ არცერთ მშობლიურ ენაზე მოლაპარაკეს არ შეუმოწმებია. თუ ის განსხვავდება ინგლისური გვერდისგან, სწორია ინგლისური გვერდი. ამ ენის საამქრო ტერმინები ნაკლებად სანდოა, ვიდრე სხვა ენებისა.

ტრაექტორია მხოლოდ იმდენად კარგია, რამდენადაც მის უკან მდგომი დამუშავების გადაწყვეტილებები. ეს გვერდები ზოგადი დამუშავების ტერმინებით ხსნის სირთულეებს, რომლებსაც ყოველი CAM სამუშაო აწყდება, შემდეგ კი პირდაპირ ამბობს, რას აკეთებს CamCraft თითოეულთან დაკავშირებით: რომელი პარამეტრი პასუხობს მას, რას ამოწმებს პროგრამის გამშვები ჭიშკარი და რა რჩება თქვენზე ჩარხთან.

პრინციპები დამუშავების ზოგადი ცოდნაა: სტანდარტული ფორმულები და ჩვევები, რომლებსაც საამქრო თაობიდან თაობას გადასცემს. ეს მიწოდებისა და სიჩქარის ცხრილები არ არის. CamCraft არ იცნობს თქვენს ჩარხს, მასალის პარტიას ან სამარჯვს, ამიტომ, სადაც გვერდი ამბობს „შეამოწმეთ“, შემოწმება თქვენზეა. სადაც CamCraft-ს რაიმესთვის ფუნქცია არ აქვს, გვერდი ამას ამბობს.

1. [მიწოდებები და სიჩქარეები](@/guide/fundamentals/feeds-and-speeds.md)
2. [ინსტრუმენტის შერჩევა და შვერი](@/guide/fundamentals/tool-selection.md)
3. [ტრაექტორიის სტრატეგია](@/guide/fundamentals/toolpath-strategy.md)
4. [სიხისტე, ვიბრაცია და ჩაღუნვა](@/guide/fundamentals/rigidity.md)
5. [ბურბუშელას გამოტანა და გამაგრილებელი სითხე](@/guide/fundamentals/chips-and-coolant.md)
6. [ზედაპირის სისუფთავე და დაშვება](@/guide/fundamentals/surface-finish.md)
7. [პროგრამის საცდელი შემოწმება](@/guide/fundamentals/proving-out.md)
8. [პოსტპროცესორისა და ჩარხის თავისებურებები](@/guide/fundamentals/post-and-machine.md)

## სახელმძღვანელოს დაკავშირებული გვერდები

ამ თემებს საკუთარი გვერდები აქვს. საფუძვლების გვერდები მათ მოკლედ აჯამებს და გამეორების ნაცვლად ბმულს იძლევა:

- [ოპერაციების თანამიმდევრობა](@/guide/check-and-post/order-of-operations.md)
- [ნამზადის დამაგრება და სამარჯვები](@/guide/set-up/workholding.md)
- [ჩარხის ტიპები](@/guide/check-and-post/machines.md)
- [მრავალღერძიანი ოპერაციები](@/guide/multi-axis/operations-multiaxis.md)
- [ერთეულები და კოორდინატები](@/guide/reference/units-and-coordinates.md)
- [გავრცელებული სამუშაო პროცესები](@/guide/getting-started/workflows.md)
- [პრობლემების მოგვარება](@/guide/reference/troubleshooting.md)
- [ტერმინთა ლექსიკონი](@/guide/reference/glossary.md)
- [ოპერაციები](@/guide/operations/_index.md), [მომართვები](@/guide/set-up/setups.md), [პოსტირება](@/guide/check-and-post/posting.md) და [უარის შეტყობინების წაკითხვა](@/guide/reference/refusals.md)

---

**შემოგვთავაზეთ ცვლილება:** [გაასწორეთ თარგმანი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ka%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ან [გაასწორეთ ინგლისური ტექსტი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ka%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
