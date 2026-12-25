# Listas

As listas são o produto: é o que as pessoas vão carregar no `ffuf`, no `feroxbuster` e no Burp. Uma lista ruim custa
tempo de quem a usa e, num teste furtivo, custa tráfego e alertas. Esta página diz como elas são escritas, geradas e
revisadas. **As regras das listas moram só aqui:** o [`CONTRIBUTING.md`](../../CONTRIBUTING.md) traz um resumo e aponta
para cá.

## O que é escrito à mão e o que é gerado

| Caminho | Quem escreve | O que é |
| --- | --- | --- |
| `sectors/*.txt` | Uma pessoa | **Fonte da verdade** dos caminhos: o núcleo, as ações, os caminhos que revelam a tecnologia e os setores |
| `seeds/*.txt` | Uma pessoa | **Fonte da verdade** dos parâmetros: os comuns (`common-params.txt`) e os de produtos (`product-params.txt`) |
| `frameworks/**/*.txt` | Uma pessoa | Os caminhos de um framework, produto ou plataforma, um arquivo para cada. Os do Brasil ficam em `br/` |
| `ranking/ranking.tsv` | `wlbr rank` | Contagem agregada vinda da coleta. Ainda não existe: a coleta nunca rodou |
| `content/directories.txt` | `wlbr generate` | Caminhos: termos manuais primeiro, depois os coletados por frequência, depois as variações |
| `parameters/parameters.txt` | `wlbr generate` | Parâmetros, na mesma ordem |
| `third-party/**/*.txt` | Outros projetos | O `raft` e a lista em português do SecLists, sem alteração, cada uma com a sua licença |
| `combined/directories.txt` | `wlbr combine` | `content/directories.txt`, o `raft` e a do SecLists, nessa ordem e sem repetições |

**Nunca edite um arquivo gerado à mão.** Edite a fonte e rode os dois comandos nesta ordem, porque a combinada começa
por `content/directories.txt`:

```bash
cargo run -p wlbr -- generate
cargo run -p wlbr -- combine
```

O CI roda `wlbr generate --check` e `wlbr combine --check`, e falha se o que está no Git difere do que seria gerado. O
`generate` também escreve uma versão `-top1k` quando a lista passa de 1.000 linhas, e uma `-top10k` quando passa de
10.000 (nenhuma passa hoje).

Uma pasta de listas nova, renomeada ou removida muda também as opções de `.github/ISSUE_TEMPLATE/new-term.yml`, no mesmo
pull request. Nada confere isso sozinho.

## Formato

Vale para todas as listas escritas à mão:

- Um termo por linha, em UTF-8, com quebra de linha LF e uma quebra no final do arquivo.
- Sem linha vazia, sem duplicada, sem espaço nas pontas e sem dado pessoal. `wlbr verify` confere isso em todas as
  pastas de listas, menos em `third-party/`.
- Sem barra no início, salvo nas listas de endpoints de API, quando existirem.
- A ordem importa: a lista é lida de cima para baixo, e o que está no topo é o que acha mais coisa nas primeiras
  requisições. Nenhuma lista fica em ordem alfabética.

### Em `sectors/` e `seeds/`

- Em minúsculas e sem acento, salvo nomes de parâmetro em `camelCase` e caminhos exatos de um produto.
- **As variações são geradas.** Uma pessoa escreve `nota-fiscal`, e o `generate` acrescenta `nota_fiscal`, `notafiscal`
  e o plural das palavras simples. Num parâmetro, `id_cliente` ganha `idCliente` e `idcliente`, sem plural. Elas vão
  para o fim da lista: escreva uma à mão só quando ela é tão usada quanto o termo e precisa ficar no começo, como
  `usuario` e `usuarios`. Verbos ficam sem plural pela terminação, e anglicismos e siglas lidas como palavra, como
  `banner` e `sefaz`, por uma lista em `generate.rs`.
- Linhas que começam por `#` são comentários e não viram termo. Duas delas são diretivas e valem para o arquivo inteiro:

| Diretiva | O que faz | Quem usa |
| --- | --- | --- |
| `#! no-plural` | Desliga só o plural: nomes de marcas, ou arquivos em que o plural útil já foi escrito à mão | `infra-br.txt`, `00-core.txt`, `01-actions.txt`, `erp.txt` e `hr.txt` |
| `#! literal` | Desliga todas as variações e mantém as maiúsculas, para caminhos e parâmetros exatos | `02-stack-markers.txt`, `product-params.txt` |

- Um termo repetido em dois arquivos segue o menos restrito: se um deles não tem a diretiva, as variações aparecem.
- Os arquivos entram em ordem alfabética, e por isso o núcleo, as ações e os caminhos que revelam a tecnologia têm um
  número no nome (`00-core.txt`, `01-actions.txt`, `02-stack-markers.txt`). Um setor novo não leva número.
