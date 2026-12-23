# Como contribuir

Obrigado por querer ajudar. Este guia explica o que aceitamos e como enviar.

## Antes de começar

- Leia o [Código de Conduta](CODE_OF_CONDUCT.md).
- Para mudança grande (nova lista, nova stack, mudança de regra de coleta), abra uma issue antes do PR.
- Não envie dados pessoais, dados vazados, URLs completas de sistemas reais, nomes de clientes ou credenciais. PR com isso é fechado e o conteúdo é removido.

## O que aceitamos

- Termos novos para `setores/`, em português do Brasil.
- Rotas e arquivos de frameworks para `frameworks/`.
- Correções nos scripts, nos testes e na documentação.
- Novos alvos de teste em `tests/alvos/`.

## Critério de entrada

Um termo de `frameworks/` só entra se não estiver em nenhuma lista de `Discovery/Web-Content/` do SecLists. Rode `uv run scripts/diff_seclists.py` e anexe o resultado ao PR. Nas listas em português, a sobreposição é só uma métrica: termos em inglês que o SecLists já tem ficam de fora.

## Arquivos gerados

`conteudo/`, `parametros/`, `api/` e `subdominios/` são gerados. Não edite à mão. Edite `setores/` e rode:

```bash
uv run scripts/gerar.py
```

O CI falha se os arquivos gerados não estiverem em sincronia.

## Preparar o ambiente

```bash
uv sync
uv run pre-commit install
uv run pytest
uv run ruff check .
```

Requer Python 3.12 ou mais novo.

## Formato das listas

- UTF-8, quebra de linha LF, um termo por linha.
- Minúsculas, sem linhas vazias, sem duplicadas, ordenado.
- Sem espaços nas pontas. Sem barra inicial, salvo nas listas de endpoints.

## Commits e PR

- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/), em português: `feat(setores): adiciona termos de saude`.
- Um assunto por PR. Descreva o que muda e por quê.
- O PR passa quando o CI está verde: formato, sincronia dos gerados, checagem de dados pessoais, `gitleaks` e CodeQL.

## Reportar problemas

Use os modelos de issue. Falha de segurança no próprio projeto não vai em issue pública: veja o [SECURITY.md](SECURITY.md).
