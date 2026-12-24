---
paths:
  - "setores/**"
  - "sementes/**"
  - "conteudo/**"
  - "parametros/**"
  - "api/**"
  - "subdominios/**"
  - "frameworks/**"
  - "ranking/**"
  - "config/**"
---

# Listas e configuração

- Um termo por linha, em UTF-8 com quebra de linha LF, sem linha vazia, sem duplicada, sem espaço nas pontas e sem
  dado pessoal. `wlbr verificar` confere isso.
- `setores/` e `sementes/` são a fonte escrita à mão. O que está em `conteudo/` e `parametros/` é **gerado** por
  `wlbr gerar`: não se edita à mão, e o CI falha se estiver fora de sincronia.
- A linha `#! sem-plural` no início de um arquivo manual desliga o plural dele, para nomes de marcas e produtos. A
  linha `#! literal` desliga todas as variações e mantém as maiúsculas, para caminhos exatos.
- Um termo só entra se for vocabulário genérico com fonte pública. **Nada vem de cliente ou de teste real**, nem
  anonimizado: use a skill `review-lists` e o agente `privacy-reviewer` antes de qualquer PR de listas.
- Cada fonte nova, e a data da consulta, vai em `docs/fontes.md`. Em `frameworks/` só entra o que o SecLists ainda não
  tem, e o resultado de `wlbr diff` vai no PR.
- `ranking/ranking.tsv` guarda só termo, tipo, ocorrências e domínios, agregados. O que é bruto fica em `dados/`,
  que o Git ignora e um hook barra.
- Uma mudança nas regras de corte (`config/coleta.toml`) muda o que a coleta produz: descreva o efeito no PR.
- Um PR de listas só é mergeado depois do ok do mantenedor.
