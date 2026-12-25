# Bugs: hooks e testes

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Um commit com teste quebrado passava pelo hook

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `3e50ae31`

### O que aconteceu

O `pre-commit` aceitava um commit com um teste em Rust falhando. A falha só apareceria no CI, com o código já no GitHub.

### Causa raiz

Para o Rust, o hook de commit rodava só `cargo fmt` e `clippy`, e nenhum dos dois executa testes. Só os testes dos
scripts em Python rodavam no commit. No push não havia hook algum.

### Como foi encontrado

Numa revisão do que os hooks rodavam de fato, e não por um commit quebrado.

### Impacto

Nenhum commit com teste quebrado entrou por essa falha, até onde o registro mostra: as falhas do CI naquele dia tinham
outras causas.

### Correção

Entraram o hook `cargo-test`, que roda `cargo test --workspace` em todo commit que toca Rust ou TOML, e um hook de push
que confere as listas.

### Verificação

Um teste foi quebrado de propósito, e o commit foi recusado. O hook só vale para quem o instalou. A garantia no servidor
é o job `quality`, obrigatório para o merge.

## O bloqueio de nomes de clientes não checava nada numa worktree

- **Data:** 2026-12-23
- **Severidade:** alta
- **Commit:** `f78c4ea3`

### O que aconteceu

O hook que recusa um commit com o nome de um cliente passava sem checar nada quando o commit saía de uma worktree, e
não avisava.

### Causa raiz

O hook procurava a lista de nomes em `git rev-parse --git-dir`. Numa worktree, esse caminho é `.git/worktrees/<nome>`,
onde a lista não existe. E, sem a lista, o hook terminava com sucesso em silêncio, como se tivesse checado.

### Como foi encontrado

Ao preparar a primeira worktree do fluxo de uma pasta por issue, antes de enviar algo dela.

### Impacto

A proteção ficava desligada justamente no fluxo adotado pelo projeto. Nenhum nome chegou ao repositório.

### Correção

O hook lê a lista de `--git-common-dir`, o `.git` comum a todas as worktrees. Sem a lista, ele avisa que nada está
sendo checado e deixa passar, para não travar quem clonou o repositório.

### Verificação

`test_hook_blocks_in_a_worktree_without_copying_the_list` e `test_hook_warns_without_blocking_when_no_list_exists`, em
`scripts/hooks/test_block_client_terms.py`, montam um repositório com uma worktree. Os dois falhavam sem o conserto.

**Lição:** uma proteção que não consegue checar tem de dizer isso. Sair com sucesso em silêncio parece aprovação.

## Um teste que roda `git` agiu no repositório real

- **Data:** 2026-12-23
- **Severidade:** alta
- **Commit:** `f78c4ea3`

### O que aconteceu

Depois de um commit, `git switch` e `git pull` pararam de funcionar na pasta principal, e uma worktree não pôde ser
removida. O repositório estava marcado como `bare`, isto é, sem pasta de trabalho.

### Causa raiz

Dentro de um hook, o `git` define variáveis como `GIT_DIR` e `GIT_INDEX_FILE`, e todo subprocesso as herda. O teste
criava um repositório temporário com `git init`, mas as variáveis apontavam para o real, e foi nele que o comando agiu.

### Como foi encontrado

Pelos comandos que falharam na pasta principal, pouco depois.

### Impacto

A mudança encontrada foi a configuração `core.bare`, que foi restaurada. Nenhuma branch se perdeu, o `git fsck` não
apontou erro, e nenhum commit do teste ficou no repositório.

### Correção

Os testes passam a cada subprocesso um ambiente sem nenhuma variável `GIT_*` (`CLEAN_ENVIRONMENT`). A regra está em
[testes](../contributing/testing.md#um-teste-que-roda-git).

### Verificação

Em 2026-12-25, os testes foram rodados com `GIT_DIR` e `GIT_INDEX_FILE` apontando para um repositório de isca. Com a
limpeza, a isca não mudou. Sem ela, 7 dos 11 testes falharam e a isca ganhou commits e uma branch. O efeito não foi o
mesmo do caso real, que partiu de uma worktree, mas a causa é a mesma: o teste agiu no repositório das variáveis.

Nenhum teste automático repete essa prova. Um teste novo que rode `git` depende de quem o escreve seguir a regra.

## No Windows, os testes do hook falhavam com `WinError 6`

- **Data:** 2026-12-23
- **Severidade:** baixa
- **Commit:** `f78c4ea3`

### O que aconteceu

Os testes que rodam `git` paravam com `OSError: [WinError 6] Identificador inválido`, antes de testar algo.

### Causa raiz

O subprocesso herdava a entrada padrão do processo que rodava os testes, e ali ela não era um identificador válido. O
Windows recusa essa herança ao criar o processo.

### Como foi encontrado

Na primeira execução dos testes novos do hook, no Windows. O erro não foi citado em nenhum commit nem pull request: a
marca que ficou é o `DEVNULL` no código.

### Impacto

Só atrasou os testes. Nada chegou à `main`.

### Correção

Todo subprocesso desses testes recebe `stdin=subprocess.DEVNULL`.

### Verificação

Os testes passam no Windows, rodados à mão, e no Linux, onde o CI os roda. Nenhum teste reproduz o erro de propósito, e
o CI não os roda no Windows.
