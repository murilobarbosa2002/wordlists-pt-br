---
paths:
  - "scripts/**"
---

# Scripts Python

Convenções completas em `docs/contributing/code-style.md` (seção Python), `docs/contributing/testing.md` e, para um hook
ou um script que lê a saída do `git`, `docs/contributing/security.md`.

- Só a biblioteca padrão. O que gera ou confere uma lista do repositório é do `wlbr-lists`, e o que monta a
  lista de um alvo, do `wlbr`, os dois em Rust.
- Nomes em inglês, nenhum comentário nem docstring, e as mensagens em português.
- Um processo roda com os argumentos numa lista, nunca com `shell=True`. Um valor de fora não vira opção do comando.
- Sai com `os.EX_OK`, com `PROBLEMS_FOUND` quando recusa ou acha um problema, e com `2` quando é chamado errado.
- O teste fica ao lado, em `test_<script>.py`. Um teste que roda `git` tira as variáveis `GIT_*` herdadas, senão age no
  repositório real, e desliga a configuração global, que pode exigir assinatura.
- O `just check` não roda estes testes: rode `python -m pytest scripts`.
