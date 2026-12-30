# Bugs: hooks e testes

Os hooks de commit, de mensagem e de push, e os testes do repositório.

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## Um commit com teste quebrado passava pelo hook

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `3e50ae31`
- **Versão:** `0.1.0-rc.0`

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
- **Versão:** `0.1.0-rc.0`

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
sendo checado e deixa passar, para não travar quem clonou o repositório. O aviso só passou a aparecer na tela em
2026-12-26 ([entrada](#o-aviso-de-que-a-lista-de-nomes-não-existe-ficava-escondido)).

### Verificação

`test_hook_blocks_in_a_worktree_without_copying_the_list` e `test_hook_warns_without_blocking_when_no_list_exists`, em
`scripts/hooks/test_block_client_terms.py`, montam um repositório com uma worktree. Os dois falhavam sem o conserto.

**Lição:** uma proteção que não consegue checar tem de dizer isso. Sair com sucesso em silêncio parece aprovação.

## Um teste que roda `git` agiu no repositório real

- **Data:** 2026-12-23
- **Severidade:** alta
- **Commit:** `f78c4ea3`
- **Versão:** `0.1.0-rc.0`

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
- **Versão:** `0.1.0-rc.0`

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

## O bloqueio de nomes de clientes não via tudo o que ia no commit

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `ca1f0e7c`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O hook que recusa um commit com o nome de um cliente aceitava, sem avisar, um commit em que o nome estava:

- no nome de um arquivo ou de uma pasta, quando ele tem acento;
- num arquivo UTF-16, que é o que o PowerShell do Windows cria com `>`, ou em qualquer arquivo com um byte nulo;
- partido entre duas linhas, ou com dois espaços, um espaço rígido ou um caractere invisível no meio;
- numa linha começada por `++`, ou depois de um retorno de carro, de uma quebra de página ou de um separador U+2028;
- no destino de um arquivo que virou link;
- no nome de um submódulo, ou em qualquer lugar com um `diff` externo, conforme a configuração da máquina e o
  `.gitattributes`.

A lista tinha o mesmo defeito: com a marca do UTF-8 no começo, ou com um nome sem acento acrescentado pelo PowerShell a um
arquivo UTF-8, o nome era ignorado em silêncio. Uma lista vazia também não avisava. E um arquivo em Latin-1 parava o hook
com um erro do Python, mesmo sem nenhum nome nele.

### Causa raiz

O hook lia a saída que o `git diff` mostra a pessoas, como se ela fosse o commit. O Git troca cada letra com acento de um
nome de arquivo por um código, resume um arquivo binário numa frase, e obedece à configuração de cada máquina. Depois, o
Python convertia tudo de UTF-8 e quebrava as linhas em lugares em que o Git não quebra, e o pedaço que sobrava, sem o `+`
no começo, era descartado. A comparação também exigia os mesmos espaços da lista.

### Como foi encontrado

Uma revisão dos scripts apontou dois casos: o acento no nome do arquivo e o arquivo que muda de tipo. Outros apareceram ao
listar os caminhos pelos quais um nome chega a um commit e testar um por um. Quem revisou o primeiro conserto, tentando
furá-lo, achou mais: o nome partido entre duas linhas, o submódulo e um nome em Latin-1 que o conserto tinha passado a
aceitar. Na segunda revisão, achou texto limpo recusado por engano, como um nome dentro de "correção".

### Impacto

A proteção falhava em casos comuns, sobretudo no Windows. Nenhum nome da lista aparece no histórico: os nomes de arquivo,
as mensagens, os autores, as branches e o conteúdo foram relidos com o hook já consertado.

### Correção

O hook pede ao Git os nomes separados por um byte nulo e o `diff` de todo arquivo como texto, sem programa externo,
conversão, cor nem submódulo ignorado. Ele lê os bytes das duas formas, como UTF-8 e como Latin-1, porque o mesmo byte
pode valer nas duas, e tira os nulos do UTF-16. Na comparação, todo espaço vale um, e um caractere invisível não conta.
Uma lista sem nenhum nome gera o mesmo aviso de uma que não existe. No hook de envio, escrito depois, um nome da lista
ainda passava no Linux quando o commit declarava uma codificação errada. O `72cd84f8` consertou isso no pull request
daquele hook, que passou a ler o autor e a mensagem sem conversão.

### Verificação

Trinta e três testes do conserto, em `scripts/hooks/test_block_client_terms.py`, falham com o hook antigo. Eles cobrem
cada caso acima, e também que um commit limpo passa em cada codificação. O que o hook continua sem ver está em
[privacidade](../contributing/privacy.md#o-que-o-hook-não-vê).

**Lição:** uma proteção confere o dado que vai sair, e não a descrição dele feita para uma pessoa ler. Ao achar um furo,
liste os outros caminhos até o dado antes de consertar só aquele, e peça a alguém que tente furar o conserto.

## O aviso de que a lista de nomes não existe ficava escondido

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `d928b563`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Numa máquina sem a lista de nomes de clientes, como a de um clone novo, o hook do commit passava, e a pessoa só via
`Passed`. O aviso de que nenhum nome estava sendo checado não aparecia.

### Causa raiz

Sem a lista, o hook avisa e deixa passar de propósito
([entrada](#o-bloqueio-de-nomes-de-clientes-não-checava-nada-numa-worktree)). O `pre-commit` esconde a saída de um hook
que passa, a não ser com `verbose: true`. Os testes chamam o script direto, e ali o aviso sai.

### Como foi encontrado

A issue #86, que pedia a conferência no envio, já cita o aviso escondido. O registro não diz como ele foi percebido.

### Impacto

De 2026-12-23 a 2026-12-26, quem fizesse um commit num clone sem a lista acharia que os nomes tinham sido checados.
Nenhum nome da lista aparece no histórico, relido em 2026-12-26.

### Correção

O hook do commit e o do envio têm `verbose: true` no `.pre-commit-config.yaml`.

### Verificação

Em 2026-12-28, o hook foi rodado pelo `pre-commit` num clone sem a lista: com a opção, o aviso apareceu, e sem ela, só
`Passed`. Nenhum teste confere a opção.

**Lição:** o que uma pessoa vê de um hook se confere pelo `pre-commit`. Um teste que chama o script direto mostra outra
saída.

## O CodeQL e o gitleaks reprovaram três pull requests pelo nome de uma variável de teste

- **Data:** 2026-12-28
- **Severidade:** baixa
- **Commit:** `eeb04a68`, e antes dele `520e6c1f` e `33843395`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

O check do CodeQL ficou vermelho nos pull requests #133 e #159, com o alerta de senha gravada em log. No #161, foi o
`secrets`, com o de chave de API. Os três valores eram inventados e estavam em testes: dois passaram por uma variável
chamada `password`, que chegava à mensagem de um `assert!`, e o outro estava numa chamada `key`.

### Causa raiz

As duas ferramentas olham o nome da variável, e não sabem que o valor é inventado. O caso se repetiu porque o conserto
do #133 mudou só o teste: a armadilha não foi escrita em nenhuma página, e o #159 caiu nela no dia seguinte. No #161, o
hook local não acusou nada, porque o gitleaks dele é mais antigo que o do CI, o que está na issue #162.

### Como foi encontrado

Pelos checks dos pull requests.

### Impacto

Nenhuma senha ou chave real. O #133 e o #159 precisaram de mais um commit. O #161 foi fechado e refeito em outra branch:
o job `secrets` relê cada commit do pull request, e um commit novo não tira o achado do primeiro.

### Correção

No #133, as linhas do teste viraram texto fixo. Nos outros dois, a variável ganhou o nome do que ela é no teste: `line`,
no #159, e `first_line`, no #163, que substituiu o #161. A página de [testes](../contributing/testing.md) traz a regra
para o CodeQL, e a do gitleaks está na issue #162.

### Verificação

O CodeQL e o `secrets` passaram depois de cada conserto. O CodeQL não tem equivalente local
([CI](../contributing/ci.md)), então um caso novo só aparece no GitHub.

Em 2026-12-29, o #168 caiu numa terceira forma: uma função com um parâmetro chamado `password`, em que o CodeQL tomou
por senha 66 textos dos testes. O parâmetro mudou de nome, e a página de testes cita esse caso. Em 2026-12-30, o #235
caiu com uma variável chamada `account`: a página só falava de senha, e passou a falar também de conta.

**Lição:** um alarme falso que pediu um conserto também vira regra na página da área, no mesmo pull request.
