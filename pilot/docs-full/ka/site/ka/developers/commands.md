+++
title = "ბრძანებები და გაუქმება"
description = "დოკუმენტის ყოველი ცვლილება გაუქმებადი ბრძანებაა."
weight = 2
+++

> **მუშაობა მიმდინარეობს.** ეს თარგმანის საცდელი ვერსიაა და არა ოფიციალური დოკუმენტაცია. ნამდვილი დოკუმენტაციისთვის გადადით მისამართზე <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> ეს გვერდი მანქანური თარგმანია. ის ჯერ არცერთ მშობლიურ ენაზე მოლაპარაკეს არ შეუმოწმებია. თუ ის განსხვავდება ინგლისური გვერდისგან, სწორია ინგლისური გვერდი. ამ ენის საამქრო ტერმინები ნაკლებად სანდოა, ვიდრე სხვა ენებისა.

## ყველაფერი ბრძანებაა

დოკუმენტის ცვლილება არასოდეს არის UI-დან ველში პირდაპირი ჩაწერა. ის არის **ბრძანება**: მნიშვნელობა, რომელმაც იცის, როგორ გამოიყენოს საკუთარი თავი ECS სამყაროზე და როგორ შეაბრუნოს საკუთარი თავი ზუსტად.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

ისტორია (`History` ფაილში `crates/app/src/commands/mod.rs`) შესრულებული ბრძანებების გაუქმება/გამეორების ხაზოვანი სტეკია და ის არის ჭეშმარიტების ერთადერთი წყარო იმისა, თუ რა შეუძლია გაუქმებას (Ctrl+Z, macOS-ზე Cmd+Z) და გამეორებას (Ctrl+Y, macOS-ზე Cmd+Y). ახალი ბრძანების შესრულება გამეორების სტეკს ასუფთავებს. ისტორია ასევე აკონტროლებს სიღრმეს ბოლო შენახვის მომენტში, ამიტომ შენახულ წერტილამდე გაუქმებისას დოკუმენტი კვლავ შეუცვლელად ითვლება.

მაგალითები: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. ხედის დროებითი მდგომარეობა (კურსორის მიტანა, კამერა, გადათრევის წინასწარი ჩვენება, სიმულაციის დაკვრის პოზიცია) immediate-mode პრინციპით მუშაობს და არ უქმდება.

## შემოწმება შექმნისას

ბრძანება შესატან მონაცემებს აგებისას ამოწმებს და არა შესრულებისას. არასწორად აღწერილი ნამზადი, მომართვის ცარიელი სახელი ან ცვლილება, რომელიც არაფერს ცვლის, უარყოფილია `CommandError` შეცდომით, რომელშიც პრობლემაა დასახელებული. ამიტომ ცუდი მონაცემები ისტორიაში არასოდეს ხვდება, ხოლო `apply` / `invert` მარტივი ჩაწერებია, რომლებიც შუა გზაში ვერ ჩავარდება.

## ბრძანებებს MCP ინსტრუმენტი მოჰყვება

`camcraft-cli mcp` უშვებს Model Context Protocol-ის სერვერს, რომელიც AI აგენტს CamCraft-ის მართვის საშუალებას აძლევს; მისი ინსტრუმენტები (`crates/app/src/mcp/`-ში) იმავე გაუქმებად ბრძანებებს იძახებს, რომლებსაც GUI იყენებს. როგორ გაუშვათ და გამოიყენოთ იგი, აღწერილია [AI აგენტების (MCP) სახელმძღვანელოში](@/guide/automate/mcp.md). pull request, რომელიც მომხმარებლისთვის განკუთვნილ ბრძანებას ამატებს, მის MCP ინსტრუმენტსაც ამატებს ან მისთვის შემდგომ issue-ს ხსნის.

## წაშლა ყველაფერს ათავისუფლებს

ერთეულის (entity) წაშლა ათავისუფლებს მასთან დაკავშირებულ ყველა რესურსს, მაგალითად, წაშლილი ოპერაციის ქეშში შენახულ ინსტრუმენტის ტრაექტორიასა და ნარჩენი მასალის პოლიგონურ ბადეებს. რესურსის გაჟონვა კრიტიკულ ხარვეზად ითვლება.

---

**შემოგვთავაზეთ ცვლილება:** [გაასწორეთ თარგმანი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ka%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ან [გაასწორეთ ინგლისური ტექსტი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ka%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
