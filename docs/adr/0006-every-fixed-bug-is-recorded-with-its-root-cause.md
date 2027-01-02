# ADR-0006: Todo bug corrigido é registrado com a causa raiz, em docs/bugs

## Status

Aceito (2026-12-23). Emendado (2026-12-25): a pasta `docs/bugs` passou a existir, e a skill `record-change` e o modelo
de PR pedem a entrada. Emendado (2026-12-28): a entrada diz também a primeira versão com o conserto, e os bugs do
`wlbr target` ganham uma página própria. Emendado (2026-12-29): a senha que ainda vai para a lista do alvo só fica numa
issue quando a tabela do ADR-0017 manda. Emendado (2026-12-30): o limite fica escrito em [a lista do
alvo](../guide/target-list.md), e não mais no `README.md`. Emendado (2026-12-31): o `just release` escreve o número da
versão nas entradas, e o `just tag` recusa a que não tem um número nem "não há". A decisão é a mesma. Emendado
(2027-01-02): o limite fica escrito em [o que foi medido na lista do
alvo](../guide/target-list-measurements.md), que era parte da página da lista do alvo.

## Contexto

O commit diz o que mudou, e o changelog, o que uma versão traz. Nenhum dos dois guarda como um bug foi encontrado, por
que ele existia e o que prova que ele sumiu.

Dois casos deste repositório mostram o custo. O hook que barra nomes de clientes passava sem checar nada dentro de uma
worktree, em silêncio. E um teste que roda `git` herdou as variáveis do hook e agiu no repositório real. Quem escreve o
próximo hook ou o próximo teste não descobre isso lendo o código.

## Decisão

- Todo bug corrigido ganha uma entrada em `docs/bugs/`, na mesma branch da correção: o que aconteceu, a causa raiz, como
  foi encontrado, o impacto, a correção, a primeira versão com ela e como saber que ele não voltou.
- Um índice lista todas, e ele é lido antes de um trabalho que não seja trivial.
- O que o registro da época não diz fica dito, em vez de ser inventado.
- Um bug aberto fica numa issue. A exceção é a senha que ainda vai para a lista do alvo: a que não vira issue pela
  tabela do [ADR-0017](0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) é um limite,
  escrito em [o que foi medido na lista do
  alvo](../guide/target-list-measurements.md). Uma falha de segurança segue o [`SECURITY.md`](../../SECURITY.md) e
  só é registrada aqui depois de corrigida.

## Consequências

- Cada correção custa mais uma entrada, além do changelog. Quem usa uma versão antiga descobre pela entrada se o
  conserto já está nela.
- Uma entrada nova diz "ainda não lançada", e fechar a versão troca isso pelo número.
- [`docs/bugs`](../bugs/README.md) começa com os bugs corrigidos antes de a pasta existir.
- Nenhuma ferramenta cobra a entrada. A skill `record-change` e o modelo de PR a pedem, e a revisão confere.

## Rever quando

As entradas deixarem de ser escritas ou lidas.
