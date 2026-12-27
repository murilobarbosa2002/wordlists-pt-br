# ADR-0004: Toda mudança começa numa issue e entra na main por um pull request

## Status

Aceito (2026-12-23). Emendado (2026-12-25): o check `flow` e os hooks passam a conferir o fluxo, e o nome da branch de
um fork é só um aviso. Emendado (2026-12-26): a issue de uma falha de segurança só é aberta com o conserto pronto. A
decisão é a mesma.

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
- **Exceções:** os PRs do Dependabot não têm issue. Num PR vindo de um fork, o nome da branch fora do padrão só gera um
  aviso, porque trocá-lo fecharia o PR. Uma falha de segurança começa num relatório privado, e a issue dela é aberta
  junto com o PR, quando o conserto está pronto: antes disso, a issue contaria a falha a todo mundo.

## Consequências

- Uma correção de uma linha custa uma issue, uma branch e um PR.
- O histórico guarda o motivo de cada mudança, ligado ao commit que a fez.
- A proteção da `main` ([ADR-0011](0011-main-is-protected-and-only-accepts-merge-commits.md)) obriga o PR, e o check
  `flow` confere o título, o `Closes #N`, a issue e o nome da branch (`scripts/hooks/check_flow.py`).
- O botão "Revert" do GitHub cria uma branch fora do padrão, que o `flow` recusa. Desfazer algo também começa numa issue.

## Rever quando

O custo do processo passar a adiar correções pequenas, como erros de digitação na documentação.
