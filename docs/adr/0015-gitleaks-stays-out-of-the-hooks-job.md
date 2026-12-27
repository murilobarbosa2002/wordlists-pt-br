# ADR-0015: O gitleaks fica fora do job hooks do CI

## Status

Aceito (2026-12-24). Emendado (2026-12-25): o contexto dizia que a falha bloqueava qualquer merge, e ela só atingiu dois
pull requests. Emendado (2026-12-27): o texto diz que a varredura completa ainda não existe e quem testa a versão nova
do hook. A decisão é a mesma.

## Contexto

O job `hooks` roda o `pre-commit` em todos os arquivos. Nele, o hook do gitleaks terminou com `panic` do runtime WASM ao
carregar a configuração, antes de ler qualquer arquivo. Não era um segredo encontrado, e a causa raiz não foi
determinada. A falha não era constante: os pull requests #6 e #19 falharam nas duas tentativas de cada um, e o #15 e o
#16 passaram no mesmo dia. Como o `hooks` é obrigatório, os afetados não podiam ser mergeados
([registro](../bugs/ci-and-github.md#o-gitleaks-travava-o-job-hooks-em-alguns-pull-requests)).

O gitleaks também roda em outros dois lugares: no commit local e no job `secrets`, pela action própria dele.

## Decisão

- O job `hooks` pula o gitleaks, pela variável `SKIP` em `.github/workflows/ci.yml`.
- O job `secrets` é quem procura segredos no CI, e é obrigatório para o merge.
- O hook do gitleaks continua em todo commit local.

## Consequências

- O job `secrets` lê só os commits de cada pull request. No push do merge para a `main`, ele não lê nenhum, porque pula
  merges.
- **Nada varre o histórico inteiro nem todos os arquivos.** Um segredo que uma regra nova do gitleaks passaria a
  reconhecer não é procurado no que já entrou. Isso pede uma varredura completa e periódica, que ainda não existe.
- Um segredo encontrado é tratado como exposto e trocado, mesmo que o merge tenha sido barrado.

## Rever quando

Uma versão nova do hook rodar no CI sem travar, ou a varredura completa passar a existir. O Dependabot não atualiza os
hooks: quem mantém testa a versão nova.
