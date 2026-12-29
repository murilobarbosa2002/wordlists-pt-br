# Bugs: fluxo de trabalho

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Guardar o trabalho com `git stash -u` desligou o hook que estava em teste

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `3dc5cf0a`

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

## O modelo de sugerir termos aceitava a experiência própria como origem

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `f4b076cc`

### O que aconteceu

O campo "De onde vêm" do modelo de issue pedia "documentação, código aberto ou experiência própria". Para quem faz teste
de invasão, a experiência própria é o sistema de um cliente, e um termo de lá não pode entrar nem anonimizado
([ADR-0012](../adr/0012-client-and-real-test-data-never-enter-the-repository.md)). A única caixa obrigatória falava de
dado pessoal, e o campo nem era obrigatório.

Na mesma leitura apareceram outras frases que prometiam mais do que o projeto faz. O `README.md` citava listas de API e
de subdomínios, que só estão planejadas, e não dizia como baixar as listas. O `SECURITY.md` prometia limpar o histórico,
o que o GitHub não garante. O `README.md` dizia que o `wlbr target` aponta uma senha, e ele só apontava a que vem antes
do `@` ([consertado depois](target.md#o-wlbr-target-prometia-apontar-senha-e-só-via-a-que-vem-antes-do-)).

### Causa raiz

O modelo foi escrito antes da regra sobre dados de clientes, e quem escreveu a regra não procurou os modelos de
`.github`. O modelo mudou em quatro commits depois, um deles para corrigir os próprios modelos, e a frase passou. As
outras frases eram planos ou resumos que ninguém comparou de novo com o código.

### Como foi encontrado

Numa leitura de toda a documentação, em que cada afirmação foi comparada com o código, os arquivos e os ADRs.

### Impacto

Ninguém tinha aberto uma issue por esse modelo.

### Correção

O modelo recusa termo de teste, de cliente ou de sistema real, com uma caixa obrigatória, e pede o link da fonte para
`lists/frameworks`. As outras frases dizem o que o projeto faz hoje.

### Verificação

Cada frase corrigida foi conferida no código ou no arquivo de que ela fala. Nada confere o texto de um modelo de issue.

## A página de montar a máquina dava um comando que o Ubuntu recusa

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `4f0e7c30`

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