- `00-core.txt` começa pelos termos mais usados em projetos brasileiros públicos, do mais comum para o menos. Um termo
  novo entra na altura que combina com o uso dele, não no fim.

### Em `frameworks/`

- Os arquivos são usados como estão: o `generate` não os lê, e eles não têm comentários nem diretivas.
- O termo é o caminho exato do produto, com as maiúsculas e os sinais dele, sem barra nas pontas, sem espaço e sem
  endereço. Um teste confere as barras, os espaços e o endereço.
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
| Geral: `login`, `admin`, `dashboard` | `sectors/00-core.txt` |
| De um setor: `checkout`, `cashback` | O arquivo do setor |
| Um caminho que revela a tecnologia: `_next/static` | `sectors/02-stack-markers.txt`, poucos por stack |
| Um nome comum de parâmetro: `token`, `redirect` | `seeds/common-params.txt` |
| O parâmetro de um produto: `preference_id`, `wc-api` | `seeds/product-params.txt` |

### Em `frameworks/`

Entra o caminho que a instalação padrão do produto responde, ou que é comum em quem o usa, com uma fonte pública: a
documentação oficial ou código aberto. Cada arquivo precisa servir sozinho, então **o caminho entra mesmo que o SecLists
já o tenha**. A sobreposição é só uma métrica: rode o comando abaixo e cite o resultado no PR.

```bash
wlbr diff --seclists <pasta-do-seclists> --list frameworks/<arquivo>.txt
```

Ficam de fora:

- caminhos que só existem numa instalação, ou que não têm prova de uso em mais de uma;
- rotas que só existem no servidor do fornecedor;
- rotas que entregam dados pessoais sem login ou que desligam algo de terceiros com uma simples visita.

Um arquivo novo entra também no índice ([`frameworks/README.md`](../../frameworks/README.md)) e na página de fontes
([`framework-sources.md`](../framework-sources.md)). Um teste confere os dois.

## Fontes

Toda fonte usada, e a data em que foi consultada, vai em [`sources.md`](../sources.md), ou em
[`framework-sources.md`](../framework-sources.md) se for de `frameworks/`. Ali, cite quem faz o produto, e não quem o
usa. Os caminhos marcados como "conhecimento geral" naquela página são da primeira versão: um caminho novo de
`frameworks/` precisa de fonte pública.

De código aberto se extraem só nomes de rota e de parâmetro, nunca trechos de código, e nada é copiado de um repositório
sem licença. Um projeto cuja licença não foi verificada só serve para medir, ordenar e apontar palavras genéricas e
nomes públicos, e a linha da fonte diz isso. A coleta de URLs arquivadas segue as regras de
[aspectos legais](../legal.md): só segmentos de caminho e nomes de parâmetro, nunca uma URL completa nem um valor.

## Licenças

`sectors/`, `seeds/`, `frameworks/`, `content/` e `parameters/` são MIT. O `raft` é GPL-3.0 ou posterior, e por isso a
combinada também é. O `REUSE.toml` declara a licença de cada arquivo. O motivo está no
[ADR-0013](../adr/0013-own-lists-complement-raft-and-seclists-under-separate-licenses.md).

- **Nenhuma linha é copiada para as listas MIT** a partir de `third-party/`, de `combined/` ou de outra lista pronta. Um
  termo comum, como `login`, pode existir nas duas: o que não pode é usar essas listas como fonte para tirar termos.
- **Um arquivo de `third-party/` não é editado.** Uma versão nova entra inteira, com a origem, a licença e o hash
  atualizados (`third-party/SHA256SUMS`), e um teste falha se ele mudar sem isso. A única exceção é retirar um dado
  pessoal, como descrito no [`SECURITY.md`](../../SECURITY.md).

## Regras de corte da coleta

`config/collection.toml` decide o que a coleta deixa passar: o termo precisa aparecer em um mínimo de domínios e de
vezes, ter tamanho razoável, pouco número e nenhum padrão de ID, data, hash ou título de notícia, e não estar na
stoplist. O ranking ordena por número de domínios, depois por ocorrências e, no empate, em ordem alfabética, para a
saída ser sempre a mesma. Mudar uma regra muda o que a coleta produz: descreva o efeito no PR.

## Medição

O [`README.md`](../../README.md#resultados) traz a medição atual, que compara as listas com as rotas de projetos
públicos. Ela **não** prevê quantos caminhos serão achados num sistema em produção, e nenhum teste contra um alvo foi
feito: não afirme o contrário. Uma mudança que mexe na ordem ou no tamanho das listas pode deixar esses números velhos:
meça de novo ou diga no PR que não mediu.

## Revisão

Uma lista é conteúdo público. **Um PR que mexe em listas só é mergeado depois do ok de quem mantém o repositório,**
mesmo com o CI verde. O texto do PR diz o que foi acrescentado, de onde veio e o que ainda não foi medido. Use a skill
`review-lists` e o agente `privacy-reviewer` antes de abrir.
