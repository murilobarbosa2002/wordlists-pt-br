# ADR-0009: O repositório usa o formato de objetos SHA-256

## Status

Aceito (2026-12-23)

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
- Em dezembro de 2026, não foi encontrada uma página oficial do GitHub que garanta o suporte a SHA-256. O que há é a
  prova prática: push, pull request, merge, Actions e CodeQL funcionam.

## Rever quando

O GitHub limitar esse formato, ou uma ferramenta de que o projeto precisa não funcionar com ele.
