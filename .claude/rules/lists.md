---
paths:
  - "vocabulary/**"
  - "lists/**"
  - "third-party/**"
---

# Listas

Convenções completas em `docs/contributing/lists.md` e `docs/contributing/privacy.md`.

- Um termo por linha, em UTF-8 com quebra de linha LF, sem linha vazia, sem duplicada, sem espaço nas pontas e sem dado
  pessoal. O termo se junta ao endereço do alvo: sem acento, sem espaço no meio, sem barra na ponta e sem `://`. Um
  comentário só existe no vocabulário. `wlbr-lists verify` confere isso.
- `vocabulary/sectors/` e `vocabulary/seeds/` são a fonte escrita à mão. O que está em `lists/content/` e
  `lists/parameters/` é **gerado** por `wlbr-lists generate`, e `lists/combined/directories.txt`, por
  `wlbr-lists combine`, nessa ordem: não se edita à mão, e o CI falha se estiver fora de sincronia. `third-party/` não
  se edita, e nada dali é copiado para as listas MIT.
- A linha `#! no-plural` no início de um arquivo manual desliga o plural dele. A linha `#! literal` desliga todas as
  variações e mantém as maiúsculas, para caminhos exatos. `#! technology` põe o arquivo na lista de primeira passada, e
  `#! action` o deixa fora dela. Outra linha que comece por `#!` é um erro. Um termo de `00-core.txt` que executa uma
  ação numa visita entra também em `01-actions.txt`.
- Um termo só entra se for vocabulário genérico, de fonte pública ou de conhecimento geral. **Nada vem de cliente ou de
  teste real**, nem anonimizado: use a skill `review-lists` e o agente `privacy-reviewer` antes de qualquer PR de
  listas.
- Cada fonte nova, e a data da consulta, vai em `docs/sources.md`, ou em `docs/framework-sources.md` se for de
  `lists/frameworks/`. Um arquivo de `lists/frameworks/` tem de servir sozinho: a sobreposição com o SecLists
  (`wlbr-lists diff`) é só uma métrica, que vai no PR. Ele é usado como está, sem gerador, e um arquivo novo entra
  também em `lists/frameworks/README.md`.
- Em `lists/frameworks/`, nada que só exista numa instalação, que entregue dado pessoal sem login ou que desligue algo
  com uma simples visita. A fonte citada é quem faz o produto, nunca um órgão ou empresa que o usa.
- Uma lista do `wlbr target` tem nomes de um alvo real e nunca entra no repositório.
- Um PR de listas só é mergeado depois do ok do mantenedor.
