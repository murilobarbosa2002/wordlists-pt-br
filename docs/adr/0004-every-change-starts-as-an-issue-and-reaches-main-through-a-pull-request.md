# ADR-0004: Toda mudança começa numa issue e entra na main por um pull request

## Status

Aceito (2026-12-23)

## Contexto

Com push direto, um commit com erro chega à `main` e só depois o CI avisa. E uma mudança sem issue deixa o motivo só na
cabeça de quem a fez.

Mais de uma pessoa ou agente pode trabalhar na mesma máquina. Trocar de branch na mesma pasta mistura os trabalhos.

## Decisão

- **Toda mudança começa numa issue,** com o título no padrão `tipo(escopo): descrição`, em português. Um problema achado
  no meio de outra tarefa vira outra issue, e não entra escondido na branch aberta.
- **Cada issue ganha uma branch** `tipo/N-descricao`, numa worktree própria, a partir da `main` atualizada.
- **Ela entra na `main` só por um pull request,** cujo texto começa por `Closes #N`. Uma issue, um assunto, um PR.
- **O que já foi enviado não se reescreve:** nada de rebase, amend ou force push. Para trazer a `main`, faz-se o merge
  dela na branch.
- **Exceção:** os PRs do Dependabot não têm issue.

## Consequências

- Uma correção de uma linha custa uma issue, uma branch e um PR.
- O histórico guarda o motivo de cada mudança, ligado ao commit que a fez.
- A proteção da `main` ([ADR-0011](0011-main-is-protected-and-only-accepts-merge-commits.md)) obriga o PR. O resto (a
  issue, o nome da branch e o `Closes #N`) depende de revisão até a issue #11 criar uma verificação automática.

## Rever quando

O custo do processo passar a adiar correções pequenas, como erros de digitação na documentação.
