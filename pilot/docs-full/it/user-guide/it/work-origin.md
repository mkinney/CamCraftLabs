> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Dove si trova l'origine pezzo e come modificarla

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

Ogni piazzamento ha una sola origine del sistema di coordinate pezzo (WCS). È il punto che il programma chiama X0 Y0 Z0 e il punto che si azzera a contatto sulla macchina. Se il punto zero della macchina e l'origine di CamCraft non sono lo stesso punto, il programma taglia nel posto sbagliato, per esempio eseguendo un taglio a vuoto sopra il pezzo. Controllarla prima del primo taglio.

## Dove CamCraft indica la posizione dell'origine

- **La pagina WCS** (fare clic nel browser sulla riga **WCS**, il sistema di coordinate pezzo del piazzamento). La riga sotto l'intestazione dice a parole dove si trova l'origine, per esempio `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Il foglio di piazzamento** riporta le stesse parole nella riga `origin:`, sotto i valori del sistema di coordinate pezzo (WCS).
- **La finestra grafica** disegna l'origine come la terna di assi del sistema di coordinate pezzo (WCS).

Le parole descrivono l'origine rispetto al parallelepipedo del grezzo, oppure rispetto agli ingombri del modello quando non c'è un grezzo. Sinistra e destra seguono X, fronte e retro seguono Y (l'operatore sta sul fronte, a -Y), e basso e alto seguono Z. Un'origine che non si trova su un vertice, sul centro di uno spigolo o nel centro del parallelepipedo è indicata invece con le distanze dal lato sinistro, dal fronte e dalla sommità del parallelepipedo.

Le parole indicano sempre il grezzo così come si trova sulla tavola della macchina, visto dal fronte della macchina. Questo vale per un piazzamento in cui il pezzo è allineato o ribloccato (capovolto o ruotato), e anche con un'origine pezzo ruotata: il parallelepipedo del grezzo è collocato sulla tavola, e la rotazione dell'origine cambia gli assi del programma, non il vertice su cui si trova il punto zero.

L'origine di un nuovo piazzamento coincide con l'origine globale finché non la si posiziona.

## Come modificarla

Nella pagina del sistema di coordinate pezzo (WCS), procedere in uno di questi modi:

- fare clic su uno dei nove punti **Anchor on** (dopo aver scelto il relativo livello Z): l'origine viene posizionata immediatamente; oppure
- digitare i valori dell'origine in **X / Y / Z origin** e gli angoli, quindi fare clic su **Set origin** in fondo alla pagina, accanto a **Close**. Il pulsante è disattivato quando non c'è alcun valore digitato in attesa di essere applicato.

Finché i valori digitati non sono ancora applicati, il piè di pagina mostra **Origin not applied**. La chiusura della pagina non li applica. Le rotazioni di un quarto di giro e **Level** vengono applicate immediatamente.

Il menu a discesa dello spostamento origine (G54-G59) sotto la pagina sceglie soltanto la parola scritta dal post. Non sposta l'origine.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
