+++
title = "Lavorazioni a più assi"
description = "Lavorazioni a più assi indicizzate e simultanee: cosa fa CamCraft per ciascun tipo, come configurarle e cosa viene controllato."
sort_by = "weight"
weight = 5
+++

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

La lavorazione a più assi aggiunge assi rotativi ai tre assi lineari. Questa sezione tratta i quattro tipi di lavoro a più assi, cosa fa CamCraft per ciascuno, cosa si deve configurare e cosa viene controllato prima che un programma venga post-elaborato. Descrive il programma su `main` e dice chiaramente dove una funzione non esiste ancora.

| Tipo | Gli assi rotativi | Come lo chiama CamCraft | Pagina |
|---|---|---|---|
| 4 assi indicizzato (3+1) | Un asse rotativo ruota fino a un angolo fisso, poi si esegue il taglio a 3 assi | Un piano inclinato (3+2) con il solo angolo A | [Lavoro indicizzato](@/guide/multi-axis/indexed.md) |
| 5 assi indicizzato (3+2) | Due assi rotativi mantengono un orientamento fisso, poi si esegue il taglio a 3 assi | Un piano inclinato (3+2) con A e B | [Lavoro indicizzato](@/guide/multi-axis/indexed.md) |
| 4 assi in continuo | Un asse rotativo ruota durante il taglio | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 assi in continuo](@/guide/multi-axis/continuous-4-axis.md) |
| 5 assi simultanei | Tutti gli assi si muovono insieme | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 assi simultanei](@/guide/multi-axis/simultaneous-5-axis.md) |

Leggere prima [Macchine, cinematica e TCP](@/guide/multi-axis/machines-and-tcp.md): il file macchina montato decide cosa è consentito, e il post scelto decide se i movimenti inclinati vengono post-elaborati oppure no. L'elenco dei [controlli](@/guide/multi-axis/checks.md) indica cosa viene rifiutato e cosa genera solo un avviso.

## Macchine fornite con un asse rotativo

Tra i file macchina in `assets/machines/`, sei dichiarano un asse rotativo. Ogni altra macchina fornita è a 3 assi (o è un tornio).

| File macchina | Assi rotativi | Note |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + tavola rotativa) | A attorno a X, corsa da -360000 a 360000 gradi, nessun `nose_to_axis` | Una tavola. Si abbina a `doosan-dnm.cps`. Il catalogo non fornisce alcun valore naso-asse, quindi ogni lavorazione viene rifiutata finché il piazzamento non ne dichiara uno proprio (`SetSetupNoseToAxis`). La macchina semplice a 3 assi è `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A attorno a X, nessun limite di corsa dichiarato per A, `nose_to_axis` 10.6 pollici | Una tavola. Si abbina a `tormach.cps`, che indicizza A e genera in uscita un A che ruota all'interno di una lavorazione (`G93`). Il file dichiara per A una velocità di 360 gradi al minuto. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A attorno a X (`table_rh`), nessun limite di corsa dichiarato per A, `nose_to_axis` 457.6 mm | Una tavola. Si abbina a `haas.cps`, che indicizza A e genera in uscita un A che ruota all'interno di una lavorazione (`G93`). Il file dichiara per A una velocità di 4500 gradi al minuto. La macchina semplice a 3 assi è `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 assi a testa basculante) | A attorno a X e B attorno a Y, ciascuno da -120 a 120 gradi, che portano la testa | Inclinazione testa-testa. La macchina a 5 assi dell'insieme. |
| `ac-trunnion-mach4.mch` (5 assi con trunnion AC (Mach4, esempio)) | A attorno a X, da -120 a 30 gradi, che porta C attorno a Z, da -720 a 720 gradi | Trunnion tavola-tavola per `mach4.cps`, senza controllo della punta utensile. Un esempio: ogni numero è inventato, quindi sostituire le corse, il pivot di A e il disassamento di C con i valori misurati sulla propria macchina. |
| `millturn.mch` (multitasking a 5 assi) | C attorno a Z, da -360 a 360 gradi | Tornio-fresa (utensili motorizzati); un asse C non inclina nulla. |

Per aggiungere un rotativo al vostro file macchina, seguite [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): indicate il componente rotativo della macchina con la sua direzione `axis`, il suo `travel` in gradi e (per una tavola che fa ruotare il pezzo) il suo `nose_to_axis`.

## Pagine correlate

- Un lavoro indicizzato completo sulla Tormach 770MX con il microARC 4, dal modello al programma generato dal post, si trova in [Il vostro primo pezzo a 4 assi](@/guide/getting-started/first-4axis-part.md).
- Un lavoro in continuo sulla stessa macchina, dal modello al programma generato dal post e a un taglio a vuoto, si trova in [Il vostro primo programma a 4 assi in continuo](@/guide/getting-started/first-continuous-4axis-part.md).
- Il riferimento di ogni singola lavorazione a più assi si trova in [Lavorazioni a più assi](@/guide/multi-axis/operations-multiaxis.md).
- Il significato di ciascun tipo di macchina per i piazzamenti e le lavorazioni si trova in [Tipi di macchina](@/guide/check-and-post/machines.md).
- Se un post viene rifiutato, consultate [Leggere un rifiuto](@/guide/reference/refusals.md).

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28it%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28it%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=it&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
