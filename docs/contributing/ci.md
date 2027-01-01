# CI

O CI roda os mesmos comandos do desenvolvimento local, para um resultado não depender de onde foi gerado. Se
`just check` passa na sua máquina, o job `quality` ainda pode falhar, por exemplo num teste que só vale no outro sistema
ou com um `clippy` mais novo: o CI instala o último Rust estável, e o da sua máquina só muda com `rustup update`.

## O que cada job roda

| Job | O que roda | Equivalente local |
| --- | --- | --- |
| `quality` (Linux e Windows) | `just check`: formatação, `clippy` sem avisos, testes, listas em sincronia e changelog. Instala o Python 3.12 por causa do changelog | `just check` |
| `coverage` | `cargo llvm-cov`. Não bloqueia | `cargo llvm-cov --workspace --summary-only` |
| `dependencies` | `cargo deny` e `cargo audit`. O `cargo-audit` vem pronto da release dele, pela `install-action`, que confere o hash | `just audit` |
| `hooks` | O `pre-commit` em todos os arquivos: a escrita dos textos, os testes dos scripts Python, YAML e TOML, espaço e quebra de linha e a pasta `data/`. O limite de 2 MB por arquivo só vale no commit local, porque o hook olha o stage, que no CI está vazio. **Sem** `cargo-fmt`, `cargo-clippy`, `cargo-test` e `gitleaks` (já cobertos por outros jobs) nem `no-commit-to-branch` (falharia no push do merge) | `just hooks` |
| `commits` | Só em PR: `cz check` e `check_commit.py` em cada commit | O hook de mensagem confere cada commit, com o commitizen 4.1.0. O CI instala o mais novo, e os dois podem divergir. O `cz check --rev-range origin/main..HEAD` pede `pip install commitizen` e só faz a primeira metade |
| `flow` | Só em PR, também quando o título ou o texto muda: `check_flow.py` confere o título, o `Closes #N`, a branch e a issue ([fluxo](issues-branches-and-pull-requests.md#o-que-confere-cada-regra)) | O hook de push confere o nome da branch |
| `secrets` | `gitleaks-action` nos commits do PR. **Não varre o histórico inteiro** | O hook do gitleaks, em todo commit |
| `site` | Monta o [site da documentação](documentation-site.md). Falha com um link quebrado em qualquer página que entra nele | `just site` |
| `analyze` (CodeQL) | Análise de Rust, em push, PR e uma vez por semana | Sem equivalente local |

Outro workflow, o `release.yml`, roda quando uma tag que começa por `v` é enviada, e publica a versão. O `check` recusa
um nome fora de `vX.Y.Z` ou `vX.Y.Z-sufixo`, como `v0.1.0-rc.0`:

| Job | O que roda | Permissão |
| --- | --- | --- |
| `check` | `release_tag.py check` e `release_notes.py`: a tag bate com a versão, e o texto dela sai da página. Pergunta ao GitHub se a assinatura da tag vale | Leitura |
| `build` (Windows e Linux) | Os testes, a compilação limpa e o `scripts/release/package.py`. O programa de Windows é montado com o MinGW-w64, e o de Linux, com a musl ([ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). Abre o pacote, roda o programa e confere que ele não pede a glibc nem as DLLs do Visual C++, do GCC ou do MinGW-w64 | Leitura |
| `publish` | Os hashes, o atestado e a release. Não baixa o código do repositório | Escrita |

Num pull request que muda o workflow, o `scripts/release/` ou o `Cargo.lock`, só o `build` roda, e nada é publicado. Ele
não é obrigatório: olhe o resultado antes do merge. Um sistema novo muda cinco lugares no código: a matriz, a
conferência das licenças e o `sed` do `build`, o número de pacotes que o `publish` espera e `PLATFORMS`, em
`package.py`. A pasta `C:\mingw64` está no workflow e no `package.py`: mude nos dois, porque é dela que saem os avisos
de licença. O `publish` não roda em pull request, então um número errado ali só aparece com a tag já pública. O porquê
está no [ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

A biblioteca padrão do Rust traz código de outros projetos, e o aviso geral dela, o `COPYRIGHT-library.html`, não cita a
`libunwind` nem o `compiler-builtins`, e só cita a `libm` em algumas versões do Rust. Os textos das três saem do
componente `rust-src`. O workflow só o instala depois de compilar: com ele, o `rustc` pode gravar no binário também os
caminhos da biblioteca padrão na máquina que compila, além dos das dependências, que já vão. Se um Rust novo trouxer mais
uma parte, nada avisa.

O `site.yml` monta o site em todo pull request. Num push para a `main`, um segundo job, o `publish`, põe no GitHub Pages o
que o primeiro montou. Ele é o único que escreve, e não baixa o código do repositório.

A release imutável está ligada: depois de publicados, os arquivos e a tag não mudam. Se um job falha depois de a tag ser
enviada, corrigir na branch não basta, porque a tag já é pública: veja [o que
fazer](../releases/README.md#o-que-o-workflow-publica).

## O que bloqueia o merge

A `main` é protegida: exige pull request, toda conversa da revisão resolvida e **nove checks verdes** (`analyze`,
`commits`, `dependencies`, `flow`, `hooks`, `quality (ubuntu-latest)`, `quality (windows-latest)`, `secrets` e `site`),
vale também para o dono, só aceita merge commit e proíbe force push e exclusão. O `coverage` não é obrigatório.

Um check obrigatório novo exige atualizar a proteção da `main` no GitHub, e um check **renomeado** deixa a `main`
esperando um que nunca roda. Diga isso no PR.

## Armadilhas conhecidas

- **O repositório usa o formato de objetos SHA-256** (hashes de 64 caracteres). O `actions/checkout` precisa estar na
  v7 ou mais nova; a v4 não encontra o commit e todos os jobs falham no checkout
  ([ADR-0009](../adr/0009-the-repository-uses-sha-256-objects.md)).
- **Não há macOS na matriz.** Os runners Apple Silicon ficaram até 20 minutos na fila sem receber runner neste
  repositório, e o macOS Intel será aposentado pelo GitHub. O código é Rust puro e deve compilar lá, mas isso não é
  verificado ([ADR-0010](../adr/0010-macos-stays-out-of-ci.md)).
- **O gitleaks não roda no job `hooks`:** o hook dele terminou com `panic` do runtime WASM antes de ler qualquer
  arquivo. O job `secrets` e o hook local cobrem ([ADR-0015](../adr/0015-gitleaks-stays-out-of-the-hooks-job.md)).
- **O job `secrets` só protege no PR.** No push do merge para a `main` ele roda, mas não lê commit algum, porque pula
  merges. Nenhuma checagem automática varre o histórico inteiro.
- **O job `commits` só roda em PR,** então uma mensagem fora do padrão só é pega lá se o hook local foi contornado.
- **Título, corpo e nome de branch de um PR são entrada não confiável:** nunca são interpolados no script nem postos em
  `env`, porque o GitHub imprime essas variáveis no log, que é público. O `check_flow.py` lê o título, o texto e a
  branch do arquivo do evento (`GITHUB_EVENT_PATH`) e não repete o título nem o texto na saída.
- **Um PR roda a versão dele dos workflows e dos scripts,** então pode mudar o próprio check. Um PR que mexe em `.github/`
  ou em `scripts/` depende de quem revisa.
- **No `release.yml` e no `site.yml`, uma action é presa pelo hash do commit,** com a versão num comentário, e só entram
  as do GitHub: eles publicam, e a tag de uma action pode ser movida. O Dependabot atualiza o hash e o comentário. Os
  outros workflows, que não publicam nada, usam a versão.
- **O que não foi testado num push real não está confirmado.** Diga "não testei" em vez de "deve funcionar".

## Quando o CI falha

1. `gh run list --branch <sua-branch>` e `gh run view <id> --log-failed` mostram o erro.
2. Reproduza localmente com o equivalente da tabela acima.
3. Corrija na branch. Rodar de novo sem entender a causa só esconde um problema: se o mesmo job cair duas vezes, trate
   como defeito real, e não como instabilidade.
4. Não use `--no-verify` nem desligue um check para o PR passar.

O Dependabot abre PRs semanais para as dependências do Cargo, as do site e as actions. Eles não têm issue: são a exceção
ao fluxo, e o `flow` os deixa passar.
