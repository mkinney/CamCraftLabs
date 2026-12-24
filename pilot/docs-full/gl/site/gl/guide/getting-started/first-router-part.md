+++
title = "A súa primeira peza en router"
description = "Programe unha peza de taboleiro na Sienci AltMill 4x4 (grblHAL) e prepare a saída para os routers de taller RichAuto DSP A11."
weight = 5
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta guía percorre un traballo de router CNC en taboleiro, desde a configuración da peza en bruto ata un ficheiro `.nc` comprobado, co perfil de máquina **Sienci AltMill 4x4** de CamCraft e o posprocesador **grblHAL** integrado (`assets/posts/grblhal.cps`), e inclúe notas de taller para os routers **RichAuto DSP A11** con mando de man.

Proxecto que acompaña a guía no repositorio: `examples/first-router-part.camproj` (placa de soporte de `140 × 100 × 12 mm` centrada nunha peza en bruto de taboleiro de `200 × 160 × 12 mm`). Pode abrilo na aplicación con **Open**, ou executalo sen interface mediante a [guía da CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Percorrido guiado: dun debuxo 2D a un programa de router

As seccións seguintes percorren en detalle a peza do proxecto que acompaña a guía. Os mesmos pasos serven para calquera peza de taboleiro que se corte a partir dun debuxo 2D:

1. **Configure o taboleiro e a máquina.** Cargue a súa máquina router (por exemplo, **Tormach 24R** ou **Sienci AltMill 4x4**), defina na páxina **Stock** unha peza en bruto **Box** que coincida co grosor e as cotas do seu taboleiro, e importe o seu perfil DXF 2D sobre a parte superior da peza en bruto.
2. **Corte o contorno con pontes de suxeición.** Engada unha operación **2D Contour** na cadea do perfil exterior, escolla unha fresa plana (por exemplo, `EM-0400-2FL`) e, na lapela **Passes**, defina **Tab count**, **Tab width** e **Tab height** para que a peza siga suxeita ao taboleiro na pasada do fondo. As pontes están activadas cando `Tab count` é maior que `0`; non hai un interruptor á parte. Prema **Generate** e inspeccione a traxectoria da ferramenta na vista.
3. **Posprocese e probe en baleiro.** Prema **Post** para escribir o ficheiro de código G para o controlador do seu router. Faga sempre unha proba en baleiro por riba do taboleiro de sacrificio antes de cortar material.

## Máquina, peza en bruto de taboleiro e G54 na esquina

1. **Seleccione o perfil do router e o posprocesador.** Abra o selector de máquinas e escolla **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, fuso `1200–24000 RPM`). Estableza o posprocesador en **grblHAL** (`grblhal.cps`). Consulte [Máquinas](@/guide/check-and-post/machines.md) para ver como CamCraft modela os routers no tipo de máquina `mill`.
2. **Defina a peza en bruto de taboleiro (`Setup > Stock`).** Use unha peza en bruto `Box` de `200 × 160 × 12 mm` arredor do modelo de `140 × 100 × 12 mm`. Iso deixa nos catro lados unha marxe de suxeición de `30 mm` para bridas no perímetro, parafusos de latón ou cinta de dobre cara sobre o seu taboleiro de sacrificio de MDF.
3. **Modele as bridas se quedan preto dun corte.** CamCraft aínda non ten un xerador específico de taboleiro de sacrificio, mesa de baleiro ou bridas para routers: modele as bridas físicas como útiles de suxeición (consulte [Suxeición de pezas](@/guide/set-up/workholding.md)) ou manteña a altura de retracción a unha distancia segura por riba das cabezas dos elementos de fixación.
4. **Defina un cero peza nunha esquina (`G54`).** En **Setup > Origin**, poña `G54` na **esquina superior dianteira esquerda** da peza en bruto de taboleiro (`X = -100`, `Y = -80`, `Z = 12` en coordenadas do documento). No código G posprocesado (`G54`), todas as coordenadas X/Y permanecen positivas dentro de `0..200 mm × 0..160 mm`. As profundidades de corte son negativas respecto da parte superior do taboleiro: o contorneado chega a `-12 mm`, e a broca chega a `-14.803 mm` para atravesar o material (`1 mm` máis alá do diámetro completo máis `1.803 mm` para a punta de broca de `118°` por debaixo da peza en bruto de `12 mm`). Isto coincide cunha placa de palpado Z de esquina ou cun disco de posta a cero apoiado no taboleiro. Consulte [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md) para saber máis sobre a orientación do WCS.

## Selección de ferramentas (fresa plana e broca)

Abra **Setup > Tools** e engada dúas ferramentas de corte do catálogo:

