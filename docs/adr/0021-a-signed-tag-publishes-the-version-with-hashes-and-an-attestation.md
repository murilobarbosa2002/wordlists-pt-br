# ADR-0021: Uma tag assinada publica a versão, com hashes e atestado

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o programa de Windows passa a ser montado com o MinGW-w64. Até a
`0.1.0-rc.0`, ele levava dentro a biblioteca de C da Microsoft, e por isso essa release foi apagada, e a tag ficou. Uma
versão publicada pode ser apagada, se trouxer um dado de uma pessoa ou de um cliente, uma credencial ou algo que uma
licença não deixa distribuir. Emendado (2026-12-29): a versão final tem condições para sair. A decisão de publicar pela
tag é a mesma.

## Contexto

Quem queria usar o `wlbr` precisava instalar o Rust e compilar. Publicar o programa pronto traz duas perguntas.

A primeira é de onde veio o arquivo. Um programa trocado roda na máquina de quem testa, ao lado dos dados do cliente. Um
arquivo de hashes na mesma página só mostra que o download não se corrompeu: quem troca um troca o outro.

A segunda é onde ele abre. Um binário comum de Linux depende da glibc da máquina que o compilou, e pode não abrir num
sistema mais antigo que ela. O de Windows, no alvo padrão do Rust, pede uma DLL do Visual C++, que nem todo Windows tem.
Embutir essa biblioteca resolvia, mas a lista do que a Microsoft permite redistribuir não cita esse uso, e a licença
exige que quem distribui e quem recebe aceitem termos que protejam o código dela (ver [aspectos
legais](../legal.md#código-de-terceiros-no-programa)).

## Decisão

- **Enviar uma tag `vX.Y.Z` publica a versão.** Quem mantém cria a tag com `just tag`, assinada e com um texto fixo. O
  `.github/workflows/release.yml` recusa uma tag sem assinatura que o GitHub reconheça ou que não bata com a versão.
  Depois testa, compila e publica.
- **São dois pacotes,** para Windows e Linux de 64 bits, os sistemas que o CI testa
  ([ADR-0010](0010-macos-stays-out-of-ci.md)). O de Linux leva a musl dentro. O de Windows é montado com o MinGW-w64, no
  alvo `x86_64-pc-windows-gnu`, e usa a biblioteca de C que vem no Windows 10 ou mais novo. Nenhum pede que se instale
  algo antes.
- **O pacote leva o programa e as licenças** do projeto e do código de terceiros que vai dentro dele. As listas não vão:
  o zip do código, que o GitHub anexa a cada versão, já as traz.
- **Cada versão tem os hashes SHA-256 e um atestado do GitHub,** que liga cada arquivo ao commit e ao workflow que o
  fizeram.
- **Só o job que publica pode escrever,** e ele não baixa nem roda o código do repositório. No workflow só entram actions
  do GitHub, presas pelo hash do commit.
- **A versão final só sai do último pré-lançamento,** com o mesmo código, sem defeito alto em aberto e depois de um
  ensaio com sistemas de código aberto, na própria máquina. A lista do que conferir está em
  [versões](../releases/README.md#antes-da-versão-final).
- **Uma versão publicada não se troca.** Um erro sai em outra versão. A release imutável do GitHub garante isso, e está
  ligada desde a `0.1.0-rc.1`. A exceção é um dado que identifica uma pessoa ou um cliente, ou uma credencial: as
  versões que o trazem são apagadas com a tag, e sai outra sem ele ([os
  passos](../contributing/privacy.md#numa-versão-publicada)). Um nome próprio que já estava na lista de terceiros sai na
  próxima versão, e as anteriores ficam. A outra exceção é um arquivo que uma licença não deixa distribuir: a release
  sai do GitHub, e a tag fica, porque o código não é o problema.

## Consequências

- Quem baixa confere a origem com `gh attestation verify`, sem confiar na página de download.
- O workflow e os scripts que rodam são os do commit da tag. Um commit fora da `main` que mudasse a conferência aprovaria
  a si mesmo: ela pega um engano, e quem barra o resto é a permissão de enviar uma tag.
- Com a release imutável ligada, o nome de uma tag publicada não se usa de novo, nem depois de apagar a release. E a tag
  não se move: limpar um dado do histórico obriga a apagar toda versão publicada depois dele. Por isso a limpeza é
  decidida caso a caso.
- O Rust testa menos o alvo com a musl que os outros, e o programa de Windows usa um alvo que não é o de quem
  desenvolve. Por isso os testes do projeto rodam nos dois alvos antes de publicar. O alvo de Windows é do nível mais
  alto de suporte, mas a [página dele](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html) diz que está
  sem mantenedores e pode ser rebaixado.
- O programa de Windows foi aberto na máquina do GitHub e num Windows 11 de desenvolvimento. Num Windows 10, ou sem
  ferramentas de desenvolvimento, ainda não.
- O programa não tem a assinatura de código da Microsoft, que é paga: o Windows pode avisar que o autor é desconhecido.
- O workflow não confere o texto da tag, que já é público quando ele roda.
- Um pacote de terceiros sem nenhum arquivo de licença impede a publicação. O workflow também empacota, sem publicar,
  num pull request que muda o `Cargo.lock`, para isso aparecer antes.

## Rever quando

O projeto tiver uma segunda pessoa mantendo, um runner de macOS que atenda, ou quem use outra arquitetura. O Rust
rebaixar o alvo `x86_64-pc-windows-gnu`, ou um antivírus barrar o programa de Windows.
