---
name: create-adr
description: Escrever, emendar ou substituir um Architecture Decision Record em docs/adr. Use quando uma decisão restringe o trabalho futuro, é cara de reverter ou vai contra um ADR existente, e quando o mantenedor pede para registrar uma decisão.
---

# Criar um ADR

Um ADR registra uma decisão que **foi tomada** pelo mantenedor. Se ela ainda está em aberto, mostre as opções e
pergunte primeiro. Nunca invente uma decisão para registrá-la.

1. Leia `docs/adr/README.md` e, por inteiro, todo ADR sobre o assunto. Se a pasta ainda não existir, pare e avise: ela
   é criada pela issue dos ADRs. Se um ADR já decide isso, siga-o, emende-o ou substitua-o abertamente.
2. Pegue o próximo número livre, contando todas as branches e worktrees: `git fetch`, e depois
   `git log --all --format= --name-only -- docs/adr | sort -u`. Outra branch pode ter pegado um número que a `main` não
   mostra. Um número nunca é reusado.
3. Crie `docs/adr/NNNN-the-decision-in-a-sentence.md`, em português; só o nome do arquivo fica em inglês:

   ```md
   # ADR-NNNN: A decisão, numa frase

   ## Status

   Aceito (AAAA-MM-DD)

   ## Contexto

   O problema, com o que foi medido, e por que a saída óbvia não funciona.

   ## Decisão

   O que vale daqui em diante. Nomeie o arquivo ou o comando que garante isso.

   ## Consequências

   O que fica mais fácil, o que fica mais difícil e o que a decisão não resolve.
   ```

4. Acrescente a linha ao índice em `docs/adr/README.md`, no mesmo commit. Um ADR que emenda ou substitui outro muda
   o status do antigo e aponta para o novo.
5. Uma decisão nova que contraria uma convenção em `docs/contributing/` atualiza a página no mesmo trabalho.
6. Escreva o contexto nos termos do projeto, para quem nunca viu a conversa. Nada de "o mantenedor pediu".

Mostre o texto completo ao mantenedor antes do commit.
