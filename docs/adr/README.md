# Registros de decisões (ADRs)

Um arquivo por decisão importante: o problema, o que foi decidido, o que isso custa e o que faria rever. Leia o ADR do
assunto antes de propor uma mudança que vá contra ele.

- **Só entra uma decisão confirmada** por quem mantém o repositório. O que está em aberto fica numa issue.
- **O número é sequencial e nunca é reaproveitado.** Um ADR não é apagado nem reescrito para dizer outra coisa: uma
  decisão nova ganha um ADR novo, e o status do antigo passa a ser `Substituído pelo ADR-NNNN`. Um ajuste que mantém a
  decisão muda o status para `Emendado (data)`.
- **O texto é em português, e o nome do arquivo, em inglês**
  ([ADR-0002](0002-documentation-is-in-portuguese-and-file-names-in-english.md)).
- O modelo está na skill `create-adr` (`.claude/skills/create-adr/SKILL.md`). A linha no índice entra no mesmo commit.

| # | Decisão | Status | Data |
| --- | --- | --- | --- |
| [0001](0001-record-architecture-decisions.md) | Registrar as decisões de arquitetura | Aceito | 2026-12-23 |
| [0002](0002-documentation-is-in-portuguese-and-file-names-in-english.md) | A documentação é em português, e os nomes de arquivo, em inglês | Emendado (2026-12-28) | 2026-12-23 |
| [0003](0003-code-is-in-english-and-has-no-comments.md) | O código é em inglês e não tem comentários | Emendado (2026-12-27) | 2026-12-23 |
| [0004](0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md) | Toda mudança começa numa issue e entra na main por um pull request | Emendado (2026-12-26) | 2026-12-23 |
| [0005](0005-commit-messages-are-in-portuguese-detailed-and-checked.md) | Mensagens de commit são em português, detalhadas e verificadas | Emendado (2026-12-27) | 2026-12-23 |
| [0006](0006-every-fixed-bug-is-recorded-with-its-root-cause.md) | Todo bug corrigido é registrado com a causa raiz, em docs/bugs | Emendado (2026-12-31) | 2026-12-23 |
| [0007](0007-there-is-one-technical-changelog-and-its-index-is-generated.md) | Há um só histórico, o técnico, e o índice é gerado | Emendado (2026-12-31) | 2026-12-23 |
| [0008](0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md) | O CLI é em Rust, e as ferramentas do repositório, em Python | Emendado (2026-12-30) | 2026-12-23 |
| [0009](0009-the-repository-uses-sha-256-objects.md) | O repositório usa o formato de objetos SHA-256 | Emendado (2026-12-27) | 2026-12-23 |
| [0010](0010-macos-stays-out-of-ci.md) | O macOS fica fora do CI | Emendado (2026-12-26) | 2026-12-23 |
| [0011](0011-main-is-protected-and-only-accepts-merge-commits.md) | A main é protegida e só aceita merge commit | Emendado (2026-12-27) | 2026-12-23 |
| [0012](0012-client-and-real-test-data-never-enter-the-repository.md) | Dados de clientes e de testes reais nunca entram no repositório | Emendado (2026-12-26) | 2026-12-23 |
| [0013](0013-own-lists-complement-raft-and-seclists-under-separate-licenses.md) | As listas próprias complementam o raft e o SecLists, cada uma com a sua licença | Emendado (2026-12-30) | 2026-12-23 |
| [0014](0014-frameworks-has-one-list-per-technology-and-accepts-seclists-overlap.md) | frameworks/ tem uma lista por tecnologia e aceita caminhos que o SecLists já tem | Emendado (2026-12-30) | 2026-12-24 |
| [0015](0015-gitleaks-stays-out-of-the-hooks-job.md) | O gitleaks fica fora do job hooks do CI | Emendado (2026-12-27) | 2026-12-24 |
| [0016](0016-lists-are-written-from-public-sources-without-collecting-sites.md) | As listas são escritas a partir de fontes públicas, sem coleta de sites | Substituído pelo ADR-0018 | 2026-12-24 |
| [0017](0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) | A lista do alvo sai das URLs de quem testa e fica fora do repositório | Emendado (2027-01-01) | 2026-12-26 |
| [0018](0018-wlbr-does-not-collect-sites.md) | O wlbr não coleta sites, e as listas vêm de fontes públicas | Emendado (2026-12-30) | 2026-12-26 |
| [0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md) | A biblioteca do wlbr só tem regras, e o programa fica em src/bin/wlbr, no mesmo pacote | Emendado (2026-12-30) | 2026-12-26 |
| [0020](0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md) | As listas prontas ficam em lists/, e o vocabulário escrito à mão, em vocabulary/ | Emendado (2026-12-30) | 2026-12-26 |
| [0021](0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md) | Uma tag assinada publica a versão, com hashes e atestado | Emendado (2026-12-29) | 2026-12-27 |
| [0022](0022-the-documentation-site-is-built-from-docs-with-zensical.md) | O site da documentação é montado a partir de docs/, com o Zensical, no GitHub Pages | Aceito | 2026-12-27 |
| [0023](0023-the-first-pass-list-is-a-separate-selection-without-actions.md) | A primeira passada tem uma lista própria, curta e sem os nomes que executam uma ação | Emendado (2026-12-31) | 2026-12-27 |
| [0024](0024-every-change-ships-with-its-documentation-up-to-date.md) | Toda mudança entra com a documentação dela em dia | Emendado (2026-12-30) | 2026-12-27 |
| [0025](0025-the-profile-card-is-in-english-and-changes-with-the-project.md) | O card do perfil é em inglês e muda junto com o projeto | Aceito | 2026-12-28 |
| [0026](0026-the-project-ships-lists-and-a-program-and-both-names-stay.md) | O projeto entrega listas e um programa, e os nomes dos dois ficam | Aceito | 2027-01-01 |
