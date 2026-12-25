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

A instrução era o contorno para o hook que não checava nada numa worktree ([hooks e testes](hooks-and-tests.md)). O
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
