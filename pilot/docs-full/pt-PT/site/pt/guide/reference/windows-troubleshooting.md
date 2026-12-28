+++
title = "Resolução de problemas no Windows"
description = "Experimente outro backend gráfico, verifique um PC que bloqueia e reúna um relatório de problema útil."
weight = 6
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## A aplicação não arranca ou fecha de imediato

Experimente outro backend gráfico: a via que o CamCraft usa para desenhar a sua janela. Feche o CamCraft, clique com o botão direito do rato no respetivo atalho do Windows, selecione **Properties** e edite **Target**. Mantenha o caminho do executável entre aspas e acrescente a opção depois das aspas de fecho. Por exemplo, substituindo o caminho pelo da sua instalação:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Clique em **Apply** e inicie esse atalho. Experimente um backend de cada vez:

- `--gpu-backend vulkan` usa o Vulkan. Num adaptador AMD integrado, o CamCraft já tenta o Vulkan antes do Direct3D 12. Se o ecrã ficar preto com a seleção automática, comece por esta opção.
- `--gpu-backend dx12` usa o Direct3D 12, a interface gráfica nativa do Windows. Uma placa gráfica dedicada e um portátil híbrido continuam a tentar primeiro este backend.
- `--gpu-backend gl` usa o OpenGL, outra interface gráfica que pode ajudar quando um controlador tem problemas com os outros backends.

Estas opções não reparam um controlador nem garantem que um backend funcione no seu PC. Registe quais os que arrancam com êxito. Remova a opção para voltar à seleção automática. Para uma mensagem de erro específica, consulte [Resolução de problemas](@/guide/reference/troubleshooting.md).

## O PC inteiro bloqueia ou o ecrã mostra “neve”

Um ambiente de trabalho bloqueado ou uma imagem corrompida no ecrã podem indicar um bloqueio do controlador gráfico ou do hardware, desencadeado enquanto o CamCraft desenha a sua vista 3D. Isto é diferente de apenas a janela do CamCraft fechar. O sintoma, por si só, não permite identificar o componente defeituoso. Um relato dizia respeito a um computador de secretária Ryzen 5 com gráficos Radeon integrados; não demonstra que todos os PC semelhantes tenham o mesmo problema.

Guarde o seu trabalho antes de testar. Experimente estas verificações por ordem, mudando uma coisa de cada vez:

1. Instale o controlador gráfico adequado mais recente da [AMD](https://www.amd.com/en/support/download/drivers.html), da [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ou da [NVIDIA](https://www.nvidia.com/en-us/drivers/), de acordo com o seu hardware gráfico e a sua versão do Windows. Reinicie e tente novamente.
2. Os gráficos integrados partilham a RAM principal do PC. Se o seu BIOS tiver um perfil de memória **XMP** ou **EXPO** ativado, experimente desativá-lo para testar com as definições padrão da RAM. Anote a definição original para a poder repor. Se a motherboard disponibilizar **UMA Frame Buffer Size**, a sua definição habitual **Auto** é o ponto de partida. Só experimente uma atribuição manual de 2–4 GB se o fabricante da placa a suportar e se tiver RAM suficiente; as opções disponíveis e os tamanhos adequados dependem da RAM instalada. Isto é um ensaio de diagnóstico, não uma correção comprovada para o bloqueio. Reserva RAM para os gráficos e deixa menos para o Windows. Consulte as [orientações da AMD sobre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Verifique na página de suporte do fabricante do PC ou da motherboard se existe uma atualização do BIOS. Siga as instruções desse fabricante para o seu modelo exato e mantenha a alimentação ligada durante toda a atualização.
4. Compare as temperaturas da CPU e dos gráficos com os limites do fabricante do hardware. Pare os testes se as temperaturas subirem acima desses limites. Verifique a refrigeração e procure assistência de hardware se o PC continuar instável.

## Testar o próprio PC

Primeiro, guarde o trabalho e feche as outras aplicações. Os testes de esforço podem bloquear ou reiniciar um PC instável. Estas ferramentas têm edições gratuitas para uso pessoal; são indicadas como opções de diagnóstico, não como recomendações do CamCraft:

| Ferramenta | O que verifica |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testa a RAM depois de arrancar a partir de uma unidade USB. Siga as respetivas instruções de preparação do USB; a escrita da imagem de teste apaga a unidade USB selecionada. |
| [OCCT](https://www.ocbase.com/occt) | Testa a estabilidade da CPU, da RAM e dos gráficos, com monitorização da temperatura. Execute um teste de cada vez. |
| [HWiNFO64](https://www.hwinfo.com/) | Mostra os sensores de hardware, incluindo as temperaturas da CPU e dos gráficos; não os submete, por si só, a testes de esforço. |

Passar num teste não prova que todos os componentes ou controladores estejam em bom estado. Registe os erros e as temperaturas em vez de forçar repetidamente um PC que bloqueia a passar pelo mesmo teste.

## O que nos enviar

Inclua a **versão** do CamCraft, a sua versão do Windows, o backend que experimentou e o passo exato em que falhou. Indique se apenas o CamCraft fechou ou se todo o PC deixou de responder. Inclua o texto do erro e um projeto pequeno que o reproduza, se puder partilhar algum.

Prima **Windows+R**, escreva `dxdiag`, prima **Enter** e, em seguida, escolha **Save All Information**. O relatório descreve o seu hardware gráfico e os controladores. Inclui o **PC name**. Leia o relatório antes de o partilhar e remova as informações pessoais que não quer publicar.

O CamCraft mantém um ficheiro de registo, `%APPDATA%\camcraft\camcraft.log`, e escreve os mesmos diagnósticos no terminal que o iniciou. Cada arranque acrescenta dados ao ficheiro. Para o encontrar, prima **Windows+R**, escreva `%APPDATA%\camcraft` e prima **Enter**.

Para experimentar outro backend gráfico, abra o **Command Prompt** (`cmd.exe`) e execute o seguinte, utilizando o caminho do seu executável:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduza o problema e feche o CamCraft. Examine o registo à procura de informações pessoais antes de o partilhar. Um bloqueio de todo o PC pode impedir a escrita das mensagens finais.

Envie o relatório e o registo disponível numa [issue no GitHub](https://github.com/NeoTech/Camcraft/issues) ou no [Discord do CamCraft](https://discord.gg/bBWjkAgX5). Os relatos nesses locais podem ser públicos.

## Windows on ARM e máquinas virtuais

A versão para Windows é uma compilação x64. O Windows 11 on ARM executa-a através de emulação x64, o que acrescenta sobrecarga. As máquinas virtuais também dependem dos adaptadores gráficos e dos controladores que expõem ao Windows.

Numa máquina virtual Parallels ARM de que há relato, o CamCraft foi executado com um renderizador por software, que desenha na CPU e foi mais lento. Este é um resultado comunicado dessa configuração, não uma garantia de compatibilidade para outras VMs ou PCs ARM. Inclua no seu relatório o produto de VM, a versão do Windows e o adaptador gráfico.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
