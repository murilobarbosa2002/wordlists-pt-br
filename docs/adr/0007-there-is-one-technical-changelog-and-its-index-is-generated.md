# ADR-0007: Há um só histórico, o técnico, e o índice é gerado

## Status

Aceito (2026-12-23). Emendado (2026-12-27): a GitHub Release passa a sair da página da versão sozinha
([ADR-0021](0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)), e a página de uma versão
fechada pode ser editada num caso. A decisão é a mesma. Emendado (2026-12-31): o texto de uma versão sai só da página
dela. O da versão final juntava as linhas dos pré-lançamentos, que contam consertos de defeitos que nenhuma versão final
teve e limites que a seguinte já tirou. O custo é que quem fecha a versão final escreve o texto dela e o confere contra o
programa.

## Contexto

Um `CHANGELOG.md` escrito à mão mistura dois leitores: quem usa as listas quer saber o que ganhou, e quem mantém o
projeto quer o motivo, os limites e os testes. Manter dois changelogs resolve isso, mas dobra o trabalho, e um acaba
contradizendo o outro.

## Decisão

- O histórico é um só, o técnico, em `docs/releases/`: `unreleased.md` e uma página por versão.
- Nas seções que mudam algo para quem usa, cada entrada traz a linha `**Para quem usa:**`. Ela vira o texto da GitHub
  Release daquela versão, e só dela.
- O `CHANGELOG.md` da raiz é só a tabela de índice, gerada por `just changelog-index`. Ninguém o edita à mão.
- `just changelog-check`, dentro do `just check`, recusa uma página fora do formato ou um índice velho.
- Uma versão fechada não é editada, a não ser para tirar da página [um dado que não devia estar
  nela](../contributing/privacy.md#numa-versão-publicada).

O guia está em [`docs/releases/README.md`](../releases/README.md).

## Consequências

- Quem abre o `CHANGELOG.md` precisa de mais um clique para ler as mudanças.
- O `just check` passa a exigir Python ([ADR-0008](0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md)).
- A conferência olha o formato, não se uma mudança deixou de ser registrada.

## Rever quando

O projeto lançar versões com frequência, e as pessoas que usam as listas pedirem um changelog só delas.
