> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Probas do posprocesador Brother HS-70A

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

O posprocesador `brother-hs-wire.cps` ("Brother HS Wire EDM", electroerosión por fío) e o ficheiro de datos da máquina `brother-hs70a.mch` ("Brother HS-70A") están escritos a partir dos manuais de Brother, non a partir dun control en funcionamento (#7518). Ninguén executou aínda o que xeran nunha HS-70A. Esta páxina explícalle á primeira persoa que o probe como comprobar o programa con seguridade, paso a paso, e que comunicar.

As fontes e a páxina de cada dato están en `docs/decisions/7518-brother-hs-wire-post.md`.

## O que escribe o posprocesador

Un punzón cadrado de 20 x 20 mm, posprocesado coas opcións predeterminadas, é este programa (o ficheiro de referencia `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

O desprazamento de 0.165 mm corresponde á condición de exemplo (fío de 0.25 mm, oco de descarga de 0.04 mm).

- `G92 X Y` indica "the wire stands on this point now" (o fío está agora neste punto). Vostede coloca o fío alí antes do inicio do ciclo (movemento manual, busca de bordos ou centrado no furado, co fío vertical), tal como describe o manual de operación da HS-70A para o punto de inicio do mecanizado.
- O programa detense (`M00`) para que poida enfiar o fío e cargar a condición, e outra vez para que poida cortar o fío e retirar o retallo.
- Non hai ningunha palabra `F`: a condición fixa a velocidade de corte.
- Non hai `G41` / `G42`: o desprazamento do fío (radio do fío máis oco de descarga) xa está incluído na traxectoria. Poña a cero o corrector do control, ou non chame ningún rexistro de corrector.
- Os arcos son `G2` / `G3` con `I J` medidos desde o inicio do arco.

## Antes da primeira proba

1. Abra o editor Machine en "Brother HS-70A". Introduza os percorridos X, Y, U e V da súa máquina. Os manuais non os indican, polo que o ficheiro non ten ningún.
2. Substitúa as condicións de exemplo `1` e `2`: defina o diámetro do fío e o oco de descarga da condición que vai cargar no control. O desprazamento da traxectoria é a metade do diámetro do fío máis o oco. Cos números do exemplo, o tamaño da peza é incorrecto.
3. Posprocese un punzón cadrado de 20 x 20 mm (operación de fío Wire Contour, lado Punch, punto de inicio 10 mm por fóra do cadrado) sobre unha placa plana de refugallo duns 10 mm de grosor.

## Paso 1 - comprobar o programa na pantalla do control (sen movemento)

1. Cargue o ficheiro no control (para saber como, vexa as preguntas de máis abaixo). A chave de protección de datos debe estar en OFF para cargar ou editar un programa.
2. Lea o programa na pantalla PROGRAM. Fíxese en se aparecen alarmas cando o control o le. Anote o número e o texto de cada alarma.
3. Active o bloqueo da máquina ([M.LCK]) e execute o programa en modo MEM. Os eixes non se moven. Comprobe na pantalla gráfica ou na de posición que:
   - a traxectoria é un cadrado de 20 x 20, non de 20 x 20 µm nin 1000 veces demasiado grande (cuestión do punto decimal);
   - o punto de inicio está onde di o comentario do programa;
   - o programa detense en cada `M00`;
   - a execución remata en `M02` sen ningunha alarma.
4. Desactive o bloqueo da máquina.

## Paso 2 - proba en baleiro co fío sen enfiar

1. Suba Z de modo que a boquilla superior quede ben separada da placa.
2. Non enfíe o fío. Manteña desactivadas a potencia de mecanizado ([ELEC]) e a auga.
3. Coloque as guías no punto de inicio.
4. Execute o programa en modo MEM cun avance lento (modo de proba en baleiro ou a velocidade de mesa máis baixa). En cada `M00` prema [START] de novo.
5. Observe como as guías seguen o cadrado. Deteña con [HOLD] se unha boquilla se achega a unha brida de aperte.

## Paso 3 - corte do cadrado en material de refugallo

1. Use unha condición suave da súa propia táboa de condicións (baixa potencia).
2. Enfíe o fío no punto de inicio, co fío vertical.
3. Execute o programa. No primeiro `M00` cargue a condición e despois prema [START].
4. Despois do corte, no segundo `M00`, corte o fío e retire o retallo.
5. Mida o cadrado. Comunique o tamaño que mediu e o fío, o oco e o desprazamento que usou.

## Opcións do posprocesador que probar se o control rexeita unha palabra

| Opción | Predeterminado | Probe isto cando |
|---|---|---|
| Formato dos números | Punto decimal (`X12.5`) | O cadrado é 1000 veces demasiado pequeno ou o control rexeita o punto: escolla Integer um (`X12500`) |
| Punto de inicio | `G92 X Y` | O control rexeita `G92`: escolla Work offset e defina o cero peza no control |
| Escribir G21 / G20 | activado | O control rexeita `G21` |
| Escribir a liña O | activado | O control rexeita a liña `O` nun ficheiro |
| Chamada da condición | Parada `M00` e unha nota | Confirma que `G210 U<n>` chama unha condición almacenada |
| Fin de liña | LF | A transferencia necesita CR LF |

## Preguntas abertas

Responda a cada unha na incidencia ou na PR, co texto da alarma se hai algunha.

1. A HS-70A le un punto decimal (`X12.5`), ou µm enteiros (`X12500`)?
2. Acepta `G21` e `G20`?
3. Acepta `G92 X Y`? Se non, que código define o punto de inicio?
4. Acepta `%` e unha liña `O` nun ficheiro?
5. Que código chama unha condición almacenada (`G210 U<n>`)? Ou vostede define as condicións só na pantalla?
6. Con AWT: que código M enfía o fío (M522?) e que código M o corta?
7. Que código activa a conicidade, e que palabra indica o ángulo? (O posprocesador rexeita a conicidade ata que isto se saiba.)
8. O seu taller usa `G41` / `G42 H<n>` (o corrector de fío do control)?
9. O control acepta `M01`? (O posprocesador escribe `M00` para cada parada.)
10. Como chegan os programas ao control (Ethernet, RS-232C, disquete, USB)? Que fin de liña, velocidade en baudios e paridade?
11. Cales son as carreiras de X, Y, U, V e Z, e o ángulo máximo de conicidade?
12. A función de chafrán/arredondado de esquinas está activada de forma predeterminada?

Cando remate a proba, comuníquea co formulario de incidencia "Machine support report".

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