- **Fresa plana (`EM-0600-4FL`):** diámetro de `6 mm`, raio da esquina de `0 mm`, lonxitude de corte de `15 mm`, diámetro do mango de `8 mm`, `9500 RPM`, avance de `1800 mm/min`. O extremo plano fai o corte do fondo do caixeado e do perfil exterior coa mesma ferramenta. Compare sempre a lonxitude útil de corte co grosor do taboleiro antes de perfilar: aquí, unha lonxitude de corte de `15 mm` supera con marxe o taboleiro de `12 mm`, mentres que un taboleiro de `18 mm` faría que o mango máis ancho, de `8 mm`, apertase contra a parede de material sen cortar e provocaría un rexeitamento por alcance.
- **Broca (`DR-0600`):** broca helicoidal de `6 mm` (lonxitude de corte de `18 mm`, `7500 RPM`, avance de `620 mm/min`) para os catro buratos de montaxe de `Ø6.2 mm` nas esquinas. A broca helicoidal fai os buratos pasantes antes de que os cortes de fresado solten a peza.

En madeira seca, MDF ou contrachapado, estableza **Coolant = Off** en cada operación para que o posprocesador non active o refrixerante por inundación (`M8`). Consulte [Ferramentas](@/guide/set-up/tools.md) e [Amarres](@/guide/set-up/setups.md).

## Orde de corte e operacións

Ordene as operacións de dentro cara a fóra para que o taboleiro circundante siga mantendo ríxida a peza ata o último corte (consulte [Orde das operacións](@/guide/check-and-post/order-of-operations.md) e [Operacións 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Prema **Detect holes** en `router-part` para engadir os catro buratos pasantes mentres o taboleiro está completamente intacto. Deixe **Cycle** en `Auto` (`grblhal.cps` emite un tradeado por pasos `G73` con rotura de labra cando se define un paso de `4 mm`), **Clearance** en `Top of stock + 15 mm`, **Retract** en `Top of stock + 5 mm` e **Coolant = Off**. Os buratos pasantes detectados inclúen unha saída de `1 mm` máis alá do diámetro completo (máis a punta de broca de `118°`, de `1.803 mm`) por debaixo da peza en bruto de `12 mm`: o fondo do tradeado posprocesado é `-14.803 mm` en `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` para o primeiro burato). Comprobe esta profundidade antes de executar o tradeado.
2. **`2D Pocket1` (2D tab > Pocket).** Escolla a cara do fondo do rebaixe central de `50 × 30 × 4 mm` usando `EM-0600-4FL`. Use a estratexia `Waterline`, **Entry = Helix** (raio da hélice de `1.2 mm`), distancia lateral entre pasadas de `3 mm`, profundidade de pasada de `2 mm`, avance de penetración de `400 mm/min` e **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — o último, con pontes de suxeición).** Escolla as cadeas de arestas inferiores exteriores de `router-part` usando a mesma fresa plana `EM-0600-4FL` para que `Drill` -> `Pocket` -> `Contour` faga un só cambio manual de ferramenta (`T1 M6` -> `T2 M6`):
   - Manteña **Side = Outside** e a compensación da fresa **In computer** (`G40`).
   - Estableza **Top** en `Top of stock (0 mm)`, **Bottom** en `Bottom of stock (0 mm)` e **Stepdown** en `4 mm` (tres pasadas en profundidade: `-4`, `-8`, `-12 mm`).
   - Na lapela **Passes**, defina as pontes de suxeición: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Na pasada final a profundidade completa, a fresa salva catro pontes de `8 mm` no perímetro para que o soporte rematado siga suxeito ao taboleiro en vez de soltarse de golpe contra a fresa.

## Simular, comprobar as distancias de seguridade e posprocesar a `.nc`

Prema **Simulate**, percorra `Drill1` -> `2D Pocket1` -> `2D Contour1` e comprobe **Deviate**:

- Verificar que hai `0` cortes non desexados na peza e confirmar que as catro pontes de suxeición do perímetro seguen unidas ao sobrante exterior do taboleiro.
- Dentro das esquinas vivas de `90°` do caixeado quedan sen cortar pequenos arredondamentos de esquina interior de `3 mm` (material sobrante que deixa unha fresa cilíndrica de `6 mm`, non un corte non desexado na peza).
- Comprobe as distancias de seguridade tanto do contorneado (`-12 mm` en Z en `G54`) como da saída da broca (`-14.803 mm` en Z: `1 mm` máis alá do diámetro completo máis a punta de broca de `1.803 mm` por debaixo da peza en bruto de `12 mm`). Confirme que o taboleiro de sacrificio permite esta penetración e que todos os parafusos e demais elementos de fixación quedan fóra das traxectorias da broca e do contorneado en todas as súas profundidades de corte.

