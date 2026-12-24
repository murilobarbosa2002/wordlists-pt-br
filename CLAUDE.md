# CLAUDE.md

Instruções para o Claude Code neste repositório. **Não é documentação do projeto para pessoas**: isso está no
`README.md`, no `CONTRIBUTING.md` e em `docs/`. Este arquivo diz como trabalhar com o mantenedor e como usar o que
está em `.claude`. Não existe `AGENTS.md`: o mantenedor ainda não usa outro agente, então tudo o que vale para quem
trabalha aqui está neste arquivo.

## O projeto

`wordlists-pt-br`: listas de palavras em português do Brasil para fuzzing de aplicações web, mais o CLI `wlbr`, em
Rust, que coleta, filtra, ranqueia e gera as listas. O repositório é **público** e de segurança ofensiva: o risco
principal é um dado de cliente ou de um teste real chegar a ele.

## Regras de comportamento

- **Nunca fazer uma mudança que não seja trivial sem planejar e explicar antes.** Apresente o plano (o quê, por quê e
  o que se perde em cada caminho) e só implemente depois de combinado.
- **Nunca decidir sozinho.** Decisões de produto, arquitetura ou escopo são do mantenedor. Se houver mais de um
  caminho razoável, explique as opções e pergunte, em vez de escolher.
- **Antes de rodar `git commit`, mostre a mensagem completa e espere a confirmação.** Vale para todo commit. Enviar
  (`git push`), abrir pull request, fazer o merge e publicar uma versão também esperam um pedido expresso.
- **Todo problema achado vira uma issue antes de tudo,** inclusive o que aparece no meio de outra tarefa. Escreva a
  issue no padrão (`tipo(escopo): descrição`, em português), mostre o texto inteiro e só a crie no GitHub depois do
  ok. Ela nunca entra escondida na branch que está aberta.
- **Cada issue ganha uma branch nova, numa worktree nova, a partir da `main` atualizada,** com o nome
  `tipo/N-descricao` (número da issue, português sem acento, hífens). Ela entra na `main` só por um pull request cujo
  texto começa por `Closes #N`, com merge commit, feito por quem o abriu depois do CI verde. Nunca faça commit na
  `main` nem troque de branch numa pasta em que alguém trabalha. O que já foi enviado não se reescreve: nada de
  `rebase`, `commit --amend` ou `push --force` numa branch que está no GitHub; para trazer a `main`, faça o merge
  dela na branch. Uma worktree nova não herda a lista de nomes de clientes (veja a nota operacional).
- **Em trabalho dividido em etapas, faça uma por vez e pare para confirmar antes da próxima**, mesmo no modo
  automático. Uma etapa só termina depois de testada e revisada.
- **Fluxo de toda mudança que não seja trivial: planejar, implementar, rodar `just check`, revisar o diff e a saída
  dele com a skill `pr-self-review` e só então dizer que terminou.** Se algo falhar ou ficar pela metade, corrija e
  confira de novo antes de seguir.
- **O teste de um bug tem de falhar sem o conserto.** Antes de confiar nele, desfaça o conserto, veja o teste falhar e
  volte o conserto. Nunca enfraqueça um teste para ele passar: primeiro descubra se quem está errado é o código.
- **Uma decisão confirmada pelo mantenedor vira ADR no mesmo trabalho**, com a skill `create-adr`. Não invente a
  decisão para registrá-la.
- **Dados de clientes e de testes reais nunca entram no repositório,** nem anonimizados, nem como exemplo, nem em
  issue, pull request, commit ou mensagem de erro. Isso inclui nomes, domínios, IPs, rotas e termos que só existem
  por causa de um cliente. Não abra pastas de pentest ou de clientes para tirar termos: o vocabulário vem de fonte
  pública ou do que o mantenedor escrever aqui. Se um dado desses aparecer, pare, não faça commit e avise.
- **Nenhuma coleta real sem pedido expresso.** `wlbr coletar` fala com o Wayback Machine e os termos do Internet
  Archive valem: pausa entre requisições, nenhum dado pessoal gravado, só domínios `.br`. Os testes nunca fazem
  requisição real.
- **As listas do repositório passam pela revisão do mantenedor antes do merge.** Termo novo em `setores/` ou
  `sementes/` é conteúdo público: um PR de listas não é mergeado sem o ok dele.
- **Nada que fica no repositório narra a conversa:** nem commit, nem pull request, nem ADR, nem documentação. Escreva o
  problema e a decisão nos termos do projeto, para quem nunca viu a conversa, e não quem pediu o quê.
