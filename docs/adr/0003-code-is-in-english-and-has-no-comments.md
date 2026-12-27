# ADR-0003: O código é em inglês e não tem comentários

## Status

Aceito (2026-12-23). Emendado (2026-12-27): a descrição de cada receita do `justfile` também é aceita. A decisão é a
mesma.

## Contexto

O Rust, o Python e as bibliotecas que o projeto usa já são em inglês, e nomes em português criam linhas nas duas
línguas. Um comentário, por sua vez, não é testado: quando o código muda e ele não, passa a dizer uma coisa errada.

## Decisão

- **Nomes em inglês:** módulo, função, tipo, variável, teste e subcomando do CLI.
- **Nenhum comentário no código-fonte:** nem `//`, `///` ou `//!` no Rust, nem `#` ou docstring no Python. O nome e o
  teste explicam. O motivo de um `#[allow]` vai em `reason = "..."`, e a ajuda do CLI, no atributo do `clap`.
- **Continuam em português** as mensagens que uma pessoa lê.
- **Arquivos de configuração** (workflows, TOML e `justfile`) podem ter um comentário curto sobre um porquê que não é
  óbvio. No `justfile`, a última linha antes de uma receita diz o que ela faz, para o `just --list`.

Os detalhes estão em [estilo de código](../contributing/code-style.md).

## Consequências

- Um porquê que não cabe num nome vai para o commit, para o changelog ou para um ADR, longe da linha que ele explica.
- O código anterior a esta decisão foi trocado de uma vez. O histórico do Git guarda os comentários, e o `git blame`
  de quase todo arquivo aponta para essa troca.
- Nenhum lint recusa um comentário. Quem revisa confere.

## Rever quando

Um trecho precisar de um porquê que nem o nome, nem o teste, nem um ADR consigam dizer.
