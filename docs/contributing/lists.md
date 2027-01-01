# Listas

As listas são uma das duas coisas que o projeto entrega. A outra é o [`wlbr`](../guide/target-list.md). É a lista que as
pessoas vão carregar no `ffuf`, no `feroxbuster` e no Burp, e uma ruim custa o tempo de quem a usa e, num teste furtivo,
tráfego e alertas. Esta página diz como elas são escritas, geradas e
revisadas. **As regras das listas moram só aqui:** o [`CONTRIBUTING.md`](../../CONTRIBUTING.md) traz um resumo e aponta
para cá.

## O que é escrito à mão e o que é gerado

| Caminho | Quem escreve | O que é |
| --- | --- | --- |
| `vocabulary/sectors/*.txt` | Uma pessoa | **Fonte da verdade** dos caminhos: o núcleo, as ações, os caminhos que revelam a tecnologia e os setores |
| `vocabulary/seeds/*.txt` | Uma pessoa | **Fonte da verdade** dos parâmetros: os comuns (`common-params.txt`) e os de produtos (`product-params.txt`) |
| `lists/frameworks/**/*.txt` | Uma pessoa | Os caminhos de um framework, produto ou plataforma, um arquivo para cada. Os do Brasil ficam em `br/` |
| `lists/actions.grep` | Uma pessoa | As expressões que tiram os nomes de ação de qualquer lista, com o `grep` |
| `lists/content/directories.txt` | `wlbr-lists generate` | Caminhos: termos manuais primeiro, depois as variações |
| `lists/content/directories-first-pass.txt` | `wlbr-lists generate` | Até 150 caminhos para a primeira passada: os que revelam a tecnologia e, antes deles, o começo do núcleo. Os que executam uma ação ficam de fora ([ADR-0023](../adr/0023-the-first-pass-list-is-a-separate-selection-without-actions.md)) |
| `lists/parameters/parameters.txt` | `wlbr-lists generate` | Parâmetros, na mesma ordem |
| `third-party/**/*.txt` | Outros projetos | O `raft` e a lista em português do SecLists, sem alteração, cada uma com a sua licença |
| `lists/combined/directories.txt` | `wlbr-lists combine` | `lists/content/directories.txt`, o `raft` e a do SecLists, nessa ordem e sem repetições |

**Nunca edite um arquivo gerado à mão.** Edite a fonte e rode os dois comandos nesta ordem, porque a combinada começa
por `lists/content/directories.txt`:

```bash
cargo run -p wlbr-lists -- generate
cargo run -p wlbr-lists -- combine
```

### Os comandos

