+++
title = "Glosario"
description = "O que significan os termos de CamCraft, coas palabras que usa a aplicación e coa páxina da guía que trata cada un."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Cada entrada di como usa CamCraft o termo e ten unha ligazón á páxina da guía que o trata a fondo. Os termos aparecen por orde alfabética.

**Adaptativo.** Un tipo de operación de fresado 2D que fai o desbaste dunha área en pasadas adaptativas, e tamén unha das estratexias de 3D Pocket. Consulte [Operacións](@/guide/operations/_index.md).

**Capacidades.** A máscara que un posprocesador `.cps` declara no seu manifesto: 1 para fresado e 2 para torneadura. Un posprocesador que non declara ningunha máscara considérase que non tornea, de modo que CamCraft nunca adiviña o que entende un dialecto. Consulte [Posprocesado](@/guide/check-and-post/posting.md#post-processors).

**Peza en bruto herdada.** O material que deixa un amarre. Un amarre posterior pode tomalo como orixe da súa peza en bruto en lugar da peza en bruto inicial, de modo que a verificación e o mecanizado do material restante ven o material xa retirado. Os novos amarres tamén poden herdar a peza en bruto e o cero peza do amarre activo. Consulte [Amarres](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Colisión.** Un movemento que golpea un útil de suxeición. O posprocesador comproba todo o programa en busca de colisións e rexeita escribilo cando un movemento choca cun. Consulte [Posprocesado](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Datos CL.** Datos de localización do cortador (cutter location): a lista neutra de posicións da ferramenta que produce o CAM antes de que calquera posprocesador a converta en código G. Consulte [Do modelo á máquina](@/guide/model-to-machine.md#the-five-steps).

**Dialecto.** A variante propia de código G do control numérico, que escribe un script de posprocesador. A páxina Post ofrece os dialectos polo seu nome. Consulte [Posprocesado](@/guide/check-and-post/posting.md#post-processors).

**Proba en baleiro.** Executar un programa sen cortar material (un corte en baleiro), para atopar alarmas e movementos erróneos con seguridade. Consulte [Do modelo á máquina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un conversor independente de ficheiros CAD nativos a deseños de SolidCraft (`.sc`). Non é parte de CamCraft. Consulte [Do modelo á máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Xerar.** Calcula a traxectoria da ferramenta dunha operación e compróbaa. Unha xeración que non pode crear unha traxectoria segura detense cunha mensaxe que nomea o axuste ou a xeometría que causa o fallo, e nunca deixa unha traxectoria parcial. Consulte [Operacións](@/guide/operations/_index.md#generating).

**Corte non desexado (gouge).** Material retirado da peza onde o programa fai un corte dentro do modelo. O posprocesador rexeita un programa cun corte non desexado, e Deviate mostra onde está. Consulte [Interpretar un rexeitamento](@/guide/reference/refusals.md#common-post-refusals).

**Portaferramentas.** O portaferramentas que suxeita a ferramenta de corte. O perfil dun portaferramentas debúxase no editor de ferramentas ou tómase da biblioteca de portaferramentas, e un portaferramentas que golpea a peza márcase cunha advertencia na operación. A guía ofrece os detalles en [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Corpo do portaferramentas.** O corpo do portaferramentas, a sección por riba da súa punta que debuxa a lapela Body do editor de ferramentas. Compróbase contra a peza igual que o resto do portaferramentas. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Ferramentas motorizadas.** Unha ferramenta accionada na torreta dun torno ou dunha máquina que fresa e tornea. Cando unha traxectoria indica ángulos C do fuso, trátase dun traballo con ferramenta motorizada: a palabra S acciona a ferramenta motorizada, e a peza xira só en C. Consulte [Amarres](@/guide/set-up/setups.md#machines).

**MCP.** O Model Context Protocol. `camcraft-cli mcp` ofrece CamCraft como servidor MCP, de modo que un axente de IA pode manexalo sen interface gráfica mediante os mesmos comandos que se poden desfacer e que usa a xanela. Consulte [Posprocesado](@/guide/check-and-post/posting.md#headless-posting).

**Fresado-torneadura (mill-turn).** En CamCraft, un torno (un centro de torneadura multitarefa) que ademais pode fresar con ferramentas motorizadas, normalmente nun eixe C, de modo que fai fresado e torneadura nun só amarre. Mill-turning no grupo Setup mostra os grupos de operacións tanto de fresado como de torneadura. A máquina incorporada é `millturn.mch` (Multitasking 5-axis). Ás veces úsase a mesma palabra para a torneadura nunha fresadora, que é un amarre distinto: consulte esa entrada. Consulte [Amarres](@/guide/set-up/setups.md#machines).

**Modelo.** Unha malla 3D, un ficheiro STEP ou un deseño de SolidCraft importado (STL, OBJ, STEP, `.sc` ou `.solidcraft`) que describe a peza. Impórteo con **File > Import model…**. Consulte [Primeira execución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Ficheiro nativo.** O ficheiro propio dun programa CAD (`.f3d`, `.sldprt`), co seu historial de operacións editable. CamCraft non o abre: exporte a STEP, ou convértao con Dutchman. Consulte [Do modelo á máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operación.** Un paso de mecanizado: unha ferramenta, unha área que cortar e o modo de facer o corte, que se definen nas súas lapelas Geometry, Heights, Passes (pasadas), Lead in / Lead out, Feeds (avances) e (nalgúns tipos) Machine. Consulte [Operacións](@/guide/operations/_index.md).

**Peza.** A peza física que se está a mecanizar. Os modelos descríbena, o corte faise na peza en bruto para obtela, e Deviate compara a peza en bruto mecanizada con ela. Consulte [Primeira execución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Posprocesador.** Un script `.cps` que converte as operacións no programa NC dun control numérico concreto. Un amarre escolle o seu posprocesador na páxina Post, ou carga un propio con **Load post (.cps)**. Consulte [Posprocesado](@/guide/check-and-post/posting.md#post-processors).

**Fidelidade reducida.** Un modelo STEP importado cunha malla máis grosa da que promete o importador. A páxina do modelo sinálao, e o control previo do programa rexeita posprocesar baseándose en veredictos que non pode garantir ata que o modelo se importe de novo cun orzamento de facetas STEP maior. Consulte [Primeira execución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Rexeitamento.** CamCraft négase a realizar unha acción que non pode facer segura. Un posprocesado, un cambio ou unha xeración rexeitados non escriben nada e nomean o motivo; non é un fallo do programa. Consulte [Interpretar un rexeitamento](@/guide/reference/refusals.md).

**Material restante.** O material que aínda queda sen cortar despois das operacións anteriores, e a partir do cal traballan as operacións posteriores e o mecanizado do material restante. **Frame rest** leva a vista ao peor punto sen cortar. Consulte [Operacións](@/guide/operations/_index.md#checking).

**Amarre.** Unha forma de suxeitar a peza nunha máquina: a súa peza en bruto, cero peza, máquina, posprocesador, útiles de suxeición, ferramentas e operacións. Consulte [Amarres](@/guide/set-up/setups.md).

**Folla de mecanización.** Unha páxina de texto para un amarre que enumera as súas ferramentas na orde de cambio, coas lonxitudes de corte e de avance rápido e o tempo estimado. **Export setup sheets…** escribe estas follas; o posprocesado non. Consulte [Amarres](@/guide/set-up/setups.md#setup-sheets).

**Bloque a bloque.** Un modo do control numérico que executa unha liña e despois agarda. É a forma segura de percorrer paso a paso un programa novo. Consulte [Posta a proba](@/guide/fundamentals/proving-out.md).

**Desactualizada.** Unha operación cuxa traxectoria da ferramenta xa non se corresponde cos seus datos de entrada: o modelo, a peza en bruto, a ferramenta, o cero peza ou os seus propios axustes cambiaron despois de xerala. Unha operación desactualizada bloquea o posprocesado ata que se xere de novo. Consulte [Operacións](@/guide/operations/_index.md#generating).

**Profundidade de pasada.** A profundidade de corte por pasada ao longo do eixe da ferramenta, un axuste da lapela Passes. Consulte [Operacións](@/guide/operations/_index.md#the-settings-tabs).

**Distancia lateral entre pasadas.** A distancia lateral entre pasadas contiguas, un axuste da lapela Passes. Auto aplica a lei da crista entre pasadas nos tipos de operación que a ofrecen. Consulte [Operacións](@/guide/operations/_index.md#the-settings-tabs).

**Voo da ferramenta.** A lonxitude desde a punta da ferramenta ata a cara frontal do portaferramentas: a parte con rañuras máis o mango, que se mostra no perfil de portaferramentas da ferramenta. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md#holders-and-profiles).

**Peza en bruto.** O bloque en bruto do que se corta a peza: unha caixa, un cilindro ou unha copia dun modelo, que se define con **Stock** no grupo Setup. Ao verificar e ao simular, o corte faise nel. Consulte [Amarres](@/guide/set-up/setups.md).

**Material en exceso.** Material que se deixa na peza para que o retire unha operación posterior, definido como **Stock to leave** na lapela Passes (pasadas). Consulte [Operacións](@/guide/operations/_index.md#the-settings-tabs).

**Número de ferramenta.** O número `T` que chama un programa (tamén chamado número de aloxamento). Debe coincidir coa ferramenta cargada nese lugar da máquina e coa fila da ferramenta na táboa de ferramentas do control numérico. Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

**Corrector de ferramenta.** A lonxitude (`H`) e o raio (`D`) medidos dunha ferramenta, gardados no control numérico baixo o seu número de ferramenta. Consulte [Do modelo á máquina](@/guide/model-to-machine.md#at-the-machine).

**Fuso da ferramenta.** O fuso que fai xirar a ferramenta de corte, a diferenza do fuso da peza, que leva o prato. O S dun posprocesador de fresado é o que o goberna. Véxase [Amarres](@/guide/set-up/setups.md#machines).

**Traxectoria da ferramenta.** Os movementos da ferramenta de corte que unha operación xera e garda na caché da propia operación. **Paths** mostra á vez todas as traxectorias gardadas na caché. Véxase [Operacións](@/guide/operations/_index.md#generating).

**Torneadura nunha fresadora.** Unha fresadora usada como torno: a peza xira no fuso da fresadora, as ferramentas de torno van colocadas na mesa e cada ferramenta ten o seu propio traslado de orixe. Nalgúns talleres tamén chaman a isto "mill-turn", pero non é o tipo Mill-turn de CamCraft (ferramentas rotativas con motor nun torno). CamCraft ten para isto un modo de peza no fuso nun amarre de fresadora, que só se configura a través de MCP. Aínda non se comproban as colisións da punta da pinza nin das ferramentas veciñas da mesa: comprobe vostede mesmo esas folguras.

**Verificar.** A comprobación de todo o programa antes de escribilo: a peza en bruto simulada non ten ningún corte non desexado da ferramenta, ningún movemento golpea un útil de suxeición e ningún movemento supera un límite declarado pola máquina montada. Véxase [Posprocesado](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** O sistema de coordenadas da peza no que está escrito o programa. Cada amarre ten o seu, e o posprocesador denomínao de G54 a G59. Véxase [Amarres](@/guide/set-up/setups.md#work-offset).

**Traslado de orixe.** A colocación do WCS sobre a peza en bruto, que se define con **Origin** no grupo Setup. As alturas medidas desde o traslado de orixe len o traslado do amarre. Véxase [Amarres](@/guide/set-up/setups.md#work-offset).

**Fuso da peza.** O fuso que leva o prato nun torno ou nunha máquina que fresa e tornea. Unha sección de torneadura ábrese nel, e unha velocidade de rpm constantes (G97) superior á que admite o prato do amarre rexéitase en vez de limitarse. Véxase [Amarres](@/guide/set-up/setups.md#machines).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
