# ADR-0009: O repositório usa o formato de objetos SHA-256

## Status

Aceito (2026-12-23). Emendado (2026-12-25): o `pre-commit` falha ao apagar uma branch, e há saída. Emendado
(2026-12-27): o atestado e a release imutável funcionam. A decisão é a mesma.

## Contexto

O repositório nasceu com o formato SHA-256 do Git, de hashes com 64 caracteres. No primeiro envio, todos os jobs do CI
falharam: o `actions/checkout` na v4 não encontrava o commit.

Converter para SHA-1 resolveria, mas obrigaria a reescrever e reenviar todo o histórico, para trocar um hash mais forte
por um mais fraco. Com o `actions/checkout` na v7, os mesmos jobs passaram sem conversão.

## Decisão

- O repositório continua em SHA-256.
- Todo workflow usa `actions/checkout` na **v7 ou mais nova**.

## Consequências

- Um script que supõe hashes de 40 caracteres não funciona aqui.
- Uma ferramenta que só conhece SHA-1 pode falhar aqui, e o erro costuma parecer outra coisa, como um commit que não
  existe. Ao adotar uma, teste num push real antes de confiar.
- **Com os hooks instalados, `git push origin --delete` falha:** o `pre-commit` 4.7.0 só reconhece o hash zero de 40
  dígitos, e o [relato](https://github.com/pre-commit/pre-commit/issues/3664) continua aberto. O formato fica, porque há
  saída: o GitHub apaga a branch no merge, e para as outras há um comando em
  [issues, branches e pull requests](../contributing/issues-branches-and-pull-requests.md#depois-do-merge). Um hook
  próprio que corrigisse o hash seria mais um passo de instalação em cada clone.
- Em dezembro de 2026, não foi encontrada uma página oficial do GitHub que garanta o suporte a SHA-256. O que há é a
  prova prática: push, pull request, merge, Actions, CodeQL, atestado e release imutável funcionam. O
  `gh attestation verify` foi conferido nos arquivos da `0.1.0-rc.1`.

## Rever quando

O GitHub limitar esse formato, ou uma ferramenta de que o projeto precisa não funcionar com ele. Quando o `pre-commit`
corrigir o relato acima, tire da página do fluxo o que ela diz sobre `git push origin --delete`.
