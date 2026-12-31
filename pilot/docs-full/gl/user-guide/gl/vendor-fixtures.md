> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Uso dun STEP de útil de suxeición ou de mordaza dun fabricante

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Os fabricantes de placas de suxeición, subplacas e mordazas modulares publican modelos STEP dos seus produtos. Esta páxina mostra como importar un en CamCraft como útil de suxeición, xiralo ata a orientación correcta, colocalo na máquina e gardalo na biblioteca de útiles de suxeición. As etiquetas que aparecen a continuación son as que mostra a aplicación.

## 1. Abra o modelo: unidades e escala

1. Escolla **File > Model** (Ctrl+O) e seleccione o ficheiro `.step` (ou `.stp`).
2. Un ficheiro STEP que declara polgadas lese en polgadas e móstrase en milímetros. Comprobe unha cota coñecida co plano do fabricante (por exemplo, a lonxitude total dunha placa). Se difire nun factor de 25.4, a unidade do ficheiro non é a que di o plano; pídalle ao fabricante un modelo métrico ou corrixido antes de continuar.
3. A páxina **Post** do amarre ten unha opción **Program units**, **Millimeters** ou **Inches**. Cambia como se mostran e se escriben os números, e a unidade do programa posprocesado. O modelo en si gárdase sempre en milímetros.
4. Unha ensamblaxe STEP que move, xira ou repite unha peza mediante as súas instancias é rexeitada, e a mensaxe indica o nome do corpo. CamCraft aínda non aplica as colocacións das ensamblaxes (#6707). Antes de #6707, unha peza así importábase no lugar equivocado, ou só unha copia. Pídalle ao fabricante o modelo como unha soa peza, ou expórteo desde un programa de CAD como unha soa peza sen a estrutura de ensamblaxe.

## 2. Oriente o modelo para que asente na mesa

O modelo debe asentar coa súa cara de montaxe cara abaixo, sobre a mesa da máquina.

1. Seleccione o modelo importado na árbore do navegador para abrir a súa páxina **Model**. Os botóns **Turn X+ / X- / Y+ / Y- / Z+ / Z-** xiran o modelo un cuarto de volta arredor dos eixos globais e aplícanse de inmediato.
2. Para calquera outro ángulo, escriba **Tilt about X (roll)**, **Tilt about Y (pitch)** e **Turn about Z (yaw)** en graos (e **X**, **Y**, **Z** para movelo), e despois prema **Apply**. Cada cambio é un paso que se pode desfacer. (Os controis de xiro e **Align WCS (3-2-1)** en **Setup > Origin** moven o sistema de coordenadas de traballo do amarre, non o modelo. Non os use para poñer de pé un útil de suxeición.)
3. Mire o modelo desde arriba antes de continuar: a peza debe estar colocada tal como vai asentar na máquina.

## 3. Márqueo como útil de suxeición

1. Na árbore do navegador, abra o menú do modelo e escolla **Use as fixture** (ou **Stop using as fixture** para desfacelo).
2. Nun útil de suxeición compróbanse as colisións coas traxectorias da ferramenta. Non se mecaniza: CamCraft rexeita unha operación cuxa orixe sexa un útil de suxeición.
3. Para engadir un útil de suxeición directamente desde un ficheiro, abra o nodo **Fixtures** do amarre e escolla **Import fixture…**.

## 4. Colóqueo na máquina

1. Abra **Setup > Setups**, busque o útil de suxeición na sección **Fixtures** e escolla **Locate part…** na súa fila.
2. Escolla de unha a tres restricións: unha cara ou un vértice da peza e despois a cara ou o vértice do útil de suxeición sobre o que asenta. As restricións habituais son un fondo, unha gadoupa fixa e un tope (tres puntos, 3-2-1).
3. Se é necesario, indique un desprazamento en milímetros ou un xiro en graos e despois escolla **Apply locate**. CamCraft rexeita unha colocación que meta a peza dentro do útil de suxeición e di por que.
4. A mesma colocación pódese iniciar desde a fila **Locate in fixture** da peza na páxina do modelo.

## 5. Gárdeo na biblioteca e reutilíceo

1. No nodo **Fixtures** do amarre, escolla **Save fixture to library…**. CamCraft pregunta antes de substituír unha entrada co mesmo nome.
2. Noutro amarre ou documento, abra o nodo **Fixtures** e escolla **Insert from library…**, e despois seleccione a entrada.

## 6. Limitacións que hai que coñecer

- **Abertura invariable da mordaza.** Un modelo de mordaza dun fabricante ten unha soa abertura entre gadoupas. Modéleo coa abertura que vaia usar, ou use as mordazas paramétricas integradas (incluídas na PR #802, #788).
- **Grella de furados da placa de suxeición.** As placas de suxeición integradas colocan os útiles de suxeición nunha grella de furados nun só paso (incluído na PR #823, #819). Use **Locate part…** para colocar un útil de suxeición que non estea na grella dunha placa.
- **Comprobe as folgas.** O modelo só é tan preciso como o ficheiro do fabricante. Comprobe a folga co equipamento real antes do primeiro corte.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=gl&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=gl&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).
