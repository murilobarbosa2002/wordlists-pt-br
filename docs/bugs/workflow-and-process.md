# Bugs: fluxo de trabalho

Worktrees, branches, commits, envio, versões e as instruções de trabalho.

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Guardar o trabalho com `git stash -u` desligou o hook que estava em teste

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `3dc5cf0a`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Num ensaio para provar que o hook de testes recusava um commit quebrado, o commit quebrado foi aceito.

### Causa raiz

O `git stash -u` guardou, junto com o resto, a mudança ainda sem commit que ligava o hook. O ensaio rodou com a
configuração antiga.

### Como foi encontrado

Pelo próprio ensaio, que devia falhar e passou.

### Impacto

O commit existiu só na máquina e foi desfeito antes de qualquer envio.

### Correção

O ensaio foi refeito sem guardar nada, e o hook recusou o commit. `.claude/settings.json` passou a recusar `git stash`,
que tem ainda outro risco: o que ele guarda é dividido entre todas as worktrees.

### Verificação

A recusa vale para o Claude Code. Num terminal comum, nada impede o comando.

**Lição:** antes de confiar num ensaio, confira que o que está sendo testado está ligado.

## O push rodou depois de um commit recusado

- **Data:** 2026-12-23
- **Severidade:** baixa
- **Commit:** não há
- **Versão:** não há

### O que aconteceu

Um hook recusou o commit, mas o push que vinha em seguida rodou. A branch foi criada no GitHub sem a mudança, na ponta
da `main`.

### Causa raiz

O commit e o push estavam na mesma linha de comando, e o segundo não dependia do sucesso do primeiro.

### Como foi encontrado

Ao conferir o que tinha sido enviado.

### Impacto

Nenhum. A branch foi aproveitada, e o commit certo entrou nela depois.

### Correção

O push passa a ser um comando à parte, feito depois de ver o commit criado.

### Verificação

Nada impede que aconteça de novo.

## O `CLAUDE.md` continuou mandando copiar a lista de clientes depois do conserto

- **Data:** 2026-12-24
- **Severidade:** média
- **Commit:** `81be1c67`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O `CLAUDE.md` mandava copiar a lista local de nomes de clientes para cada worktree nova. O hook já lia uma lista só para
todas.

### Causa raiz

