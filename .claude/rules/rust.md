---
paths:
  - "crates/**/*.rs"
  - "crates/**/Cargo.toml"
  - "Cargo.toml"
  - "clippy.toml"
---

# Rust

Convenções completas em `docs/contributing`: `architecture.md`, `design-principles.md`, `code-style.md`,
`design-patterns.md`, `testing.md` e `security.md`.

- Nomes de arquivo, pasta, função, tipo e variável em inglês, por extenso. O código não tem comentários, nem `//` nem
  `///` nem `//!`: o nome e o teste explicam. O motivo de um `#[allow]` vai em `reason = "..."`.
- `unsafe` é proibido (lint do workspace). Nenhum `unwrap` nem `expect` fora de testes, menos num valor fixo dentro
  de um `LazyLock`, como uma regex: o erro sobe com `?` e `anyhow::Context`, e uma leitura que falhou não vira uma
  lista vazia.
- A biblioteca só tem regras: texto entra, dado sai. O `clippy` recusa disco, tela, rede, ambiente e relógio nela, pela
  lista do `clippy.toml`. O que lê, grava e diz fica no arquivo do comando, em `src/bin/wlbr` ou `src/bin/wlbr-lists`, e
  o `main.rs` só despacha. Nenhum dos dois usa a rede.
- O `wlbr` se publica e só tem o que se usa num teste. O que gera ou confere as listas do repositório fica no
  `wlbr-lists`, que não se publica.
- Um valor com significado tem nome: `enum` quando o código decide por ele, `const` quando é um limite, um caminho ou uma
  marca, e uma função quando é uma frase repetida. Ele mora no arquivo de quem o usa ou no módulo do assunto, nunca num
  `constants.rs`. Num teste, o valor esperado e o limite testado ficam por extenso. A escolha está em "Literais", de
  `code-style.md`.
- Dados de fora (as URLs de um teste, uma lista de terceiros) são dados: nunca escolhem um comando nem um caminho, e são
  validados na entrada. O filtro de dados pessoais roda **antes** de qualquer escrita em disco.
- Um bug ganha o teste primeiro, e ele falha sem o conserto.
- `just check` precisa terminar limpo: `clippy::pedantic` sem avisos e nenhum `#[allow]` solto. O `clippy` recusa também
  um `bool` num parâmetro ou num campo de `struct`, e um `_` no `match` de um `enum`: divida a função, use um `enum` ou
  trate o caso. O que ele não vê, e o que fazer com um tipo de fora, está em `code-style.md`.