Prema **Post** (con **grblHAL** seleccionado) para escribir `first-router-part.nc`. Un programa válido comeza coa cabeceira métrica de `grblhal.cps`, sobe mediante `G53 G0 Z0` antes de cada `T<n> M6`, executa `G54`, o tradeado por pasos `G73` para `Drill1`, a entrada helicoidal para `2D Pocket1` e as pasadas perimetrais con pontes de suxeición para `2D Contour1`, e remata limpamente con `G53 G0 Z0` / `M30` (e non emite liñas `G43`, `G49` nin `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Rexeitamentos habituais en router

Varias barreiras de seguridade protexen os traballos de router antes de que se escriba un ficheiro `.nc` (consulte [Posprocesado e verificación](@/guide/check-and-post/posting.md) e [Referencia de rexeitamentos](@/guide/reference/refusals.md)):

- **Compensación da fresa `G41` / `G42`:** `grblhal.cps` rexeita a compensación Control ou Wear e noméaa na mensaxe (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Manteña seleccionado **In computer**.
- **Roscado ríxido con macho (`G84`):** `grblhal.cps` rexeita os ciclos de roscado `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Faltan alturas de seguridade ou de retracción / `AfterOperation::Home`:** `grblhal.cps` rexeita unha operación sen un plano de seguridade ou de retracción indicado, e rexeita unha acción `Home` despois dunha operación.
- **Límites da velocidade de xiro do fuso:** os valores de RPM por riba de `24000` (ou os valores negativos ou non finitos) rexéitanse ao comparalos co intervalo do fuso de `Sienci AltMill 4x4`.
- **Palpado en grblHAL:** `grblhal.cps` rexeita as operacións de palpado.
- **Alcance do mango e colisións coa mesa / útiles de suxeición:** os recortes profundos que superan o `flute_len` utilizable cun mango máis groso, ou as traxectorias da ferramenta que provocan colisións con útiles de suxeición ou cos límites de Z, non superan a verificación e bloquean o posprocesado.

## Routers de taller con RichAuto DSP A11

CamCraft inclúe o posprocesador específico `richauto.cps` para **RichAuto DSP A11**. Escribe ficheiros `.mmg` métricos. Os perfís de máquina de Laguna e Grizzly aínda non se distribúen; configure e comprobe un ficheiro de datos da máquina para o seu router. O programa de grblHAL anterior non é un programa de RichAuto.

O posprocesador RichAuto usa por defecto unha ferramenta por programa. Un cambio manual dentro dun programa require a opción `ReadT` do posprocesador, un mando portátil configurado en Read T e un ficheiro de datos da máquina que declare cambios manuais de ferramenta. Siga estas prácticas de preparación do control numérico, tomadas dos manuais de operador OEM públicos de RichAuto DSP A11:

- **Formato da memoria USB (`FAT16` / `FAT32`) e nomes de ficheiro `8.3`:** Formate a memoria flash USB como **`FAT32`** (ou `FAT16`; as unidades de `2–8 GB` adoitan ser as máis fiables; evite exFAT ou NTFS) e poña a cada ficheiro un nome ASCII en maiúsculas, sen espazos e co formato **`8.3`** estrito (por exemplo, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copie os programas de máis duns poucos centos de kilobytes desde `U-Disk` á memoria interna do DSP (`512 MB`) antes de premer inicio, para que as desconexións USB non poidan deter o movemento en pleno corte.
- **Verificar `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Axuste **`AbsCntr = Off`** para que se usen centros de arco incrementais (`I`/`J`, de acordo con `G91.1`) en lugar de interpretar `I`/`J` como coordenadas absolutas do centro, o que deforma os arcos pequenos e convérteos en amplos círculos.
  - Comprobe `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` e `Ign G40` fronte ao cableado do seu router antes de cortar a peza en bruto.
- **Calibre a súa pastilla de toque en Z (`C.A.D Thickness`):** Mida con un calibre a altura en milímetros da pastilla de toque de aluminio ou latón e garde esa cifra exacta en **`MENU -> Machine Setup -> C.A.D Thickness`**. Desprace manualmente X e Y ata a esquina dianteira esquerda do taboleiro (`G54` `(0, 0)`) e prema **`XY→0`** para fixar a orixe de traballo X/Y. **`ORIGIN/OK`** volve á orixe de traballo existente; non fixa a orixe. Consulte o [manual OEM do RichAuto A11, seccións 2.3 e 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Coloque a pastilla plana sobre a superficie do taboleiro, debaixo da ferramenta (conecte a pinza de masa se é necesario), e prema **`ON/OFF + MENU`** para poñer Z a cero automaticamente (ou faga o toque cunha folla de papel como galga e poña Z a cero manualmente).
- **Use un ficheiro `.mmg` por cada ferramenta cos axustes predeterminados do posprocesador.** Desactive en CamCraft as operacións da outra ferramenta, seleccione o posprocesador RichAuto DSP A11 e xere un ficheiro **dunha soa ferramenta** para cada ferramenta de corte: `DRILL1.MMG` para `DR-0600` e despois `MILL1.MMG` para `EM-0600-4FL`. Comprobe o programa e os axustes do mando portátil para verificar que a orixe de traballo e a distancia de seguridade son as previstas antes dun **corte en baleiro** por riba da peza. As condicións para un cambio manual dentro dun mesmo programa indícanse máis arriba.

## Lista de capturas de pantalla

Está dispoñible a captura da interface sen pantalla (headless). Aínda hai que capturar e comprobar as seguintes imaxes da guía:

- Caixa da peza en bruto (`200 × 160 × 12 mm`), modelo do soporte e orixe `G54` na esquina dianteira esquerda
- Rampla helicoidal de `2D Pocket1` e pasadas concéntricas a altura Z constante dentro do rebaixe central
- Traxectoria perimetral de `2D Contour1` que mostra as catro pontes de suxeición de `8 mm` na última pasada
- Vista de `Simulate` + `Deviate` coa eliminación de material do soporte rematado con pontes de suxeición

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
