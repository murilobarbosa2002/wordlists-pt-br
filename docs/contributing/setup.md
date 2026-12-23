# Montar a máquina

O projeto roda em Windows e Linux; o CI testa nos dois. O macOS não é testado.

## O que instalar

| Ferramenta | Para quê | Como |
| --- | --- | --- |
| Rust | Compilar o `wlbr`. O `rust-toolchain.toml` escolhe a versão e traz `clippy` e `rustfmt` | [rustup.rs](https://rustup.rs), ou `winget install Rustlang.Rustup` no Windows |
| `just` | Rodar os mesmos comandos do CI | `winget install Casey.Just`, ou `cargo install just` |
| Python 3.12 ou mais novo | Só para os hooks (`pre-commit` e os scripts de `scripts/hooks`) | python.org |
| `pre-commit` | Instalar os hooks de commit | `python -m pip install --user pre-commit` |
| `gh` | Issues, pull requests e o acompanhamento do CI | [cli.github.com](https://cli.github.com) |
| `cargo-deny` e `cargo-audit` | Auditar dependências (opcional; o CI roda os dois) | `cargo install cargo-deny cargo-audit --locked` |

Um terminal aberto antes da instalação não enxerga o `cargo` nem o `just`. No Windows, o `cargo` fica em
`%USERPROFILE%\.cargo\bin`.

## Primeira vez

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git
cd wordlists-pt-br
pre-commit install   # instala os hooks de commit, de mensagem e de push
just check           # formatação, clippy, testes e checagem das listas
```

`just check` é o que o CI roda. Se ele passa na sua máquina, o job de qualidade passa no CI.

## Os comandos do dia a dia

| Comando | O que faz |
| --- | --- |
| `just check` | `lint`, `testar` e `listas` de uma vez |
| `just fmt` | Formata o código |
| `just lint` | Confere a formatação e roda o `clippy` sem avisos |
| `just testar` | `cargo test --workspace` |
| `just listas` | `wlbr verificar` e `wlbr gerar --verificar` |
| `just hooks` | Todos os hooks do pre-commit em todos os arquivos |
| `just auditar` | `cargo deny check` e `cargo audit` |
| `python -m pytest scripts` | Os testes dos scripts Python dos hooks |

## Uma worktree por issue

Cada issue tem a sua branch numa pasta própria, para não trocar de branch onde outra pessoa ou outro agente trabalha:

```bash
git fetch origin
git worktree add ../wordlists-pt-br-42 -b fix/42-descricao-curta origin/main
git branch --unset-upstream        # a branch nasce rastreando a main: tire isso antes de qualquer push
```

Quando o PR for mergeado: `git worktree remove ../wordlists-pt-br-42` e `git branch -d fix/42-descricao-curta`.

Os hooks do `pre-commit` valem em toda worktree, e a lista local de nomes de clientes é lida do `.git` comum a todas
([privacidade](privacy.md#a-lista-local-de-nomes-bloqueados)).

## O que não rodar

- **`wlbr coletar` contra o Wayback Machine** sem um pedido expresso: ele fala com um serviço de terceiros e os
  [termos do Internet Archive](../legal.md) valem. Os testes usam um servidor simulado e nunca fazem requisição real.
- **Nada que grave em `dados/` e dê `git add -f`:** essa pasta pode conter dado pessoal e o Git a ignora de propósito.
- **`--no-verify`:** os hooks existem para barrar o que o CI barraria depois.
