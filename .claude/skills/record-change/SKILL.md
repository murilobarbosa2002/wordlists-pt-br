---
name: record-change
description: Registrar uma mudança no CHANGELOG.md. Use ao terminar uma mudança que aparece para quem usa as listas ou o CLI wlbr, e antes de abrir o pull request.
---

# Registrar a mudança

O `CHANGELOG.md` segue o Keep a Changelog. Quem o lê usa as listas ou o CLI: escreva para essa pessoa, não para quem
fez a mudança.

1. Decida se a mudança aparece para quem usa. Documentação interna, CI e refatoração sem efeito visível **não** entram;
   diga isso no pull request em vez de acrescentar uma linha vazia.
2. Abra `CHANGELOG.md` e acrescente a linha em `## [Não lançado]`, no grupo certo: **Adicionado**, **Alterado**,
   **Corrigido**, **Removido** ou **Segurança**. Crie o grupo se ele ainda não existir ali.
3. Uma linha por mudança, em português, no presente, dizendo o que mudou para quem usa: o subcomando, a lista, o
   comportamento. Cite o nome do comando ou do arquivo entre crases. Sem número de issue, sem o nome de quem pediu, sem
   "conforme conversado".
4. Uma mudança que quebra algo que funcionava (formato de arquivo, nome de subcomando, opção) vai em **Alterado** ou
   **Removido**, com o que a pessoa precisa fazer.
5. Não mexa nas seções de versões já lançadas.

Termine dizendo em que grupo a linha entrou, ou por que nenhuma entrou.
