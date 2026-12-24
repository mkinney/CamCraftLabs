> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour na celém modelu

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Operace **2D Contour** bez vybraných ploch nebo hran vede řez kolem celé součásti. Když se součást pod Top Z rozšiřuje směrem ven (osazení, schod, zkosení), obrys sleduje každou nižší, širší obrysovou linii dolů až k Bottom Z.

## Nová obrysová linie se obrábí postupně od Top Z dolů

Operace obrys nezná obrysovou linii polotovaru. Předpokládá, že materiál vně součásti sahá až k Top Z, nebo až k horní ploše polotovaru, když polotovar přesahuje nad Top Z. Obrysová linie, která sahá vně všech dříve provedených řezů, se řeže od Top Z dolů, vždy po jedné hloubce řezu. První průchod nové obrysové linie nikdy není zanořen v materiálu na úrovni, kde se tato linie objevuje.

## Tenký proužek u zkosení, které se rozšiřuje jen pomalu

Obrysová linie, která sahá méně než 0.05 mm vně dříve provedených průchodů, se neobrábí postupně od Top Z. Řeže se jen na své vlastní úrovni. Tento průchod zároveň jedním řezem odřeže i tenký proužek vně dřívějších průchodů, v celé výšce od Top Z dolů až k průchodu.

K tomu dochází u zkosení, které se rozšiřuje jen pomalu, nebo u mírného úkosu: každé hloubkové pásmo se pak rozšíří o méně než 0.05 mm. Změřený případ: kruhové zkosení, které se rozšiřuje o 0.02 mm na každý mm hloubky, při hloubce řezu 2 mm zanechává proužky široké 0.04 mm. Poslední pásmo řeže svůj proužek o výšce 20 mm, od Top Z dolů až k Bottom Z.

Radiální záběr takového řezu je menší než 0.05 mm, jako u lehkého dokončovacího průchodu, ale po celé délce břitu, která je v řezu. Pokud to váš nástroj nebo materiál nesnese, použijte menší hloubku řezu, nebo zkosení obrobte řezem v samostatné operaci.

## Poznámky, které vypisuje operace obrys

- "the outline changes between Z a and Z b but has no floor level there" (obrysová linie se mezi Z a a Z b mění, ale nemá tam úroveň dna): stěna mezi dvěma hloubkovými pásmy nemá žádnou úroveň, na které by nástroj mohl stát mimo součást. Tato stěna se neřeže. Použijte menší hloubku řezu.
- "the ring at (x, y) has no floor level between Z a and Z b" (prstenec v (x, y) nemá mezi Z a a Z b úroveň dna): totéž pro jednu obrysovou linii pásma, které řeže jiné obrysové linie.
- "stock stays near (x, y) between the sweeps of two outlines" (u (x, y) zůstává polotovar mezi průjezdy dvou obrysových linií): operace obrys neodstraní polotovar mezi průchody kolem dvou obrysových linií.
- "levels below skipped" (nižší úrovně přeskočeny): obrysová linie končí na plném materiálu součásti a žádné pozdější pásmo neřeže úrovně pod ní. Kde nelze součást protnout řezovou rovinou, operace obrys se tam místo toho zastaví s hlášením, které dané místo jmenuje. Díra, která se směrem dolů zužuje, takovou poznámku nevyvolá: užší díra se řeže v dalším pásmu.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
