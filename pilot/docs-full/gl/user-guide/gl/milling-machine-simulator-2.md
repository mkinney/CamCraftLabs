> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Probas en Milling Machine Simulator 2 (simulador de fresado)

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

O xogo Milling Machine Simulator 2 (simulador de fresado) ten unha "Five-axis CNC mill" (fresadora CNC de cinco eixes): unha fresadora horizontal coa disposición dunha Grob G550. CamCraft ten un ficheiro de datos da máquina para ela e posprocesa os seus programas co posprocesador Fanuc. Esta guía explica como posprocesar un programa, como executalo no xogo a primeira vez e que comprobar. O traballo é a incidencia #7522. Cóntenos alí o que vexa.

CamCraft aínda non se probou co xogo. Considere que cada programa está sen probar ata que execute o kit de corte en baleiro que se describe máis abaixo.

## A máquina

- **Ficheiro de datos da máquina:** `Horizontal 5-axis A/B (G550-style, MMS2)` na biblioteca de máquinas (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Eixes:** o fuso é horizontal, ao longo de Z. X é horizontal e Y vai cara arriba. A mesa está montada sobre un brazo basculante (A, arredor de X, de -45 a +225 deg). A mesa xiratoria (B) vai sobre o brazo e xira sen límite.
- **En A0 B0 a mesa mira cara arriba.** Nesa posición, B xira arredor da liña vertical (Y). En A90 a cara da mesa mira cara ao fuso.
- **Percorridos:** X 510, Y 825, Z 1350 mm (os números que mostra o xogo).
- **Control numérico:** código G de estilo Fanuc con control do punto central da ferramenta en 5 eixes (`G43.4`). O programa indica a punta da ferramenta no cero peza, e o control numérico xira A e B e move X, Y e Z para que a punta se manteña na traxectoria. O xogo define o cero peza en A0 B0.

Os valores que non se coñecen están marcados como EXAMPLE no ficheiro de datos da máquina, ou non se indican (véxase "Preguntas abertas").

## Preparar o traballo en CamCraft

1. **Máquina:** seleccione `Horizontal 5-axis A/B (G550-style, MMS2)` para o amarre. O seu posprocesador é `Fanuc`.
2. **Opción do posprocesador:** nas opcións do posprocesador Fanuc (grupo "Behavior"), axuste **Tool offset words** a **Mounted tool**. O xogo toma a lonxitude e o raio da ferramenta que está no fuso, polo que o posprocesador escribe entón `G43`, `G43.4` e `G41`/`G42` sen ningunha palabra `H` nin `D`. Con esta opción, o posprocesador rexeita a compensación de desgaste: o xogo aplica o raio completo da ferramenta. Desde a liña de comandos: `--option toolOffsetWords=mounted`.
3. **Cero peza (WCS):** os X, Y e Z do programa deben ser os do xogo en A0 B0. Oriente o WCS do amarre de maneira que:
   - o X do WCS vaia ao longo do X da máquina (de esquerda a dereita cando está de fronte á mesa);
   - o Y do WCS apunte cara arriba, saíndo da cara da mesa (nunha peza modelada con Z cara arriba, o Y do WCS é o +Z do modelo);
   - o Z do WCS apunte desde a peza cara ao fuso (horizontal).

   Comprobe o triedro do WCS na xanela gráfica antes de posprocesar. Á cara superior dunha peza accédese entón en A90. Unha operación de 3 eixes en A0 B0 fai o corte na cara da peza que mira cara ao fuso.
4. **Orixe:** coloque a orixe do WCS sobre o eixe B (o centro da mesa xiratoria) onde sexa posible, por exemplo no centro da cara superior da peza en bruto. A comprobación de indexado propia de CamCraft supón que as liñas dos eixes A e B pasan pola orixe. A saída `G43.4` non depende diso: o xogo mantén a punta en relación co cero peza que vostede define.

## Posprocesar

Posprocese como é habitual e garde o programa como un ficheiro `.nc`. O programa:

- comeza con `%` e un número `O`, e escribe `G21` (mm);
- activa `G43.4` antes do primeiro movemento inclinado, e escribe A e B nos bloques `G00`/`G01`; o avance está en mm/min (`G94`);
- escribe os ángulos A e B da máquina (un A positivo xira a cara da mesa cara ao fuso, véxase "Preguntas abertas");
- deixa que B pase de 360 deg: B toma o camiño máis curto desde o último ángulo, de modo que unha pasada que cruza B 180 continúa ata 190, non volve a -170;
- entre operacións, levanta Z con `G91 G28 Z0` e volve xirar A e B a cero. Cando B está en 270 ou 360 nese momento, xira cara atrás esa mesma cantidade coa Z levantada.

CamCraft rexeita posprocesar o seguinte, e nomea na mensaxe o que rexeita:

- un A fóra de -45..225 deg;
- un corte que xiraría A ou B moito máis do que cambia o seu eixe da ferramenta. Isto ocorre preto de A90, onde B non ten significado: se unha traxectoria pasa por riba da liña central da mesa coa ferramenta aliñada con esa liña, B debe xirar media volta nese punto. Debe dividir a traxectoria ou inclinar a ferramenta afastándoa da vertical;
- un ciclo fixo inclinado (`G81`-`G89` baixo `G43.4`).

## Cargalo no xogo

Copie o ficheiro `.nc` no cartafol desde o que o xogo le os seus programas e ábrao na fresadora de cinco eixes. O xogo mostra os bloques na súa pantalla.

## A primeira proba segura: o kit de corte en baleiro

Use primeiro os programas de `docs/tester-kits/horizontal-ab-5axis-mms2/`. Manteñen a punta a polo menos 10 mm dun cubo de 100 mm e nunca fan ningún corte. Lea o README dese cartafol para saber o que fai cada programa.

1. Coloque un cubo de 100 mm sobre a mesa, centrado no eixe B. Use unha ferramenta de como máximo 10 mm de diámetro e 80 mm de lonxitude.
2. En A0 B0, defina G54 no centro da cara superior do cubo. **Para a primeira execución, poña o Y de G54 100 mm máis alto que a cara.** Deste modo, todo se executa 100 mm por riba do cubo.
3. Execute `indexed_faces.nc` en **bloque a bloque** cos **axustes manuais (overrides) do avance e do avance rápido baixos**, se o xogo ten esas funcións. Observe cada bloque antes de iniciar o seguinte.
4. Cando a primeira execución saia ben, volva poñer o Y de G54 na cara e execute o programa de novo. Despois execute `tcp_cone.nc` do mesmo xeito.

## Que comprobar

- **O programa cárgase.** Infórmenos se o xogo rexeita `%`, a liña `O0001`, `G43 Z200.` sen `H`, ou calquera outro bloque. Indique a liña.
- **Sentido de +A.** No primeiro bloque `A90.`, a cara da mesa debe xirar cara ao fuso. Se xira afastándose del, deteña a execución: o signo de A no ficheiro de datos da máquina é incorrecto para o xogo.
- **Sentido de +B.** En `indexed_faces.nc`, o bloque `B90.` leva ata o fuso a cara do cubo que estaba en +X (en A0 B0). Se chega a cara -X, o signo de B é incorrecto.
- **Control do punto central da ferramenta.** En `tcp_cone.nc`, a punta debe permanecer nun mesmo punto mentres xiran A e B. En `indexed_faces.nc`, os catro cadrados por riba da cara superior (B0, B90, B180, B-90) deben quedar no mesmo lugar do cubo.
- **B continúa avanzando.** B sobe ata 270 nos laterais e ata 360 no cono. Non debe xirar cara atrás en 180.
- **Sen colisión.** CamCraft só comprobou o corpo da ferramenta contra o cubo. Non coñece a forma do brazo basculante, da mesa nin da carcasa do fuso. Vixíeos cando A se incline cara a -45 e cara a 90.

## O que CamCraft non comproba aquí

- `camcraft-sim` non pode ler programas con palabras A e B, polo que a simulación do material en bruto non se executa con eles. As probas do kit para probadores comproban o corpo da ferramenta contra o cubo cun modelo propio.
- A comprobación de máquina de CamCraft avalía o percorrido de A, a rama das articulacións de cada movemento, e X, Y e Z tal como os indica o programa (a punta no cero peza). Non avalía as posicións dos carros baixo `G43.4`: o xogo converte a punta en posicións dos carros, e CamCraft non sabe onde están os centros de rotación. Un programa que supera a comprobación aínda pode chegar a un límite dun carro no xogo.

## Preguntas abertas

Respóndaas en #7522. Cada resposta cambia o ficheiro de datos da máquina, e algunhas cambian o programa.

1. Onde está a liña do eixe A respecto do cero máquina, e onde está o centro da mesa B? A que altura está a parte superior da mesa por riba do centro de B?
2. En que sentido xira a mesa para +A e para +B?
3. Cales son as velocidades de avance rápido e o avance máximo de X, Y, Z (mm/min) e de A e B (deg/min)?
4. Onde se fai o cambio de ferramenta? Onde está o Z0 da máquina: é a posición de retracción, afastada da mesa?
5. O xogo rexeita ou ignora unha palabra `H` en `G43`/`G43.4` e unha palabra `D` en `G41`/`G42`?
6. A indicación de B volve comezar ao chegar a 360 deg, ou conserva un valor de varias voltas (por exemplo 720)?
7. Cal é a máxima velocidade de xiro do fuso, e cantos aloxamentos de ferramenta hai?
8. Acepta o xogo `%` e a liña do número `O` ao comezo do programa?

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
