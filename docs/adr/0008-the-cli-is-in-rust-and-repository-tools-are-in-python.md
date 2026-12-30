# ADR-0008: O CLI é em Rust, e as ferramentas do repositório, em Python

## Status

Aceito (2026-12-23). Emendado (2026-12-27): a coleta saiu do `wlbr` ([ADR-0018](0018-wlbr-does-not-collect-sites.md)), e
o texto deixa de citá-la. O empacotamento das versões
([ADR-0021](0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)) e o site da documentação
([ADR-0022](0022-the-documentation-site-is-built-from-docs-with-zensical.md)) entram nas ferramentas em Python. Emendado
(2026-12-30): o que gera e confere as listas saiu do `wlbr` para o `wlbr-lists`, também em Rust, que não se publica
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma.

## Contexto

O plano inicial era montar as listas com scripts em Python. Quando o CLI passou a ser parte do produto, a distribuição
pesou: um programa em Python exige o interpretador e as dependências na máquina de quem vai usá-lo, e um binário em
Rust, não.

Os hooks de commit têm outro público, que é quem desenvolve o projeto. O `pre-commit`, que os roda, já depende de
Python.

## Decisão

- **O `wlbr` e o `wlbr-lists` são em Rust,** em `crates/`, no mesmo repositório das listas. Tudo o que filtra, gera ou
  confere uma lista é de um dos dois.
- **Os hooks, o changelog, o empacotamento, a conferência dos textos, o site e o apoio à refatoração são em Python,** em
  `scripts/`, só com a biblioteca padrão. Eles não vão para quem usa as listas.
- Não há uma terceira linguagem. Um `justfile` junta os comandos.

## Consequências

- Uma versão do projeto traz as listas e o programa que as gera, e o CI confere que os dois batem.
- Quem contribui precisa de Rust e de Python, mesmo para mudar só uma lista, porque o `just check` usa os dois.
- São duas suítes de teste: `cargo test`, no `just check`, e `pytest`, no hook de commit e no job `hooks`.

## Rever quando

Os scripts em Python crescerem a ponto de precisar de dependências, ou de repetir uma regra que já está no `wlbr`.
