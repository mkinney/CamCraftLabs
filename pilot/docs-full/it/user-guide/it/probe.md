> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Lavorazione Probe (con tastatore): dove ogni post conserva il risultato

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

La lavorazione Probe tocca il pezzo con un tastatore e lo misura. In modalità **Bore** e **Boss** misura il centro della feature in X e Y, e anche l'errore di diametro in X e Y: la larghezza misurata meno il diametro nominale, nell'unità del programma (mm o pollici). Un errore positivo significa che la feature è più grande del nominale, un errore negativo che è più piccola.

Il programma conserva ogni valore in un parametro del controllo numerico. La tabella riporta i parametri per ogni post. Su un foro o un risalto, gli scostamenti del centro sono i primi due parametri (X, poi Y) e gli errori di diametro sono i due successivi.

| Post | Scostamento del centro X, Y | Errore di diametro X, Y | Dove si leggono i valori |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Una riga `DEBUG` per ogni valore, senza arresto |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Una riga `DEBUG` per ogni valore, senza arresto |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Solo misura: li indica l'arresto `#3006` |
| Haas | `#190`, `#191` | `#192`, `#193` | Solo misura: li indica l'arresto `#3006` |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Solo misura: li indica l'arresto `#3006` |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Solo misura: li indica l'arresto `#3006` |
| Mazak | `#190`, `#191` | `#192`, `#193` | Solo misura: li indica il commento di arresto prima di `M00` |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Solo misura: li indica il `MSG` prima di `M0` |

- Nel post Haas il primo parametro è l'opzione del post `probeResultVar` (190 se non è impostata). Gli errori di diametro seguono gli scostamenti: con `probeResultVar` 500 sono `#502` e `#503`. Un valore che finirebbe fuori dalle variabili comuni (`#100`-`#199`, `#500`-`#999`) o su una variabile di scatto viene rifiutato quando si esegue il post.
- I controlli numerici in stile Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) e il Siemens 840D mostrano un messaggio solo con un arresto. Quando la lavorazione imposta un'origine pezzo, il programma non si arresta per i valori: leggere i parametri nella pagina delle variabili del controllo numerico.
- L'errore di diametro viene solo riportato. Non è sottoposto a una verifica di tolleranza e non modifica un'origine pezzo né una correzione utensile.
- Una scanalatura o un rettangolo misurato su un solo asse ha un solo scostamento e un solo errore di diametro: su una scanalatura in Y sono `#190` e `#191`.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
