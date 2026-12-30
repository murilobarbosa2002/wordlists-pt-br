# ADR-0013: As listas próprias complementam o raft e o SecLists, cada uma com a sua licença

## Status

Aceito (2026-12-23). Emendado (2026-12-26): a lista combinada, citada aqui em `combined/`, fica em `lists/combined/`, e
a própria, em `lists/content/` ([ADR-0020](0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md)).
Emendado (2026-12-27): retirar um dado pessoal é a única mudança aceita numa lista de terceiros. Emendado (2026-12-30):
o `combine` e o teste citado aqui em `crates/wlbr` são do `wlbr-lists`
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma.

## Contexto

O `raft` e o SecLists já cobrem bem os termos em inglês. A lista própria ganha onde eles não chegam, que é o vocabulário
brasileiro, e nas primeiras requisições. As três juntas contêm 73,2% das rotas de cada projeto medido, em média, contra
62,7% da própria e 57,7% do `raft`.

O problema é a licença. As listas próprias são MIT, e a `common_pt-br.txt` é distribuída como MIT pelo SecLists. O
`raft` foi publicado pelos autores sob a GPL-3.0 ou posterior, e o SecLists o redistribui como MIT sem que se tenha
achado uma autorização para isso. Quem junta as três cria uma obra que segue a GPL.

## Decisão

- O projeto é um **complemento** às outras listas, e não um substituto.
- As três ficam no repositório. As de terceiros moram em `third-party/`, sem alteração, com a licença, o crédito e o
  hash. A exceção é retirar um dado pessoal ([`SECURITY.md`](../../SECURITY.md#dado-pessoal-nas-listas)).
- `wlbr combine` junta as três em `combined/directories.txt`, distribuída sob a **GPL-3.0 ou posterior**.
- O código e as listas próprias continuam **MIT**. Nenhuma linha de `third-party/` ou de `combined/` é copiada para
  elas, e o binário não embute lista nenhuma.
- O `REUSE.toml` declara a licença de cada arquivo.

## Consequências

- Quem quer cobertura máxima usa um arquivo só. Quem não pode redistribuir GPL usa `content/`.
- O `raft` é seguido pela licença de origem, a mais restrita, e não pela que o SecLists declara.
- A `combined/directories.txt` tem cerca de 16 vezes mais linhas que a lista própria e herda o que há nas outras duas,
  como nomes próprios.
- `crates/wlbr/tests/third_party.rs` falha se uma lista de terceiros mudar ou perder a licença. Que um termo não foi
  copiado de lá, só a revisão garante.
- A origem exata da `common_pt-br.txt` continua em aberto. Por isso ela só é usada separada ou dentro da combinada.
- É a leitura das licenças por quem mantém o projeto, não um parecer jurídico ([aspectos legais](../legal.md)).

## Rever quando

Os autores do `raft` mudarem a licença, ou surgir uma lista geral mais atual com licença permissiva.