A instrução era o contorno para o hook que não checava nada numa worktree ([hooks e
testes](hooks-and-tests.md#o-bloqueio-de-nomes-de-clientes-não-checava-nada-numa-worktree)). O
conserto do hook deixou a troca do texto para outra mudança, e ela só veio no dia seguinte.

### Como foi encontrado

A nota do pull request do conserto já avisava que o texto ficaria velho.

### Impacto

Quem seguisse a instrução criaria cópias de uma lista sensível, sem ganhar proteção alguma. O registro não diz se alguma
cópia foi feita nesse intervalo.

### Correção

O `CLAUDE.md` diz que a lista vale para todas as worktrees e que não se copia. A página de
[privacidade](../contributing/privacy.md#a-lista-local-de-nomes-bloqueados) explica o motivo.

### Verificação

Só a revisão confere se uma instrução ainda é verdade.

**Lição:** o conserto que torna um contorno desnecessário apaga a instrução do contorno no mesmo pull request.

## O comando de criar uma worktree mexia na branch errada

- **Data:** 2026-12-24
- **Severidade:** média
- **Commit:** `bb45bcad`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

A página de montar a máquina mandava criar a worktree e depois rodar `git branch --unset-upstream`, para a branch nova
não ficar ligada à `main` do GitHub. O comando agia na branch da pasta aberta, que costuma ser a `main`.

### Causa raiz

`git worktree add` cria a pasta nova, mas não entra nela. O segundo comando continuava na pasta de origem.

### Como foi encontrado

Na revisão das páginas de convenções, ao comparar cada comando com o que ele faz.

### Impacto

A `main` local perderia a ligação com a do GitHub, e a branch nova continuaria com a que devia perder. A página foi
corrigida antes de chegar à `main`, no mesmo pull request que a criou.

### Correção

Um comando só, com `--no-track`: a branch já nasce sem ligação
([montar a máquina](../contributing/setup.md#uma-worktree-por-issue)).

### Verificação

Uma worktree criada pelo comando da página nasceu sem ligação com nenhuma branch do GitHub, e a `main` local manteve a
dela.

## Os guias contradiziam as páginas das convenções

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `8f85f807`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Seis trechos diziam algo que outra página já dizia de outro jeito:

- o `CONTRIBUTING.md` pedia alvos de teste em `tests/targets/`, uma pasta que nunca existiu;
- ele criava a branch na pasta aberta, e as páginas do fluxo, numa pasta própria;
- ele e a skill `review-lists` só aceitavam termo em português, e as listas aceitam também o inglês comum aqui;
- ele prometia que os hooks recusam toda atribuição a ferramenta de IA, e eles só veem o `Co-Authored-By` e as marcas do
  Claude;
- o ADR-0008 ainda dava ao `wlbr` a coleta, que tinha saído;
- o agente `privacy-reviewer` só conhecia `docs/sources.md`, e não a página de fontes de `lists/frameworks/`.

### Causa raiz

Em quatro deles, a regra mudou e a troca não chegou a todos os lugares que a repetiam. O commit que tirou a coleta das
páginas corrigiu quatro ADRs e deixou o 0008, e o que criou a página de fontes de `lists/frameworks/` corrigiu a skill e
deixou o agente. Os outros dois nunca foram verdade: a pasta era um plano, e a promessa sobre os hooks foi escrita sem
comparar com o que eles procuram.

### Como foi encontrado

Na revisão da documentação, ao comparar os guias com as páginas de `docs/contributing` e com os scripts.

### Impacto

Quem seguisse o `CONTRIBUTING.md` trocaria a branch de uma pasta em que outra pessoa pode estar trabalhando, ou confiaria
num hook que não pega toda assinatura de IA. O registro não diz se isso aconteceu.

### Correção

Os seis trechos dizem o mesmo que as páginas. No mesmo pull request, o `2945c780` corrigiu mais três com os mesmos
erros, no `CLAUDE.md`, na página de commits e no ADR-0008. O [índice das convenções](../contributing/README.md) manda
procurar, no mesmo trabalho, onde mais está escrita a regra que mudou.

### Verificação

Cada trecho foi comparado com a página ou com o script de que ele fala, e os comandos do `CONTRIBUTING.md` que criam a
branch foram rodados num clone. Nada confere isso sozinho.

**Lição:** quem muda uma regra procura com `git grep` todos os lugares que a repetem.

## A versão final não fechava depois de um pré-lançamento

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `2e2adf9a`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Depois de `just release 0.1.0-rc.0`, o `just release 0.1.0` recusava, com "não há mudanças em
docs/releases/unreleased.md para fechar".

### Causa raiz

Fechar o pré-lançamento esvazia o `unreleased.md`, e o comando exigia mudanças novas em toda versão. Um teste fechava um
pré-lançamento, mas nenhum fechava a versão final depois dele.

### Como foi encontrado

Num ensaio numa cópia do repositório, ao planejar a publicação dos binários.

### Impacto

Nenhum: o projeto ainda não tinha fechado versão. A primeira ia parar ali, ou sair com uma mudança inventada só para o
comando aceitar.

### Correção

A versão final de um pré-lançamento fecha sem mudança nova e leva o resumo do último pré-lançamento. As outras versões
continuam recusadas.

### Verificação

`test_the_final_version_closes_after_its_prereleases_without_new_changes`, em `scripts/changelog/test_changelog.py`,
falha sem o conserto. A página que o comando gera hoje saiu igual, byte a byte, antes e depois.

## O programa de Windows da `0.1.0-rc.0` levava uma biblioteca de licença não conferida

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `0d1f0fa2`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

O `wlbr.exe` da `0.1.0-rc.0` levava dentro a biblioteca de C da Microsoft. A leitura dos termos não achou uma
autorização clara para distribuí-la assim, e a release foi apagada do GitHub no dia em que saiu.

### Causa raiz

A pendência estava escrita e não parou a publicação. A [página legal](../legal.md) daquela versão já dizia que os termos
da Microsoft "ainda não foram conferidos", e a issue #112, aberta segundos antes da tag, pedia a leitura até a `0.1.0`.
Um pré-lançamento também distribui o programa.

### Como foi encontrado

Na leitura dos termos do Visual Studio, pedida pela issue #112.

### Impacto

Quem baixou o pacote de Windows dessa versão tem uma cópia sem autorização clara. O registro não diz quantas vezes ele
foi baixado.

### Correção

O programa de Windows passou a ser montado com o MinGW-w64 e usa a biblioteca de C do Windows 10 ou mais novo
([ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). A release foi apagada, e
o [`SECURITY.md`](../../SECURITY.md) pede a quem a baixou que troque o programa.

### Verificação

O workflow de publicação lista as DLLs que o programa pede, e para se houver uma do Visual C++, do GCC ou do MinGW-w64.
Nada lê as pendências da página legal: [antes de fechar uma
versão](../contributing/documentation-upkeep.md#antes-de-fechar-uma-versão), quem mantém confere se sobrou alguma.

**Lição:** o que falta conferir sobre uma licença trava a primeira versão que leva o código, também um pré-lançamento.

## O `SECURITY.md` prometia publicar todo relato privado, até o de um dado pessoal

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `15a221f6`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

O [`SECURITY.md`](../../SECURITY.md) dizia que o relato privado é publicado depois da correção. O mesmo arquivo manda
usar esse canal para um CPF, um e-mail ou uma credencial achada numa lista.

### Causa raiz

A promessa é da primeira versão do arquivo. Ela serve para uma falha no código, e valia para todo relato. Em 2026-12-26
a frase foi reescrita, e ninguém a comparou com o trecho do dado pessoal, quatro linhas abaixo.

### Como foi encontrado

Ao escrever o que fazer com um dado pessoal numa versão já publicada, na issue #111.

### Impacto

Quem seguisse a página publicaria o dado que o relato pede para tirar, contra o
[ADR-0012](../adr/0012-client-and-real-test-data-never-enter-the-repository.md). O registro não cita nenhum relato desse
tipo.

### Correção

Um relato sobre dado pessoal, dado de cliente ou credencial é fechado sem ser publicado. Os passos estão em
[privacidade](../contributing/privacy.md#numa-versão-publicada).

### Verificação

Os dois trechos foram relidos juntos em 2026-12-28 e dizem o mesmo. Nada confere esse texto sozinho.

## A página de montar a máquina dava um comando que o Ubuntu recusa

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `4f0e7c30`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

A página mandava rodar `python -m pip install --user pre-commit pytest`. O Ubuntu não tem o comando `python`, que o
`just check` também chama: só o `python3`. Com ele, o `pip` recusa a instalação com
`error: externally-managed-environment`. Quem seguia a página parava antes do primeiro commit.

### Causa raiz

O comando foi escrito e testado no Windows. O Ubuntu protege o Python do sistema contra o `pip`, e a página o citava sem
nunca ter sido seguida nele.

### Como foi encontrado

Na leitura das páginas contra o código, rodando os comandos num Ubuntu 26.04.

### Impacto

O projeto ainda não tinha recebido contribuição de fora. Não se sabe se alguém tentou.

### Correção

A página traz os comandos de um ambiente virtual para o Ubuntu.

### Verificação

Num Ubuntu 26.04, os comandos novos criaram o ambiente, o `pre-commit install` instalou os três hooks, e os testes dos
scripts passaram. Nada roda essa página sozinho: uma mudança nela pede um teste no sistema de que ela fala.

## O texto da versão final repetia defeitos já consertados

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `15960109`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

O texto da versão final juntava as linhas de todos os pré-lançamentos dela. Montado numa cópia, o da `0.1.0` teria 2.539
palavras: abriria com o resumo da última correção e traria 35 consertos de defeitos que nenhuma versão final teve. Um item
diria que uma senha com `;` no fim ainda pode entrar na lista, e outro, que ela fica fora. E o primeiro item de
Adicionado diria que o `wlbr` traz o `generate`, o `combine`, o `verify` e o `diff`, que saíram dele na `0.1.0-rc.4`.

### Causa raiz

A junção supunha que cada linha continua verdadeira até a versão final. Uma linha vale na data dela: o pré-lançamento
seguinte conserta o limite ou tira o comando, e a página fechada não pode ser editada. O conserto de [a versão final que
não fechava](#a-versão-final-não-fechava-depois-de-um-pré-lançamento) deixava ainda fechar sem texto nenhum, com o resumo
do último pré-lançamento.

### Como foi encontrado

Lendo o que `just release-notes 0.1.0` mostra depois de fechar a versão numa cópia do repositório.

### Impacto

Nenhum: a `0.1.0` ainda não saiu. Publicado, o erro ficaria também na página da versão, que a tag prende.

### Correção

O texto de uma versão sai só da página dela. O `just release` recusa a versão final de um pré-lançamento se o
`unreleased.md` não tem nenhuma linha que apareça na release e, na primeira versão final, se alguma aparece em Alterado,
Corrigido ou Removido. O [guia das versões](../releases/README.md#o-texto-da-versão-final) diz o que escrever e o que
conferir.

### Verificação

`test_the_final_version_repeats_nothing_of_its_prereleases`, em `scripts/changelog/test_release_notes.py`, e
`test_the_final_version_needs_a_text_of_its_own` e
`test_the_first_final_version_does_not_tell_what_changed_since_a_prerelease`, em `scripts/changelog/test_changelog.py`,
falham sem o conserto. Se o texto escrito é verdadeiro, nada confere.

**Lição:** antes de publicar um texto montado por script, monte-o numa cópia e leia-o inteiro.

## Os pacotes do `wlbr` não traziam a licença de duas partes do Rust

- **Data:** 2027-01-01
- **Severidade:** média
- **Commit:** `b6dd724d`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

O programa de Linux leva dentro a `libunwind`, do LLVM, e o de Windows, o `compiler-builtins`. A licença deles pede que
o aviso acompanhe a cópia, e nenhum pacote trazia esses avisos. A página de [aspectos legais](../legal.md) dizia que os
textos de tudo o que o programa leva iam no pacote.

### Causa raiz

O `package.py` tomava o `COPYRIGHT-library.html`, que o Rust instala, pelo aviso de toda a biblioteca padrão. Ele só
cita a pasta `library` do Rust e os pacotes que ela baixa, entre eles, em algumas versões, a `libm`. A `libunwind` mora
em `src/llvm-project`, e o `compiler-builtins` tem um arquivo de licença próprio, dentro de `library`. A montagem só
para se falta um aviso da lista dela, e nada compara essa lista com o que o binário leva.

### Como foi encontrado

Na leitura da documentação contra o código, antes de fechar a `0.1.0-rc.5`: o binário de Linux da `0.1.0-rc.4` tem os
caminhos de dois arquivos da `libunwind`. O `compiler-builtins` apareceu depois, pelos bytes da `___chkstk_ms` no
programa de Windows, que são os dele, e não os da função de mesmo nome do GCC.

### Impacto

Quem redistribui os pacotes até a `0.1.0-rc.4` precisa juntar os avisos. Só os dessa versão foram abertos. Os das
anteriores foram montados sem eles também, pelo `package.py` de cada tag. As releases da `0.1.0-rc.1` à `0.1.0-rc.4`
foram apagadas do GitHub em 2027-01-01, e as tags ficaram.

### Correção

O pacote leva a licença do `compiler-builtins` e, no Linux, a da `libunwind`, copiadas do componente `rust-src` do Rust
que compilou o programa. A da `libm`, que é parte do `compiler-builtins`, vai também num arquivo próprio, para não
depender de o aviso geral a citar.

### Verificação

`test_the_linux_package_stops_without_the_license_of_libunwind` e
`test_each_system_takes_the_notices_of_what_rust_puts_in_its_binary`, em `scripts/release/test_package.py`, falham sem o
conserto. O workflow de publicação confere os três textos no pacote montado. Se um Rust novo trouxer outra parte com
licença própria, nada avisa.

**Lição:** o aviso que uma ferramenta gera vale pelo que ele lista. Compare-o com o binário antes de confiar nele.
