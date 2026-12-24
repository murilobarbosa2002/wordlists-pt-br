# ADR-0015: O gitleaks fica fora do job hooks do CI

## Status

Aceito (2026-12-24)

## Contexto

O job `hooks` roda o `pre-commit` em todos os arquivos. Nele, o hook do gitleaks terminou com `panic` do runtime WASM ao
carregar a configuração, em duas execuções seguidas, antes de ler qualquer arquivo. Não era um segredo encontrado, e a
causa raiz não foi determinada. Como o `hooks` é obrigatório, a falha bloqueava qualquer merge.

O gitleaks também roda em outros dois lugares: no commit local e no job `segredos`, pela action própria dele.

## Decisão

- O job `hooks` pula o gitleaks, pela variável `SKIP` em `.github/workflows/ci.yml`.
- O job `segredos` é quem procura segredos no CI, e é obrigatório para o merge.
- O hook do gitleaks continua em todo commit local.

## Consequências

- O job `segredos` lê só os commits de cada pull request. No push do merge para a `main`, ele não lê nenhum, porque pula
  merges.
- **Nada varre o histórico inteiro nem todos os arquivos.** Um segredo que uma regra nova do gitleaks passaria a
  reconhecer não é procurado no que já entrou. Isso pede uma varredura completa e periódica, em outra issue.
- Um segredo encontrado é tratado como exposto e trocado, mesmo que o merge tenha sido barrado.

## Rever quando

Uma versão nova do hook rodar no CI sem travar, ou a varredura completa passar a existir.
