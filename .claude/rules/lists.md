---
paths:
  - "setores/**"
  - "sementes/**"
  - "conteudo/**"
  - "parametros/**"
  - "api/**"
  - "subdominios/**"
  - "frameworks/**"
  - "third-party/**"
  - "combined/**"
  - "ranking/**"
  - "config/**"
---

# Listas e configuração

Convenções completas em `docs/contributing/lists.md` e `docs/contributing/privacy.md`.

- Um termo por linha, em UTF-8 com quebra de linha LF, sem linha vazia, sem duplicada, sem espaço nas pontas e sem
  dado pessoal. `wlbr verificar` confere isso.
- `setores/` e `sementes/` são a fonte escrita à mão. O que está em `conteudo/` e `parametros/` é **gerado** por
  `wlbr gerar`, e `combined/directories.txt`, por `wlbr combine`, nessa ordem: não se edita à mão, e o CI falha se
  estiver fora de sincronia. `third-party/` não se edita, e nada dali é copiado para as listas MIT.
- A linha `#! sem-plural` no início de um arquivo manual desliga o plural dele. A
  linha `#! literal` desliga todas as variações e mantém as maiúsculas, para caminhos exatos.
- Um termo só entra se for vocabulário genérico, de fonte pública ou de conhecimento geral. **Nada vem de cliente ou de
  teste real**, nem anonimizado: use a skill `review-lists` e o agente `privacy-reviewer` antes de qualquer PR de
  listas.
- Cada fonte nova, e a data da consulta, vai em `docs/sources.md`, ou em `docs/framework-sources.md` se for de
  `frameworks/`. Um arquivo de `frameworks/` tem de servir sozinho: a sobreposição com o SecLists (`wlbr diff`) é só uma
  métrica, que vai no PR. Ele é usado como está, sem gerador, e um arquivo novo entra também em `frameworks/README.md`.
- Em `frameworks/`, nada que só exista numa instalação, que entregue dado pessoal sem login ou que desligue algo com uma
  simples visita. A fonte citada é quem faz o produto, nunca um órgão ou empresa que o usa.
- `ranking/ranking.tsv` guarda só termo, tipo, ocorrências e domínios, agregados. O que é bruto fica em `dados/`,
  que o Git ignora e um hook barra.
- Uma mudança nas regras de corte (`config/coleta.toml`) muda o que a coleta produz: descreva o efeito no PR.
- Um PR de listas só é mergeado depois do ok do mantenedor.
