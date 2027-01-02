# Bugs: CI e GitHub

Os jobs do CI, as actions, os pull requests, os modelos do GitHub e o site da documentação.

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Todos os jobs falhavam no checkout

- **Data:** 2026-12-23
- **Severidade:** alta
- **Commit:** `e4a25394`
- **Versão:** `0.1.0-rc.0`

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
- **Versão:** `0.1.0-rc.0`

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
- **Versão:** não há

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
- **Versão:** `0.1.0-rc.0`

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
- **Versão:** `0.1.0-rc.0`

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

## O link de falha de segurança não levava ao relatório privado

- **Data:** 2026-12-25
- **Severidade:** média
- **Commit:** `5e3c3936`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Na tela de abrir uma issue, "Falha de segurança" levava a `https://github.com/security/advisories`, um endereço sem
nome de repositório. Sem login, ele responde 404. O que ele mostra a quem entrou na conta não foi conferido, mas não é o
relatório privado deste repositório.

### Causa raiz

O endereço foi escrito sem o dono e o nome do repositório, já na primeira versão do arquivo. O GitHub não confere se um
link de `contact_links` existe. O registro não diz por que ele saiu incompleto.

### Como foi encontrado

Na leitura dos modelos durante a troca dos nomes para o inglês, em 2026-12-24.

### Impacto

Quem achasse uma falha não chegaria ao relatório privado por ali, e poderia desistir ou contar a falha numa issue
pública. O caminho descrito no [`SECURITY.md`](../../SECURITY.md) não depende desse link. Até o conserto, ninguém de
fora tinha aberto uma issue.

### Correção

O link aponta para `security/advisories/new` deste repositório, que abre o relatório privado.

### Verificação

Sem login, o endereço novo leva à tela de entrada do GitHub com a volta para o relatório, e o relato privado está
ligado no repositório. O formulário não foi aberto com a conta de outra pessoa. Nada confere o link sozinho.

## Os modelos de issue pediam versões e listas que não valem para o projeto

- **Data:** 2026-12-25
- **Severidade:** baixa
- **Commit:** `5e3c3936`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O modelo de bug pedia as versões de Python e do `uv`, mas o CLI é em Rust. O de termo novo oferecia as listas `api` e
`subdomains`, que ainda não foram criadas.

### Causa raiz

Os modelos foram escritos antes do código. O CLI seria em Python e passou para Rust no mesmo dia, sem que ninguém
relesse os modelos. As duas listas estavam no plano e continuam nele.

### Como foi encontrado

Na leitura dos modelos durante a troca dos nomes para o inglês, em 2026-12-24, e ao escrever a issue da correção.

### Impacto

Quem reportasse um bug poderia não dizer a versão do `wlbr`, e um termo poderia ser sugerido para uma lista sem lugar no
projeto. Nenhuma issue foi aberta por esses modelos.

### Correção

O modelo de bug pede os comandos, a versão ou o commit do `wlbr`, o sistema operacional e, se a pessoa compilou, a
versão do Rust. O de termo novo só oferece `sectors`, `parameters` e `frameworks`.

### Verificação

As três opções foram conferidas com as pastas do repositório, e `wlbr --version` responde. Quando `api/` ou
`subdomains/` for criada, a opção volta no mesmo pull request. Nada faz essa conferência sozinho.

**Lição:** uma mudança de linguagem ou de estrutura inclui os textos de `.github`, que nenhum teste lê.

## O modelo de sugerir termos aceitava a experiência própria como origem

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `f4b076cc`
- **Versão:** `0.1.0-rc.0`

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

## O site mostrava uma barra invertida a mais no código de uma tabela

- **Data:** 2027-01-02
- **Severidade:** baixa
- **Commit:** `94a2c1cb`
- **Versão:** ainda não lançada

### O que aconteceu

No ADR-0017, a linha de exemplo que o GitHub mostra como `entrar;sair|maria|Abc/xyz` aparecia no site como
`entrar;sair\|maria\|Abc/xyz`. Duas linhas da página da `0.1.0-rc.6` mostravam `\|` no lugar do separador `|`.

### Causa raiz

Numa tabela, o GitHub exige que a `|` de dentro de um código seja escrita `\|`, e tira a barra invertida antes de mostrar
o código. O Python-Markdown, que o Zensical usa, separa as colunas sem precisar dela e mostra o código como foi escrito.
O `scripts/site/prepare_pages.py` só acertava os links, e copiava o código sem olhar se ele estava numa tabela.

### Como foi encontrado

Na revisão da página da lista do alvo, dividida em três: o resumo novo tinha uma tabela com um exemplo separado por `|`, e
a revisão abriu o HTML montado. Aquele exemplo passou a usar vírgula, e a busca achou as outras três linhas.

### Impacto

Quem copiava o exemplo do site levava uma linha errada. No GitHub, as páginas estavam certas, e por isso a leitura do
texto não mostrava o defeito. Ele estava no site desde 2027-01-01.

### Correção

A montagem troca o `\|` por `|` no código que está numa tabela. O de um parágrafo, o de um bloco de código e o que está
numa tabela, mas fora de um código, ficam como foram escritos.

### Verificação

`test_a_bar_in_the_code_of_a_table_loses_its_backslash`, em `scripts/site/test_prepare_pages.py`, falha sem o conserto, e
`test_a_bar_outside_the_code_of_a_table_stays_as_it_is` cobre o que não pode mudar. Das 80 páginas do site, só as três
linhas mudaram. No HTML montado, nenhuma tabela mostra a barra, e toda linha tem o número de colunas do cabeçalho.
Isso foi conferido à mão: nenhum teste monta o HTML. A primeira versão do conserto tomava por tabela dois itens de lista
seguidos com uma `|`, porque não exigia que a linha de traços acabasse ali. A revisão achou, e um caso do segundo teste
cobre.
