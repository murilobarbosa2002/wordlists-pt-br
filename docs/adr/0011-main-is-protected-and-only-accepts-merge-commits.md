# ADR-0011: A main é protegida e só aceita merge commit

## Status

Aceito (2026-12-23). Emendado (2026-12-25): o check `flow` passa a ser obrigatório. Emendado (2026-12-27): o `site`, que
monta a documentação, também, e são nove. A decisão é a mesma.

## Contexto

Os hooks rodam na máquina de cada um e dá para contorná-los. Sem uma barreira no servidor, a regra de só entrar código
com testes passando ([ADR-0004](0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md))
depende de ninguém errar.

O GitHub oferece três formas de merge. O squash junta os commits num só e perde o detalhe de cada mensagem. O rebase
cria commits novos, sem a assinatura de quem os fez. O merge commit mantém os commits como foram escritos e assinados.

## Decisão

- A `main` exige pull request e nove checks verdes: `analyze`, `commits`, `dependencies`, `flow`, `hooks`,
  `quality (ubuntu-latest)`, `quality (windows-latest)`, `secrets` e `site`.
- A regra vale também para quem administra o repositório.
- Só o merge commit está habilitado. Force push e exclusão da `main` são recusados.
- Nenhum workflow escreve na `main`.

## Consequências

- Um check obrigatório que é renomeado trava todos os pull requests até a proteção ser atualizada no GitHub.
- O PR não precisa estar em dia com a `main` para entrar. Dois PRs verdes podem, juntos, quebrar algo: o CI da `main`
  depois do merge é que mostra.
- Nenhuma aprovação é exigida, porque só uma pessoa mantém o projeto.
- É uma configuração do GitHub, não um arquivo. Se for desligada, nada no repositório a restaura.

## Rever quando

O projeto tiver uma segunda pessoa mantendo, que possa aprovar os pull requests, ou dois PRs verdes quebrarem a `main`.