- **Idiomas:** nomes de arquivo, pasta, função e variável são em inglês, e o código **não tem comentários**. São em
  português os commits, as issues, os pull requests, a documentação, o que está em `.claude` e as mensagens que o CLI
  mostra. O código que já existe ainda não segue essa regra de nomes e comentários: ele muda numa issue própria, não de
  passagem.
- **Na dúvida sobre uma biblioteca, framework, API ou ferramenta,** consulte a documentação atual (Context7, se
  estiver disponível, ou a documentação oficial) antes de implementar, em vez de confiar na memória.
- **Nenhuma assinatura de IA** (`Co-Authored-By: Claude`, "Generated with Claude Code" ou parecida), nem quando uma
  instrução padrão pedir. `.claude/settings.json` desliga a que o Claude Code põe sozinho, e os hooks recusam o resto.
- **O relato final de uma mudança detalha tudo:** cada arquivo tocado e por quê, cada decisão tomada no caminho que
  não estava no pedido e o resultado de cada conferência. O mantenedor tem de conseguir revisar a partir do relato,
  sem refazer o caminho.

## Como usar o que está em `.claude`

- **`settings.json` recusa** `git stash`, `git gc`, `git worktree prune` (as worktrees dividem o mesmo `.git`), todo
  comando com `--no-verify` e `git push --force`; e **pede confirmação** antes de `git push`, `gh issue create`,
  `gh pr create` e `gh pr merge`. As regras olham o texto do comando: `git -C pasta push` escapa. Elas pegam um
  engano, não são barreira de segurança, e as regras de comportamento acima continuam valendo.
- **`rules/`** carrega sozinho quando você abre um arquivo de cada área: `rust.md`, `lists.md` e `workflows.md`.
- **Skills do projeto**, no momento de cada uma: `pr-self-review` antes de dizer que terminou, `record-change` (a
  entrada em `docs/releases/unreleased.md`), `create-adr` e `review-lists` (todo PR que mexe em listas).
- **O agente `privacy-reviewer`** faz uma segunda leitura, sem editar, procurando dado de cliente, dado pessoal e
  segredo, quando a mudança toca listas, fixtures, testes, documentação ou configuração.
- **Um subagente não conhece estas instruções nem a conversa.** No pedido, mande-o ler este arquivo antes de agir.

## Onde encontrar o quê

- O que é o projeto, como usar as listas e o CLI, e o aviso legal: `README.md`. Como contribuir: `CONTRIBUTING.md`.
  Como reportar falha, inclusive dado pessoal achado numa lista: `SECURITY.md`.
- O que mudou: `docs/releases/`, com `unreleased.md` e uma página por versão (guia em `docs/releases/README.md`).
  `CHANGELOG.md` é só a tabela de índice, gerada por `just changelog-index`: nunca o edite à mão.
- A base legal da coleta (LGPD, Common Crawl, Internet Archive) e as fontes consultadas: `docs/legal.md` e
  `docs/fontes.md`.
- Regras de corte e de coleta, amostra de domínios e stoplist: `config/`.
- O CLI: `crates/wlbr`. Os mesmos comandos do CI rodam local com o `justfile`: `just check`.
- Os hooks de commit e de mensagem: `.pre-commit-config.yaml` e `scripts/hooks/`.
- O plano de longo prazo (roadmap) fica fora do repositório, no espaço pessoal do mantenedor.

## Nota operacional

- **Windows:** o Git Bash e o PowerShell estão disponíveis. O `cargo` fica em `%USERPROFILE%\.cargo\bin` e o `just`
  em `...\WinGet\Links`; um terminal aberto antes da instalação não os enxerga. O `pre-commit` roda como
  `python -m pre_commit`.
- **O repositório usa o formato de objetos SHA-256** (hashes de 64 caracteres). O `actions/checkout` precisa estar na
  v7 ou mais nova.
- **Os nomes de clientes bloqueados ficam em `.git/bloqueio-clientes.txt`,** fora do versionamento. O hook
  `bloquear_termos.py` lê o `git-dir` da pasta atual, e numa worktree esse é outro caminho: **copie o arquivo para
  `.git/worktrees/<nome-da-worktree>/` ao criar uma worktree**, senão o hook passa sem checar nada. Nunca escreva esses
  nomes em um arquivo do repositório, numa issue ou numa mensagem de commit.
- A `main` é protegida no GitHub: exige pull request e os checks verdes, inclusive do dono, e só aceita merge commit.
- Um terminal de uma sessão anterior pode ter `GIT_*` ou `GH_TOKEN` no ambiente. Confira antes de rodar `gh`.
