# ADR-0021: Uma tag assinada publica a versão, com hashes e atestado

## Status

Aceito (2026-12-27)

## Contexto

Quem queria usar o `wlbr` precisava instalar o Rust e compilar. Publicar o programa pronto traz duas perguntas.

A primeira é de onde veio o arquivo. Um programa trocado roda na máquina de quem testa, ao lado dos dados do cliente. Um
arquivo de hashes na mesma página só mostra que o download não se corrompeu: quem troca um troca o outro.

A segunda é onde ele abre. Um binário comum de Linux depende da glibc da máquina que o compilou, e pode não abrir num
sistema mais antigo que ela. O de Windows pede uma DLL do Visual C++, que nem todo Windows tem.

## Decisão

- **Enviar uma tag `vX.Y.Z` publica a versão.** Quem mantém cria a tag com `just tag`, assinada e com um texto fixo. O
  `.github/workflows/release.yml` recusa uma tag sem assinatura que o GitHub reconheça ou que não bata com a versão.
  Depois testa, compila e publica.
- **São dois pacotes,** para Windows e Linux de 64 bits, os sistemas que o CI testa
  ([ADR-0010](0010-macos-stays-out-of-ci.md)). Os dois levam a biblioteca de C dentro, e o de Linux usa a musl: nenhum
  pede que se instale algo antes.
- **O pacote leva o programa e as licenças** do projeto e do código de terceiros que vai dentro dele. As listas não vão:
  o zip do código, que o GitHub anexa a cada versão, já as traz.
- **Cada versão tem os hashes SHA-256 e um atestado do GitHub,** que liga cada arquivo ao commit e ao workflow que o
  fizeram.
- **Só o job que publica pode escrever,** e ele não baixa nem roda o código do repositório. No workflow só entram actions
  do GitHub, presas pelo hash do commit.
- **Uma versão publicada não se troca.** Um erro sai em outra versão. A release imutável do GitHub garante isso, e é
  ligada depois do primeiro ensaio completo, com um pré-lançamento.

## Consequências

- Quem baixa confere a origem com `gh attestation verify`, sem confiar na página de download.
- O workflow e os scripts que rodam são os do commit da tag. Um commit fora da `main` que mudasse a conferência aprovaria
  a si mesmo: ela pega um engano, e quem barra o resto é a permissão de enviar uma tag.
- Com a release imutável ligada, o nome de uma tag publicada não se usa de novo, nem depois de apagar a release.
- O Rust testa menos o alvo com a musl que os outros. Por isso os testes do projeto rodam nele antes de publicar.
- O programa não tem a assinatura de código da Microsoft, que é paga: o Windows pode avisar que o autor é desconhecido.
- O workflow não confere o texto da tag, que já é público quando ele roda.
- Um pacote de terceiros sem nenhum arquivo de licença impede a publicação. O workflow também empacota, sem publicar,
  num pull request que muda o `Cargo.lock`, para isso aparecer antes.

## Rever quando

O projeto tiver uma segunda pessoa mantendo, um runner de macOS que atenda, ou quem use outra arquitetura.
