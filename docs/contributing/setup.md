# Montar a máquina

O projeto roda em Windows e Linux; o CI testa nos dois. O macOS não é testado.

## O que instalar

| Ferramenta | Para quê | Como |
| --- | --- | --- |
| Rust | Compilar o `wlbr` e o `wlbr-lists`. O `rust-toolchain.toml` escolhe o canal estável e traz `clippy` e `rustfmt` | [rustup.rs](https://rustup.rs), ou `winget install Rustlang.Rustup` no Windows |
| Um linker de C | O Rust precisa de um para montar o programa | Windows: aceite o Visual Studio que o `rustup` oferece, ou instale as Build Tools com "Desktop development with C++" ([requisitos](https://rust-lang.github.io/rustup/installation/windows-msvc.html)). Linux: GCC ou Clang, como no pacote `build-essential` do Ubuntu |
| Git 2.36 ou mais novo | O hook de envio lê os merges com o `--remerge-diff`, que surgiu nessa versão | [git-scm.com](https://git-scm.com) |
| `just` | Rodar os mesmos comandos do CI | `winget install Casey.Just`, ou `cargo install just` |
| Python 3.12 ou mais novo | O `just check` (confere o changelog com `scripts/changelog`) e os hooks. O comando tem de responder como `python` | [python.org](https://www.python.org) |
| `pre-commit` | Instalar os hooks de commit | Windows: `python -m pip install --user pre-commit pytest`. Ubuntu: [num ambiente virtual](#o-python-no-ubuntu). O `pytest` é para rodar os testes dos scripts à mão |
| `gh` | Issues, pull requests e o acompanhamento do CI | [cli.github.com](https://cli.github.com) |
| `cargo-deny` e `cargo-audit` | Auditar dependências (opcional; o CI roda os dois) | `cargo install cargo-deny cargo-audit --locked` |

Um terminal aberto antes da instalação não enxerga o `cargo` nem o `just`. No Windows, o `cargo` fica em
`%USERPROFILE%\.cargo\bin`.

### O Python no Ubuntu

O Python do sistema recusa o `pip`, também com `--user`, e não traz o comando `python`, que o `just check` chama. Um
ambiente virtual, fora da pasta do repositório, resolve os dois:

```bash
sudo apt install python3-venv
python3 -m venv ~/.venvs/wordlists-pt-br
source ~/.venvs/wordlists-pt-br/bin/activate
python -m pip install pre-commit pytest
```

Rode a linha do `source` em cada terminal novo, antes do `just check`, do `just hooks` e do `just site`. Num Ubuntu
26.04 foram testados a criação do ambiente, o `pre-commit install`, a conferência do changelog e o
`python -m pytest scripts`. O `just check`, o `just hooks` e o `just site` inteiros, não: num Ubuntu, quem os roda é o
CI.

## Primeira vez

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git
cd wordlists-pt-br
pre-commit install   # instala os hooks de commit, de mensagem e de push
just check           # formatação, clippy, testes, listas e changelog
```

Se o `pre-commit` não estiver no `PATH`, o que é comum no Windows com `--user`, rode `python -m pre_commit install`. O
mesmo vale para `just hooks`: o equivalente é `python -m pre_commit run --all-files`, que na `main` acusa o hook que
recusa commit nela.

`just check` é o que o job `quality` do CI roda, em Linux e Windows. Rode também o `just hooks`: um pull request só de
texto passa no primeiro e pode falhar no segundo. O que passa aqui ainda pode falhar no outro sistema, e o CI tem outros
jobs ([CI](ci.md)).

## A partir de um fork

Quem não tem permissão de escrita neste repositório envia a mudança por um fork. O `gh` cria o fork e o clone, com o
fork em `origin` e este repositório em `upstream`:

```bash
gh repo fork murilobarbosa2002/wordlists-pt-br --clone
cd wordlists-pt-br
pre-commit install
git fetch upstream
git worktree add --no-track -b fix/42-descricao-curta ../wordlists-pt-br-42 upstream/main
```

Faça a mudança nessa pasta e envie:

```bash
git push -u origin fix/42-descricao-curta
gh pr create --repo murilobarbosa2002/wordlists-pt-br
```

- Onde estas páginas dizem `git fetch origin` e `origin/main`, use `git fetch upstream` e `upstream/main`.
- O CI do primeiro pull request de cada pessoa só roda depois que quem mantém o aprova.
- O merge é de quem mantém.
- O nome da branch segue o padrão, com o número da issue: o hook de push recusa outro. No GitHub, num fork, isso é só um
  aviso.
- Um fork deste repositório, que usa hashes SHA-256, ainda não foi testado. Se algo falhar, conte na issue.

## Os comandos do dia a dia

| Comando | O que faz |
| --- | --- |
| `just check` | `lint`, `test`, `lists` e `changelog-check` de uma vez |
| `just fmt` | Formata o código |
| `just lint` | Confere a formatação e roda o `clippy` sem avisos |
| `just test` | `cargo test --workspace` |
| `just lists` | `wlbr-lists verify`, `wlbr-lists generate --check` e `wlbr-lists combine --check` |
| `just changelog-index` | Refaz o `CHANGELOG.md` a partir de `docs/releases` |
| `just changelog-check` | Confere o formato das páginas de `docs/releases`, se o índice está em dia e se o `README.md` e a página de usar as listas citam a última versão |
| `just hooks` | Os hooks da etapa de commit, em todos os arquivos, menos o que recusa commit na `main`. O gitleaks, o bloqueio de nomes de clientes e o limite de 2 MB leem só o que está no stage. Os hooks de mensagem e de envio rodam no commit e no push |
| `just audit` | `cargo deny check` e `cargo audit` |
| `just site` | Monta o [site da documentação](documentation-site.md) em `target/site/html` |
| `just build` | O binário otimizado em `target/release/wlbr` |
| `just release X.Y.Z` | Fecha uma versão. Só quem mantém: leia [`docs/releases/README.md`](../releases/README.md) antes |
| `just release-notes X.Y.Z` | Mostra o texto da GitHub Release de uma versão fechada |
| `just tag X.Y.Z` | Cria e assina a tag de uma versão fechada, sem enviá-la. Só quem mantém, e com uma [chave de assinatura](../releases/README.md#publicar-a-versão) |
| `python -m pytest scripts` | Os testes dos scripts Python (hooks, changelog, empacotamento, refatoração, escrita e site) |

## Uma worktree por issue

Cada issue tem a sua branch numa pasta própria, para não trocar de branch onde outra pessoa ou outro agente trabalha:

```bash
git fetch origin
git worktree add --no-track -b fix/42-descricao-curta ../wordlists-pt-br-42 origin/main
```

O `--no-track` impede que a branch nasça ligada à `main` do GitHub. No primeiro envio, use
`git push -u origin fix/42-descricao-curta`.

Quando o PR for mergeado: `git worktree remove ../wordlists-pt-br-42` e `git branch -d fix/42-descricao-curta`.

Os hooks do `pre-commit` valem em toda worktree, e a lista local de nomes de clientes é lida do `.git` comum a todas
([privacidade](privacy.md#a-lista-local-de-nomes-bloqueados)).

## O que não rodar

- **`git add -f` em algo de `data/`:** essa pasta é só da sua máquina, e o Git a ignora de propósito.
- **`--no-verify`:** os hooks existem para barrar o que o CI barraria depois.
- **`git stash`, `git gc` e `git worktree prune`:** as worktrees dividem o mesmo `.git`, e esses comandos mexem no que é de
  todas. Na própria pasta, um `git stash -u` guarda também a mudança que liga um hook, e
  [ele parou de rodar](../bugs/workflow-and-process.md#guardar-o-trabalho-com-git-stash--u-desligou-o-hook-que-estava-em-teste).
