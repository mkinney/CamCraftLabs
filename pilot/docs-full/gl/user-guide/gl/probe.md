> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operación de palpado: onde garda o resultado cada posprocesador

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

A operación Probe toca a peza cun palpador e mídea. Nos modos **Bore** e **Boss** mide o centro da característica en X e Y, e tamén o erro de diámetro en X e Y: o ancho medido menos o diámetro nominal, na unidade do programa (mm ou polgadas). Un erro positivo significa que a característica é maior que a nominal, e un erro negativo, que é máis pequena.

O programa garda cada valor nun parámetro do control numérico. A táboa indica os parámetros de cada posprocesador. Nun furado ou nun saínte, as desviacións do centro son os dous primeiros parámetros (X e despois Y), e os erros de diámetro son os dous seguintes.

| Posprocesar | Desviación do centro X, Y | Erro de diámetro X, Y | Onde se len os valores |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Unha liña `DEBUG` para cada valor, sen parada |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Unha liña `DEBUG` para cada valor, sen parada |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Só medición: a parada `#3006` indícaos |
| Haas | `#190`, `#191` | `#192`, `#193` | Só medición: a parada `#3006` indícaos |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Só medición: a parada `#3006` indícaos |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Só medición: a parada `#3006` indícaos |
| Mazak | `#190`, `#191` | `#192`, `#193` | Só medición: o comentario de parada antes de `M00` indícaos |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Só medición: o `MSG` antes de `M0` indícaos |

- No posprocesador Haas, o primeiro parámetro é a opción do posprocesador `probeResultVar` (190 cando non está definida). Os erros de diámetro van a continuación das desviacións: con `probeResultVar` 500 son `#502` e `#503`. Un valor que quedase fóra das variables comúns (`#100`-`#199`, `#500`-`#999`) ou sobre unha variable de disparo rexéitase ao posprocesar.
- Os controis numéricos de tipo Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) e o Siemens 840D só amosan unha mensaxe cunha parada. Cando a operación fixa un cero peza, o programa non para para amosar os valores: lea os parámetros na páxina de variables do control.
- Do erro de diámetro só se informa. Non ten ningunha comprobación de tolerancia e non modifica ningún cero peza nin ningún corrector de ferramenta.
- Unha rañura ou un rectángulo que se mide só nun eixe ten unha única desviación e un único erro de diámetro: nunha rañura en Y son `#190` e `#191`.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
