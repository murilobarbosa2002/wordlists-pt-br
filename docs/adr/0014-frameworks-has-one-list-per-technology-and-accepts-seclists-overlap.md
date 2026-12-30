# ADR-0014: frameworks/ tem uma lista por tecnologia e aceita caminhos que o SecLists já tem

## Status

Aceito (2026-12-24). Emendado (2026-12-26): os arquivos, citados aqui em `frameworks/`, ficam em `lists/frameworks/`
([ADR-0020](0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md)). Emendado (2026-12-30): o
`diff`, o `generate` e o teste citado aqui em `crates/wlbr` são do `wlbr-lists`
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma.

## Contexto

A lista geral traz poucos caminhos de cada tecnologia, para identificar o alvo. Quando ela já é conhecida, falta o
resto: painéis, API, instaladores, arquivos de configuração.

O primeiro critério deixava de fora todo caminho que o SecLists já tivesse. Com ele, a lista do WordPress sairia sem
`wp-login.php`, e quem a usasse precisaria de outra ao lado.

## Decisão

- Cada framework, produto ou plataforma tem o seu arquivo em `frameworks/`, e os do Brasil ficam em `frameworks/br/`.
- **Cada arquivo serve sozinho.** Um caminho entra mesmo que o SecLists já o tenha. A sobreposição, medida por
  `wlbr diff`, é informação para o PR, não motivo de recusa.
- Todo caminho novo precisa de uma fonte pública, registrada em [`framework-sources.md`](../framework-sources.md): de
  preferência quem faz o produto, e nunca o nome de quem o usa.
- Ficam de fora caminhos de uma instalação só, rotas que entregam dados pessoais sem login e rotas que desligam algo de
  terceiros com uma simples visita.
- Os arquivos são usados como estão. O `wlbr generate` não os lê.

## Consequências

- Parte do conteúdo repete o SecLists.
- São centenas de arquivos que envelhecem com os produtos, e nenhum caminho foi testado num sistema real.
- A primeira versão tem 41 caminhos sem fonte pública. A página de fontes marca com "conhecimento geral" os arquivos que
  os têm, e não cada caminho. Essa versão foi conferida em conjunto, por script e por amostra, e não com uma leitura
  termo a termo por quem mantém o repositório. Os números estão na página da
  [`0.1.0-rc.0`](../releases/0.1.0-rc.0.md#uma-lista-por-tecnologia).
- `crates/wlbr/tests/frameworks.rs` confere que o índice e as fontes citam todos os arquivos.

## Rever quando

Os arquivos envelhecerem mais rápido do que alguém consegue atualizá-los, ou o SecLists passar a cobrir as mesmas
tecnologias, inclusive as brasileiras.
