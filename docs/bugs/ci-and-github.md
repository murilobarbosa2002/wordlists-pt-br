# Bugs: CI e GitHub

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Todos os jobs falhavam no checkout

- **Data:** 2026-12-23
- **Severidade:** alta
- **Commit:** `e4a25394`

### O que aconteceu

No primeiro envio, todos os jobs falharam no passo de checkout com `fatal: couldn't find remote ref`, seguido do hash do
commit, que existia.

### Causa raiz

O repositório usa o formato de objetos SHA-256, de hashes com 64 caracteres, e o `actions/checkout` estava na v4. Ele
criava a cópia local com `git init`, sem dizer o formato, isto é, em SHA-1. Ali o `git` não reconhece um hash de 64
caracteres e o procura como se fosse o nome de uma branch. A v7 roda `git init --object-format=sha256`.

### Como foi encontrado

Pelo próprio CI, que falhou por inteiro.

### Impacto

O CI e o CodeQL falhavam na `main` e em quase todos os pull requests do Dependabot, e nada era conferido.

### Correção

O `actions/checkout` foi para a v7, e o repositório continuou em SHA-256
([ADR-0009](../adr/0009-the-repository-uses-sha-256-objects.md)).

### Verificação

Os mesmos jobs passaram com a v7. Se a versão voltar para a v4, o CI inteiro falha.

**Lição:** uma ferramenta que só conhece SHA-1 falha com um erro que parece outra coisa.

## O gitleaks travava o job `hooks` em alguns pull requests

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `1dda90ae`

### O que aconteceu

Em dois pull requests, o hook do gitleaks terminou com `panic: wasm error: invalid table access` no job `hooks`, antes
de ler qualquer arquivo. Não era um segredo encontrado.

### Causa raiz

**Não foi encontrada.** Os pull requests #6 e #19 falharam nas duas tentativas de cada um. No mesmo dia, o mesmo hook
passou no CI dos pull requests #15 e #16 e na `main`, e ele funciona no commit local. O registro não mostra o que os
dois casos tinham em comum.

### Como foi encontrado

Pela falha do job num pull request, enquanto a `main` ainda passava.

### Impacto

O job `hooks` é obrigatório, então os dois pull requests afetados ficaram sem poder ser mergeados. Os outros seguiram.

### Correção

O job `hooks` pula o gitleaks, que continua no job `secrets` e em todo commit local
([ADR-0015](../adr/0015-gitleaks-stays-out-of-the-hooks-job.md)). É um contorno, e não a correção da causa.

### Verificação

O job `hooks` passa desde que o contorno entrou na `main`. Como a falha não era constante, uma execução verde do hook do
gitleaks no CI não prova que ela acabou.

## Renomear a branch de um PR aberto fechou o PR

- **Data:** 2026-12-23
- **Severidade:** baixa
- **Commit:** não há

### O que aconteceu

A branch de um pull request aberto foi renomeada no GitHub para seguir o padrão `tipo/N-descricao`. O pull request #6
foi fechado sozinho.

### Causa raiz

Ao renomear a branch de origem, o GitHub apaga o nome antigo, e um pull request sem a branch de origem é fechado.

### Como foi encontrado

Ao conferir o estado do pull request logo depois da troca.

### Impacto

O histórico da mudança ficou dividido entre dois pull requests. Nenhum commit se perdeu.

### Correção

O pull request #12 foi aberto a partir da branch com o nome novo e os mesmos commits.

### Verificação

Nada impede que aconteça de novo. O nome da branch é escolhido antes do primeiro envio, e não depois de abrir o pull
request.

## A documentação dizia que o CI procurava segredos no histórico inteiro

- **Data:** 2026-12-24
- **Severidade:** média
- **Commit:** `c2835d70`, e antes dele `bb45bcad`

### O que aconteceu

Um comentário do workflow e a primeira versão da página de CI diziam que o job `secrets` lia o histórico inteiro. Ele lê
só os commits do pull request.

### Causa raiz

A `gitleaks-action` roda o gitleaks só no intervalo de commits do evento e pula os merges, e a frase não levava isso em
conta. O registro não diz em que ela se baseou.

### Como foi encontrado

Ao ler o log do job: num pull request ele tinha lido 3 commits, e no push do merge para a `main`, nenhum.

### Impacto

A retirada do gitleaks do job `hooks` foi justificada por uma cobertura que não existia. O comentário ficou na `main`
por cerca de 15 horas. A página foi corrigida antes de chegar lá.

### Correção

A página de [CI](../contributing/ci.md), o comentário e o ADR-0015 passam a dizer o que o job lê. A mensagem do commit
`1dda90ae` continua com a frase errada: a regra é não reescrever o que já foi enviado.

### Verificação

O log do pull request #30 mostra 5 commits lidos, e o do merge dele, nenhum. A varredura do histórico inteiro continua
sem existir.

**Lição:** o que uma checagem cobre se confirma na saída dela, e não no nome.

## O modelo de termo novo pedia uma etiqueta que não existe

- **Data:** 2026-12-24
- **Severidade:** baixa
- **Commit:** `44cb2fe7`

### O que aconteceu

Uma issue aberta pelo modelo de termo novo sairia sem etiqueta.

### Causa raiz

O modelo pedia a etiqueta `lista`, e a que existe no repositório é `listas`. O GitHub ignora uma etiqueta desconhecida
e não avisa.

### Como foi encontrado

Numa conferência dos modelos com as etiquetas do repositório, durante a troca dos nomes para o inglês.

### Impacto

Nenhuma issue tinha sido aberta por esse modelo.

### Correção

O modelo passou a pedir `listas`.

### Verificação

As etiquetas pedidas pelos dois modelos (`bug` e `listas`) foram conferidas com as do repositório. Nada faz essa
conferência sozinho.
