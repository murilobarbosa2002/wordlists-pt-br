# Mesmos comandos localmente e no CI: `just check` é o que o job `quality` roda.
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

default: check

# Formata o código.
fmt:
    cargo fmt --all

# Formatação e clippy, sem avisos.
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

# Testes unitários, de propriedades e de integração.
test:
    cargo test --workspace

# Checagens de dados: qualidade das listas e sincronia com o que o `wlbr-lists generate` produz.
lists:
    cargo run --quiet -p wlbr-lists -- verify
    cargo run --quiet -p wlbr-lists -- generate --check
    cargo run --quiet -p wlbr-lists -- combine --check

# Formato das páginas de docs/releases e índice do CHANGELOG.md em dia.
changelog-check:
    python scripts/changelog/changelog.py check

# Refaz o CHANGELOG.md a partir das páginas de docs/releases.
changelog-index:
    python scripts/changelog/changelog.py index

# Fecha a versão: cria a página, zera o unreleased.md, muda a versão do workspace e a dos bugs e refaz o índice.
release version:
    python scripts/changelog/changelog.py release {{version}}

# Mostra o texto da GitHub Release de uma versão fechada.
release-notes version:
    python scripts/changelog/release_notes.py {{version}}

# Cria e assina, só neste computador, a tag de uma versão fechada. O envio é à mão.
tag version commit="HEAD":
    python scripts/changelog/release_tag.py create {{version}} --commit {{commit}}

# Tudo o que o CI exige no código, nas listas e no changelog.
check: lint test lists changelog-check

# Fica sem o hook que recusa commit na main, porque ele falharia para quem só confere os arquivos com a main aberta.
# Hooks do pre-commit em todos os arquivos (precisa do pre-commit instalado).
hooks $SKIP="no-commit-to-branch":
    pre-commit run --all-files

# Monta o site da documentação em target/site/html. Precisa do que está em scripts/site/requirements.txt.
site:
    python scripts/site/build_site.py

# Auditoria de dependências (precisa de cargo-deny e cargo-audit instalados).
audit:
    cargo deny check
    cargo audit

# Binário otimizado em target/release/wlbr.
build:
    cargo build --release -p wlbr
