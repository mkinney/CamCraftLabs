+++
title = "Solução de problemas no Windows"
description = "Experimente outro backend gráfico, verifique um PC que trava e reúna um relatório de problema útil."
weight = 6
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## O aplicativo não inicia ou fecha imediatamente

Experimente outro backend gráfico: o caminho que o CamCraft usa para desenhar a sua janela. Feche o CamCraft, clique com o botão direito no atalho dele no Windows, selecione **Properties** e edite **Target**. Mantenha o caminho do executável entre aspas e acrescente a opção depois das aspas de fechamento. Por exemplo, substituindo o caminho pelo da sua instalação:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Clique em **Apply** e inicie esse atalho. Experimente um backend de cada vez:

- `--gpu-backend vulkan` usa o Vulkan. Em um adaptador AMD integrado, o CamCraft já tenta o Vulkan antes do Direct3D 12. Se a tela ficar preta na seleção automática, comece por esta opção.
- `--gpu-backend dx12` usa o Direct3D 12, a interface gráfica nativa do Windows. Uma placa de vídeo dedicada, assim como um notebook híbrido, ainda tenta este backend primeiro.
- `--gpu-backend gl` usa o OpenGL, outra interface gráfica que pode ajudar quando um driver tem problemas com os outros backends.

Essas opções não consertam um driver nem garantem que um backend funcione no seu PC. Anote quais iniciam com sucesso. Remova a opção para voltar à seleção automática. Para uma mensagem de erro específica, consulte [Solução de problemas](@/guide/reference/troubleshooting.md).

## O PC inteiro trava ou a tela mostra “chuvisco”

Uma área de trabalho congelada ou uma imagem corrompida na tela pode indicar um travamento do driver de vídeo ou do hardware, provocado enquanto o CamCraft desenha a sua vista 3D. Isso é diferente de apenas a janela do CamCraft fechar. O sintoma por si só não permite identificar o componente defeituoso. Um relato envolveu um desktop Ryzen 5 com vídeo Radeon integrado; ele não comprova que todo PC semelhante tenha o mesmo problema.

Salve o seu trabalho antes de testar. Experimente estas verificações na ordem, mudando uma coisa de cada vez:

1. Instale o driver de vídeo adequado mais recente da [AMD](https://www.amd.com/en/support/download/drivers.html), da [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ou da [NVIDIA](https://www.nvidia.com/en-us/drivers/), de acordo com o seu hardware gráfico e a sua versão do Windows. Reinicie e tente novamente.
2. O vídeo integrado compartilha a RAM principal do PC. Se o seu BIOS tiver um perfil de memória **XMP** ou **EXPO** ativado, experimente desativá-lo para testar com as configurações padrão da RAM. Anote a configuração original para poder restaurá-la. Se a placa-mãe oferecer **UMA Frame Buffer Size**, a configuração usual **Auto** é o ponto de partida. Só experimente uma alocação manual de 2–4 GB se o fabricante da placa der suporte a isso e você tiver RAM suficiente; as opções disponíveis e os tamanhos adequados dependem da RAM instalada. Este é um teste de diagnóstico, não uma solução comprovada para o travamento. Ele reserva RAM para o vídeo e deixa menos para o Windows. Consulte as [orientações da AMD sobre UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Verifique na página de suporte do fabricante do PC ou da placa-mãe se há uma atualização do BIOS. Siga as instruções desse fabricante para o seu modelo exato e mantenha a energia ligada durante toda a atualização.
4. Compare as temperaturas da CPU e da placa de vídeo com os limites do fabricante do hardware. Interrompa os testes se as temperaturas subirem além desses limites. Verifique a refrigeração e procure suporte de hardware se o PC continuar instável.

## Testar o próprio PC

Primeiro salve o trabalho e feche os outros aplicativos. Testes de estresse podem travar ou reiniciar um PC instável. Estas ferramentas têm edições gratuitas para uso pessoal; elas são citadas como opções de diagnóstico, não como recomendações do CamCraft:

| Ferramenta | O que verifica |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Testa a RAM após inicializar o PC por uma unidade USB. Siga as instruções dele para preparar o USB; a gravação da imagem de teste apaga a unidade USB selecionada. |
| [OCCT](https://www.ocbase.com/occt) | Testa a estabilidade da CPU, da RAM e do vídeo, com monitoramento de temperatura. Execute um teste de cada vez. |
| [HWiNFO64](https://www.hwinfo.com/) | Mostra os sensores de hardware, incluindo as temperaturas da CPU e da placa de vídeo; ele próprio não os submete a testes de estresse. |

Passar em um teste não prova que todo componente ou driver esteja em bom estado. Anote os erros e as temperaturas em vez de forçar repetidamente um PC que trava a passar pelo mesmo teste.

## O que nos enviar

Inclua a **versão** do CamCraft, a sua versão do Windows, qual backend você experimentou e a etapa exata em que falhou. Diga se apenas o CamCraft fechou ou se o PC inteiro parou de responder. Inclua o texto do erro e um projeto pequeno que o reproduza, se puder compartilhar um.

Pressione **Windows+R**, digite `dxdiag`, pressione **Enter** e depois escolha **Save All Information**. O relatório descreve o seu hardware gráfico e os drivers. Ele inclui o **PC name**. Leia o relatório antes de compartilhar e remova as informações pessoais que você não quer publicar.

O CamCraft mantém um arquivo de log, `%APPDATA%\camcraft\camcraft.log`, e grava os mesmos diagnósticos no terminal que o iniciou. Cada inicialização acrescenta dados ao arquivo. Para encontrá-lo, pressione **Windows+R**, digite `%APPDATA%\camcraft` e pressione **Enter**.

Para experimentar outro backend gráfico, abra o **Command Prompt** (`cmd.exe`) e execute o seguinte, usando o caminho do seu executável:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduza o problema e feche o CamCraft. Examine o log em busca de informações pessoais antes de compartilhá-lo. Um travamento do PC inteiro pode impedir que as mensagens finais sejam gravadas.

Envie o relatório e o log disponível em uma [issue no GitHub](https://github.com/NeoTech/Camcraft/issues) ou no [Discord do CamCraft](https://discord.gg/bBWjkAgX5). Os relatos nesses locais podem ser públicos.

## Windows on ARM e máquinas virtuais

A versão para Windows é uma compilação x64. O Windows 11 on ARM a executa por emulação x64, o que acrescenta sobrecarga. As máquinas virtuais também dependem dos adaptadores gráficos e dos drivers que expõem ao Windows.

Uma máquina virtual Parallels ARM relatada executou o CamCraft usando um renderizador por software, que desenha na CPU e foi mais lento. Este é um resultado relatado dessa configuração, não uma garantia de compatibilidade para outras VMs ou PCs ARM. Inclua no seu relatório o produto de VM, a versão do Windows e o adaptador gráfico.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
