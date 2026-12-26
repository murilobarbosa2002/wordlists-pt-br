---
paths:
  - "crates/**/*.rs"
  - "crates/**/Cargo.toml"
  - "Cargo.toml"
---

# Rust

Convenções completas em `docs/contributing`: `architecture.md`, `design-principles.md`, `code-style.md`,
`design-patterns.md`, `testing.md` e `security.md`.

- Nomes de arquivo, pasta, função, tipo e variável em inglês, por extenso. O código não tem comentários, nem `//` nem
  `///` nem `//!`: o nome e o teste explicam. O motivo de um `#[allow]` vai em `reason = "..."`.
- `unsafe` é proibido (lint do workspace). Nenhum `unwrap` nem `expect` fora de testes: o erro sobe com `?` e
  `anyhow::Context`, e uma leitura que falhou não vira uma lista vazia.
- O núcleo é puro: filtro de dados pessoais, leitura de URL, geração e lista do alvo não fazem entrada nem saída. Em
  código novo, o disco e as mensagens ficam no arquivo do comando, em `src/bin/wlbr`, e o `main.rs` só despacha. O que
  ainda foge disso está em `architecture.md`, com o passo que o muda. O `wlbr` não usa a rede.
- Um estado ou tipo é um `enum`, não uma string solta, e um valor com significado é uma constante com nome.
- Dados de fora (as URLs de um teste, uma lista de terceiros) são dados: nunca escolhem um comando nem um caminho, e são
  validados na entrada. O filtro de dados pessoais roda **antes** de qualquer escrita em disco.
- Um bug ganha o teste primeiro, e ele falha sem o conserto.
- `just check` precisa terminar limpo: `clippy::pedantic` sem avisos e nenhum `#[allow]` solto.