São do `wlbr-lists`, um programa interno, que não vai no `wlbr` publicado
([ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md#o-pacote-das-listas)).
Rode-os na pasta do repositório, com `cargo run -p wlbr-lists --` na frente:

| Comando | O que faz |
| --- | --- |
| `generate` | De `vocabulary/`, grava `lists/content/` e `lists/parameters/` |
| `combine` | Junta `lists/content/directories.txt`, o `raft` e a do SecLists em `lists/combined/directories.txt` |
| `verify` | Confere o [formato](#formato) de todas as listas e recusa a que parece ter dado pessoal |
| `diff --seclists <pasta> --list <arquivo>` | Mostra quanto de uma lista o SecLists já tem |

O CI roda `wlbr-lists generate --check` e `wlbr-lists combine --check`, e falha se o que está no Git difere do que seria
gerado. O `generate` também escreve uma versão `-top1k` quando a lista passa de 1.000 linhas, e uma `-top10k` quando
passa de 10.000 (nenhuma passa hoje). A de primeira passada é gerada quando a lista de caminhos passa de 150. Se a lista
encolhe e não passa mais de um desses limites, ele apaga a versão antiga, e o `--check` falha enquanto ela estiver lá.

`lists/content/`, `lists/parameters/` e `lists/combined/` só têm listas geradas. Se uma delas muda de nome ou deixa de
existir, apague o arquivo antigo: nem o `generate` nem o `combine` o apaga, e o `--check` falha enquanto houver ali um
`.txt` que o comando não gera.

Uma pasta de listas nova, renomeada ou removida muda também as opções de `.github/ISSUE_TEMPLATE/new-term.yml`, no mesmo
pull request. Nada confere essas opções sozinho.

## Formato

Vale para todas as listas escritas à mão:

- Um termo por linha, em UTF-8, com quebra de linha LF e uma quebra no final do arquivo.
- Sem linha vazia, sem duplicada, sem espaço nas pontas e sem dado pessoal. `wlbr-lists verify` confere isso em todas as
  pastas de listas, menos em `third-party/`. Uma pasta que falta ou não tem lista é um erro. Uma pasta que ele não
  conhece em `lists/` ou em `vocabulary/`, e um `.txt` solto numa das duas, também: uma pasta nova ou renomeada muda a
  lista de pastas do comando, `LIST_FOLDERS`, em `crates/wlbr-lists/src/bin/wlbr-lists/repository.rs`.
- Um termo que se junta ao endereço do alvo: sem acento nem caractere invisível ou fora do ASCII, sem espaço no meio,
  sem barra no começo nem no fim, e sem `://`. O `verify` confere isso nas listas deste projeto. Um endereço sem o
  `://`, como `loja.exemplo/admin`, só a revisão pega. A combinada fica de fora, porque herda do `raft` 15 termos fora
  do ASCII. Uma lista de endpoints de API, quando existir, pode precisar da barra no início: aí ela ganha um `ListKind`
  próprio, em `crates/wlbr-lists/src/verify.rs`.
- A ordem importa: a lista é lida de cima para baixo, e o que está no topo é o que acha mais coisa nas primeiras
  requisições. Nenhuma lista fica em ordem alfabética.

### Em `vocabulary/sectors/` e `vocabulary/seeds/`

- Em minúsculas, salvo nomes de parâmetro em `camelCase` e caminhos exatos de um produto. Nada confere isso sozinho.
- **As variações são geradas.** Uma pessoa escreve `nota-fiscal`, e o `generate` acrescenta `nota_fiscal`, `notafiscal`
  e o plural das palavras simples. Num parâmetro, `id_cliente` ganha `idCliente` e `idcliente`, sem plural. Elas vão
  para o fim da lista: escreva uma à mão só quando ela é tão usada quanto o termo e precisa ficar no começo, como
  `usuario` e `usuarios`. Verbos ficam sem plural pela terminação, e anglicismos e siglas lidas como palavra, como
  `banner` e `sefaz`, por uma lista em `variations.rs`.
- Linhas que começam por `#` são comentários e não viram termo. Só estas duas pastas os têm: o `verify` os recusa em
  `lists/content/`, `lists/parameters/` e `lists/frameworks/`. Quatro delas são diretivas e valem para o arquivo
  inteiro:

| Diretiva | O que faz | Quem usa |
| --- | --- | --- |
| `#! no-plural` | Desliga só o plural: nomes de marcas, ou arquivos em que o plural útil já foi escrito à mão | `infra-br.txt`, `00-core.txt`, `01-actions.txt`, `erp.txt` e `hr.txt` |
| `#! literal` | Desliga todas as variações e mantém as maiúsculas, para caminhos e parâmetros exatos | `02-stack-markers.txt`, `product-params.txt` |
| `#! technology` | Põe todos os termos do arquivo na lista de primeira passada. Cada um tira dela o último do núcleo | `02-stack-markers.txt` |
| `#! action` | Tira os termos do arquivo da lista de primeira passada, mesmo que estejam em outro arquivo | `01-actions.txt` |

- Uma linha que começa por `#!` e não é uma das quatro, como `#!literal`, é um erro: o `generate` para antes de gravar,
  e o `verify` a aponta. Sem o `!`, como em `#literal`, a linha é um comentário, e sem o `#`, `!literal` vira um termo:
  nada acusa esses dois.
- Um termo repetido em dois arquivos segue o menos restrito: se um deles não tem a diretiva, as variações aparecem.
- **Um termo do núcleo que executa uma ação numa visita,** como `logout`, `cancelar` ou `cron`, entra também em
  `01-actions.txt`. É o que o tira da primeira passada. Um teste de `crates/wlbr-lists/tests/actions.rs` acusa a falta
  se o termo chega à primeira passada e o `lists/actions.grep` o conhece. A lista principal não muda, porque o termo
  repetido fica na posição do primeiro. Não faça isso com um termo de setor: ele subiria na lista principal.
- **Todo termo que muda algo numa visita, de qualquer arquivo,** tem de sair pelo `lists/actions.grep`, o filtro que o
  `README.md` manda usar em produção. Ele tem uma expressão por linha, pela raiz do verbo, sem comentário nem linha
  vazia: para o `grep`, uma vazia casa com tudo. O teste `actions.rs` cobra os nomes de `01-actions.txt`, menos os que
  só mostram algo, e os que não podem sair por engano, como `banco` e `.env.save`. Um termo de setor não é cobrado:
  ponha o nome no teste.
- As listas de `vocabulary/sectors/` e `vocabulary/seeds/` ficam todas no primeiro nível: o `generate` recusa uma
  subpasta.
- Os arquivos entram em ordem alfabética, e por isso o núcleo, as ações e os caminhos que revelam a tecnologia têm um
  número no nome (`00-core.txt`, `01-actions.txt`, `02-stack-markers.txt`). Um setor novo não leva número.
- `00-core.txt` começa pelos termos mais usados em projetos brasileiros públicos, do mais comum para o menos. Um termo
  novo entra na altura que combina com o uso dele, não no fim.

### Em `lists/frameworks/`

- Os arquivos são usados como estão: o `generate` não os lê, e eles não têm comentários nem diretivas.
- O termo é o caminho exato do produto, com as maiúsculas e os sinais dele.
- Os mais prováveis vêm primeiro.

## O que entra

Vocabulário **genérico**, de fonte pública ou de conhecimento geral de como sistemas brasileiros são construídos:
nomes de módulos de um ERP, de rotas de um e-commerce, de etapas de um processo de saúde ou de governo.

O que **não** entra, nem anonimizado:

- nome de cliente, de empresa, de órgão ou de pessoa que não seja vocabulário comum;
- domínio, IP ou rota de um sistema real, ou um termo que só existe por causa de um teste;
- dado vazado (senha, e-mail, lista de usuários);
- dado pessoal de qualquer tipo.

Na dúvida, o termo sai. Veja [privacidade](privacy.md).

### Nas listas gerais

Um termo em inglês entra quando é padrão em sistemas brasileiros. O lugar dele depende do que ele é:

| O termo | Vai em |
| --- | --- |
| Geral: `login`, `admin`, `dashboard` | `vocabulary/sectors/00-core.txt` |
| De um setor: `checkout`, `cashback` | O arquivo do setor |
| Um caminho que revela a tecnologia: `_next/static` | `vocabulary/sectors/02-stack-markers.txt`, poucos por stack |
| Um nome comum de parâmetro: `token`, `redirect` | `vocabulary/seeds/common-params.txt` |
| O parâmetro de um produto: `preference_id`, `wc-api` | `vocabulary/seeds/product-params.txt` |

### Em `lists/frameworks/`

Entra o caminho que a instalação padrão do produto responde, ou que é comum em quem o usa, com uma fonte pública: a
documentação oficial ou código aberto. Cada arquivo precisa servir sozinho, então **o caminho entra mesmo que o SecLists
já o tenha**. A sobreposição é só uma métrica: rode o comando abaixo e cite o resultado no PR.

```bash
cargo run -p wlbr-lists -- diff --seclists <pasta-do-seclists> --list lists/frameworks/<arquivo>.txt
```

Ficam de fora:

- caminhos que só existem numa instalação, ou que não têm prova de uso em mais de uma;
- rotas que só existem no servidor do fornecedor;
- rotas que entregam dados pessoais sem login ou que desligam algo de terceiros com uma simples visita.

Um arquivo novo entra também no índice ([`lists/frameworks/README.md`](../../lists/frameworks/README.md)) e na página de
fontes ([`framework-sources.md`](../framework-sources.md)). Um teste confere os dois.

## Fontes

Toda fonte usada, e a data em que foi consultada, vai em [`sources.md`](../sources.md), ou em
[`framework-sources.md`](../framework-sources.md) se for de `lists/frameworks/`. Ali, cite quem faz o produto, e não
quem o usa. Os caminhos marcados como "conhecimento geral" naquela página são da primeira versão: um caminho novo de
`lists/frameworks/` precisa de fonte pública.

De código aberto se extraem só nomes de rota e de parâmetro, nunca trechos de código, e nada é copiado de um repositório
sem licença. Um projeto cuja licença não foi verificada só serve para medir, ordenar e apontar palavras genéricas e
nomes públicos, e a linha da fonte diz isso. Nenhum termo vem da coleta de sites
([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)).

## Licenças

`vocabulary/sectors/`, `vocabulary/seeds/`, `lists/frameworks/`, `lists/content/` e `lists/parameters/` são MIT. O
`raft` é GPL-3.0 ou posterior, e por isso a combinada também é. O `REUSE.toml` declara a licença de cada arquivo. O
motivo está no [ADR-0013](../adr/0013-own-lists-complement-raft-and-seclists-under-separate-licenses.md).

- **Nenhuma linha é copiada para as listas MIT** a partir de `third-party/`, de `lists/combined/` ou de outra lista
  pronta. Um termo comum, como `login`, pode existir nas duas: o que não pode é usar essas listas como fonte para tirar
  termos.
- **Um arquivo de `third-party/` não é editado.** Uma versão nova entra inteira, com a origem, a licença e o hash
  atualizados (`third-party/SHA256SUMS`), e um teste falha se ele mudar sem isso. A única exceção é retirar um dado
  pessoal, como descrito no [`SECURITY.md`](../../SECURITY.md).

## Medição

O [`README.md`](../../README.md#resultados) traz duas medidas: a que compara as listas com as rotas de projetos públicos
e o ensaio com três sistemas instalados na própria máquina, que está inteiro em [usar as listas num
teste](../guide/using-the-lists.md#quanto-as-listas-acham). Nenhuma delas prevê quantos caminhos serão achados num
sistema em produção: não afirme o contrário. Uma mudança que mexe na ordem ou no tamanho das listas pode deixar esses
números velhos: meça de novo ou diga no PR que não mediu.

**Nenhum termo entra nas listas por causa do ensaio.** Uma palavra que só entrou porque faltou nele faria a próxima
medida parecer melhor sem que a lista tivesse melhorado. Nada confere isso sozinho.

## Revisão

Uma lista é conteúdo público. **Um PR que mexe em listas só é mergeado depois do ok de quem mantém o repositório,**
mesmo com o CI verde. O texto do PR diz o que foi acrescentado, de onde veio e o que ainda não foi medido. Antes de
abrir, passe pelo [checklist de privacidade](privacy.md#checklist-do-pr). No Claude Code, use também a skill
`review-lists` e o agente `privacy-reviewer`.
