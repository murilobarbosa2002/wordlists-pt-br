# ADR-0020: As listas prontas ficam em lists/, e o vocabulário escrito à mão, em vocabulary/

## Status

Aceito (2026-12-26). Emendado (2026-12-30): o `generate` é do `wlbr-lists`
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma.

## Contexto

A raiz tem 13 pastas, e sete são de listas: `sectors/`, `seeds/`, `content/`, `parameters/`, `frameworks/`, `combined/` e
`third-party/`. As duas primeiras são fontes que o `wlbr generate` transforma em `content/` e `parameters/`, e nada no
nome diz isso. Quem chega não sabe qual usar no `ffuf`, e pode editar um arquivo gerado.

Cada uma é citada em 13 a 21 arquivos fora dela, e os caminhos aparecem nos comandos de quem usa as listas. Ainda não há
versão lançada. Depois da primeira, mudar um caminho quebra esses comandos.

Mover só as duas fontes não mudaria nenhum caminho de uso, mas deixaria seis pastas de listas na raiz.

## Decisão

- **`lists/` tem o que se usa num teste:** `lists/content/`, `lists/parameters/`, `lists/frameworks/` e
  `lists/combined/`.
- **`vocabulary/` tem o que uma pessoa escreve para o `generate`:** `vocabulary/sectors/` e `vocabulary/seeds/`.
- **`frameworks/` vai para `lists/`,** embora seja escrita à mão: ela é usada como está, e o `generate` não a lê.
- **`third-party/` continua na raiz.** As listas de lá são de outros projetos, não se editam e têm licença própria.
- Os nomes das subpastas e dos arquivos não mudam. Não há atalho nem cópia nos caminhos antigos.
- Uma categoria nova de lista pronta, como `api/` ou `subdomains/`, nasce em `lists/`.

## Consequências

- Quem quer uma lista abre `lists/`, e quem quer acrescentar um termo da lista geral abre `vocabulary/`. A raiz passa de
  13 para 9 pastas.
- Quem já clonou o repositório precisa trocar os caminhos. O changelog traz a tabela.
- `lists/` junta listas MIT e a combinada, que é GPL-3.0 ou posterior. O `REUSE.toml` aplica a última regra que casa com o
  arquivo, e a primeira declara tudo como MIT: sem a regra da pasta certa, a combinada passaria por MIT. Um teste confere
  a licença que vale para o arquivo.
- O histórico de um arquivo passa por uma mudança de pasta. O `git log --follow` a atravessa.
- Os ADRs e o registro de bugs anteriores continuam citando os nomes antigos, porque contam a época deles.

## Rever quando

Uma categoria não couber em nenhuma das duas pastas, ou `lists/` crescer a ponto de precisar de outra divisão.
