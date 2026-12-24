# ADR-0001: Registrar as decisões de arquitetura

## Status

Aceito (2026-12-23)

## Contexto

Várias escolhas deste repositório não se explicam pelo código: o formato SHA-256, o macOS fora do CI, uma lista GPL ao
lado de listas MIT. Sem o motivo escrito, quem chega depois refaz a pergunta ou desfaz a escolha sem saber o que ela
evitava.

## Decisão

- Uma decisão relevante ganha um ADR curto em `docs/adr/`. Relevante quer dizer que ela limita o trabalho futuro, é cara
  de reverter, ou uma pessoa razoável escolheria outra coisa.
- Só entra uma decisão **confirmada por quem mantém o repositório**. Uma proposta em aberto fica numa issue.
- O número é sequencial e nunca é reaproveitado. Uma decisão revertida ganha um ADR novo, e o antigo fica onde está, com
  o status apontando para ele.
- Cada ADR tem Status, Contexto, Decisão, Consequências e Rever quando. O modelo está na skill `create-adr`.

## Consequências

- As páginas de `docs/contributing` dizem como o projeto trabalha; os ADRs dizem por quê.
- Uma escolha comum e fácil de desfazer não ganha ADR: ela aparece no código e no commit.
- Nenhuma ferramenta confere se uma decisão deixou de ser registrada. Quem revisa confere.

## Rever quando

Os ADRs deixarem de ser lidos antes das mudanças, ou ficarem tantos que o índice não ajude mais a achar o certo.
