---
name: record-change
description: Registrar uma mudança no changelog técnico, em docs/releases/unreleased.md. Use antes de terminar qualquer mudança de comportamento, build, segurança, testes ou documentação, e antes de abrir o pull request.
---

# Registrar uma mudança

As regras estão em `docs/releases/README.md`. Leia-o: o formato é verificado por `just changelog-check`.

O `CHANGELOG.md` da raiz é só a tabela de índice, **gerada**: nunca o edite à mão. O histórico vive em `docs/releases/`.

1. Abra `docs/releases/unreleased.md`. Se o trabalho continua uma entrada que já está lá, atualize essa entrada em vez
   de criar outra.
2. Escreva a entrada, em português, na seção dela, **na ordem das seções**: Adicionado, Alterado, Corrigido, Removido,
   Segurança, Build e publicação, Testes, Documentação. Diga o que muda, por quê, como funciona, onde está, os limites e
   os testes. O que não foi verificado vai em **Limites**: diga que não foi, em vez de omitir. O jeito de escrever está
   em `docs/contributing/writing.md`.
3. Nas cinco primeiras seções, a entrada termina com `**Para quem usa:**`, o que a pessoa que usa as listas ou o CLI
   percebe, em palavras simples. Se não muda nada para ela, comece por "não aparece, porque": só assim a linha fica fora
   da GitHub Release. As outras são publicadas: um parágrafo só, sem caminhos, nomes de código, commits, endereços nem
   detalhes de segurança que não sejam públicos.
4. Se a mudança corrige um bug, registre-o também em `docs/bugs`, no mesmo pull request: a seção no arquivo da categoria
   e a linha no índice. O modelo está em `docs/bugs/README.md`. Diga a causa raiz, a versão do conserto ("ainda não
   lançada", até alguém fechar a versão) e como saber que o bug não voltou, e o que o registro da época não conta, em
   vez de inventar.
5. Atualize o `Resumo` do `unreleased.md` se a mudança altera o que a versão traz.
6. Rode `just changelog-index` e depois `just changelog-check`.

Nunca edite a página de uma versão já fechada, a não ser para tirar um dado que não devia estar nela
(`docs/contributing/privacy.md`), nem mude a versão do workspace à mão: `just release X.Y.Z` faz isso.

Documentação interna, CI e refatoração sem efeito visível também entram (seções Build e publicação, Testes e
Documentação), porque este é o histórico técnico. Termine dizendo em que seção a entrada foi, se o resumo mudou e se um
bug foi registrado.
