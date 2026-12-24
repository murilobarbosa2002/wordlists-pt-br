# CI

O CI roda os mesmos comandos do desenvolvimento local, para um resultado não depender de onde foi gerado. Se
`just check` passa na sua máquina, o job de qualidade passa no CI.

## O que cada job roda

| Job | O que roda | Equivalente local |
| --- | --- | --- |
| `qualidade` (Linux e Windows) | `just check`: formatação, `clippy` sem avisos, testes, listas em sincronia e changelog. Instala o Python 3.12 por causa do changelog | `just check` |
| `cobertura` | `cargo llvm-cov`. Não bloqueia | `cargo llvm-cov --workspace --summary-only` |
| `dependencias` | `cargo deny` e `cargo audit` | `just auditar` |
| `hooks` | O `pre-commit` em todos os arquivos, **sem** `cargo-fmt`, `cargo-clippy`, `cargo-test` e `gitleaks` (já cobertos por outros jobs) | `just hooks` |
| `commits` | Só em PR: `cz check` e `verificar_commit.py` em cada commit | `cz check --rev-range origin/main..HEAD` |
| `segredos` | `gitleaks-action` nos commits do PR. **Não varre o histórico inteiro** | O hook do gitleaks, em todo commit |
| `analisar` (CodeQL) | Análise de Rust, em push, PR e uma vez por semana | Sem equivalente local |

## O que bloqueia o merge

A `main` é protegida: exige pull request e **sete checks verdes** (`analisar`, `commits`, `dependencias`, `hooks`,
`qualidade (ubuntu-latest)`, `qualidade (windows-latest)` e `segredos`), vale também para o dono, só aceita merge commit
e proíbe force push e exclusão. O `cobertura` não é obrigatório.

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
  arquivo. O job `segredos` e o hook local cobrem
  ([ADR-0015](../adr/0015-gitleaks-stays-out-of-the-hooks-job.md)).
- **O job `segredos` só protege no PR.** No push do merge para a `main` ele roda, mas não lê commit algum, porque pula
  merges. Nenhuma checagem automática varre o histórico inteiro.
- **O job `commits` só roda em PR,** então uma mensagem fora do padrão só é pega lá se o hook local foi contornado.
- **Título, corpo e nome de branch de um PR são entrada não confiável:** passam por variável de ambiente, nunca
  interpolados no script.
- **O que não foi testado num push real não está confirmado.** Diga "não testei" em vez de "deve funcionar".

## Quando o CI falha

1. `gh run list --branch <sua-branch>` e `gh run view <id> --log-failed` mostram o erro.
2. Reproduza localmente com o equivalente da tabela acima.
3. Corrija na branch. Rodar de novo sem entender a causa só esconde um problema: se o mesmo job cair duas vezes, trate
   como defeito real, e não como instabilidade.
4. Não use `--no-verify` nem desligue um check para o PR passar.

O Dependabot abre PRs semanais para as dependências do Cargo e para as actions. Eles não têm issue: são a exceção ao
fluxo.
