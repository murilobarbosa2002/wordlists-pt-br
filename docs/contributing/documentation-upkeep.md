# Documentação em dia

Toda mudança entra na `main` com a documentação dela em dia, no mesmo pull request. A página que a mudança deixou errada
é parte da mudança: sem o conserto dela, o trabalho não terminou. O porquê está no
[ADR-0024](../adr/0024-every-change-ships-with-its-documentation-up-to-date.md).

- **Vale para toda mudança:** código, lista, script, hook, CI, dependência, configuração do GitHub, decisão e versão.
- **Vale para todo texto do projeto:** o `README.md` da raiz e os das pastas, os outros arquivos da raiz, `docs/`,
  `.claude`, os modelos de `.github`, o [card do perfil](#o-card-do-perfil) e a ajuda do programa.

## Antes de dizer que terminou

1. **Procure quem cita o que mudou,** pelo nome antigo e por um trecho do texto antigo: a função, o arquivo, o comando,
   a opção, o job, o número, a mensagem.

    ```bash
    git grep -n -e nome_antigo -e "trecho da mensagem antiga" -- "*.md" "*.yml" "*/cli.rs" justfile
    ```

2. **Abra as páginas da tabela abaixo** que valem para a sua mudança. Uma página pode ficar errada sem citar nenhum
   nome.
3. **Corrija tudo o que a mudança deixou errado na página,** e não só a linha que o `git grep` achou: a tabela, o
   exemplo e o limite que dependem dela.
4. **Diga no pull request,** na seção "Documentação", que páginas mudaram ou por que nenhuma precisou mudar. Num pull
   request só de texto, diga quem repetia o fato ou a regra e foi acertado junto. Se a mudança tira um dado de uma
   pessoa, de um cliente ou uma credencial, cite só as páginas, sem o motivo
   ([privacidade](privacy.md#numa-versão-publicada)).

## O que abrir para cada mudança

| Mudou | Abra |
| --- | --- |
| Um comando, uma opção ou uma mensagem do `wlbr` ou do `wlbr-lists` | Para o `target`, [o que o `wlbr` lê e aponta](../guide/target-list-reference.md), [o que foi medido](../guide/target-list-measurements.md), [a lista do alvo](../guide/target-list.md), que só traz os passos e o resumo das outras duas, e [usar as listas num teste](../guide/using-the-lists.md). O `README.md`, se muda o que o `wlbr` faz ou o exemplo e os cuidados de lá, a ajuda em `cli.rs`, [arquitetura](architecture.md), com a tabela e o fluxo, os códigos de saída em [estilo](code-style.md#erros) e o número de casos em [testes](testing.md). [Segurança](security.md), se ele lê ou grava fora da raiz, e [listas](lists.md), se mexe em listas. Para o `target`, também [privacidade](privacy.md) e [aspectos legais](../legal.md). Se ele aparece no card, o [card do perfil](#o-card-do-perfil) |
| Uma função, um tipo, um teste ou um arquivo que mudou de nome ou de lugar | [Arquitetura](architecture.md), [princípios](design-principles.md), [design patterns](design-patterns.md), [estilo](code-style.md), [testes](testing.md) e `.claude` |
| O que um script de `scripts/` faz | A página do assunto: [escrita](writing.md), [o fluxo](issues-branches-and-pull-requests.md), [commits](commits.md), [privacidade](privacy.md), [versões](../releases/README.md), [CI](ci.md), [o site](documentation-site.md) ou [testes](testing.md) |
| Uma lista, um termo ou uma diretiva | O `README.md`, com a tabela das pastas e os tamanhos, [usar as listas num teste](../guide/using-the-lists.md#escolher-a-lista), com os pedidos e o tempo de cada uma, [listas](lists.md), o `README.md` da pasta da lista e as fontes: [`docs/sources.md`](../sources.md) ou [`docs/framework-sources.md`](../framework-sources.md). O [card do perfil](#o-card-do-perfil), se muda a medição ou um exemplo que ele cita |
| O que conta como dado pessoal ou de cliente | [Privacidade](privacy.md), os pontos fracos em [segurança](security.md#pontos-fracos-conhecidos), [aspectos legais](../legal.md#dados-pessoais) e os limites: o que o `wlbr` [não aponta](../guide/target-list-reference.md#o-que-ele-não-aponta), [as senhas que ainda podem ir para a lista](../guide/target-list-measurements.md#as-senhas-que-ainda-podem-ir-para-a-lista) e o [resumo](../guide/target-list.md#o-que-pode-passar) |
| Um job, um hook, um comando do `justfile` ou uma configuração do GitHub | [CI](ci.md), [montar a máquina](setup.md), [o fluxo](issues-branches-and-pull-requests.md), a página do assunto, `CONTRIBUTING.md`, `CLAUDE.md`, `.claude/rules/workflows.md` e o [card do perfil](#o-card-do-perfil), que cita o CI |
| Uma dependência ou a versão de uma ferramenta | [Montar a máquina](setup.md), [segurança](security.md), [CI](ci.md), [o site](documentation-site.md), as [licenças do programa](../legal.md#código-de-terceiros-no-programa) e os requisitos em [instalar o `wlbr`](../guide/install.md) e no `CONTRIBUTING.md` |
| Uma licença, uma fonte ou o uso de um dado | [Aspectos legais](../legal.md), as páginas de fontes, [listas](lists.md#licenças), o `README.md` da raiz, o de `third-party/` e o de `lists/combined/`, o `REUSE.toml` e o [card do perfil](#o-card-do-perfil), que cita as fontes |
| O que o projeto faz ou a situação dele | O começo do `README.md`, a descrição do site no `mkdocs.yml`, a do pacote em `crates/wlbr/Cargo.toml`, a ajuda do `wlbr` e o [card do perfil](#o-card-do-perfil). A descrição do repositório no GitHub não é um arquivo: quem mantém a troca depois do merge |
| Uma issue que promete algo a quem usa: aberta, fechada ou recusada | "O que vem", no `README.md`, e quem aponta para ela: `git grep issues/N`. Se um pull request a fecha, o acerto vai nele. Se ela foi aberta ou recusada sem um, vai antes de [fechar a versão](../releases/README.md#fechar-uma-versão) |
| Uma regra ou uma decisão | O [ADR](../adr/README.md), a página da área e quem repete a regra: `CONTRIBUTING.md`, `CLAUDE.md`, `.claude` e `.github` |
| Um bug corrigido | O [registro de bugs](../bugs/README.md) e a página da área, se a lição vale para outros lugares |
| Um arquivo de `docs` criado, movido ou apagado | O mapa em [`docs/README.md`](../README.md), o índice da pasta e, fora das pastas do menu, o [`mkdocs.yml`](documentation-site.md#o-menu) |
| `.claude/settings.json`, uma skill ou um agente | O `CLAUDE.md` |
| A versão fechada ou publicada | Os passos em [fechar uma versão](../releases/README.md#fechar-uma-versão) |

Toda mudança entra também em [`unreleased.md`](../releases/README.md#registrar-uma-mudança).

## O card do perfil

O card do perfil, `.github/profile-card.md`, é o texto do projeto no README do perfil do mantenedor no GitHub, em inglês
([ADR-0025](../adr/0025-the-profile-card-is-in-english-and-changes-with-the-project.md)). Um workflow do perfil o lê na
`main` todo dia. O card conta o que o projeto faz hoje, com as medições e a versão publicada, e diz o mesmo que o
`README.md`: nada planejado aparece como pronto. As tags da última linha citam só o que já existe: um framework, uma
ferramenta ou uma técnica ganha a sua quando o projeto passa a fazer o que ela diz.

Confira o card quando muda um comando que ele cita, como o `wlbr target`, a medição das listas, um termo ou uma lista
que ele dá de exemplo, o CI, as fontes ou o que o projeto faz: são as linhas da tabela acima que o citam. Ele também
entra na leitura de [antes de fechar uma versão](#antes-de-fechar-uma-versão).

Os marcadores aceitos:

- `{{release}}` vira o nome da tag da última versão publicada, inclusive de um pré-lançamento, como `v0.1.0-rc.2`.
- `{{#release}}...{{/release}}` mostra o trecho só quando há uma versão publicada, e `{{^release}}...{{/release}}`, só
  quando não há.
- `{{count:padrão}}` vira o número de arquivos da `main` que batem com o padrão, um glob com `*` e `**` a partir da
  raiz, como `docs/adr/0*.md`.

Qualquer outro marcador, ou um padrão que não acha nenhum arquivo, faz o workflow do perfil falhar, e o perfil inteiro
fica como estava, com o card dos outros projetos. Se o arquivo some ou muda de nome, o workflow não falha, e nada avisa.

Mover uma pasta que o card conta, como a das listas por tecnologia, pede o card novo no mesmo pull request.

O perfil só muda depois que o workflow de lá roda e o pull request que ele abre no perfil é aceito.

## Quem conserta num pull request de fora

- **Num fork,** quem revisa aponta a página que faltou, e quem abriu o pull request a conserta.
- **No do Dependabot,** que não tem a seção "Documentação", quem mantém abre as páginas da linha das dependências antes
  do merge. Se uma ficou errada, envia o conserto para a branch dele.

## O que não se corrige

- **A página de uma versão fechada** conta o que ela trouxe, e só muda para tirar um dado que
  [não podia estar ali](privacy.md#numa-versão-publicada).
- **Uma entrada antiga do registro de bugs e o texto de um ADR** contam o que valia na data. Um nome ou um caminho que
  mudou é dito no status do ADR, com `Emendado`. O destino de um link que quebrou se acerta também neles, porque o check
  `site` reprova.
- **Uma página que já estava errada antes da sua mudança** vira outra issue. Se ela mostra uma falha de segurança ou um
  dado de alguém, o caminho é o [relatório privado](../../SECURITY.md).

## Antes de fechar uma versão

Leia o `README.md`, o `CONTRIBUTING.md`, o [card do perfil](#o-card-do-perfil) e as páginas de `docs/guide` e de
`docs/contributing` contra o código, inclusive as que nenhuma mudança tocou. Leia também a página de [aspectos
legais](../legal.md): um termo de licença que falta conferir no que o programa leva trava a versão, também um
pré-lançamento ([já
aconteceu](../bugs/workflow-and-process.md#o-programa-de-windows-da-010-rc0-levava-uma-biblioteca-de-licença-não-conferida)).
Um texto errado achado aí vira uma issue, e o conserto entra na `main` antes do `just release`.

## O que confere cada parte

| O que | Quem confere |
| --- | --- |
| Link quebrado numa página que entra no site | O check `site`, com `just site`. Os links de `CLAUDE.md`, `.claude` e `.github`, nada confere |
| Formato do changelog e índice em dia | `just changelog-check` |
| O exemplo do `wlbr` no `README.md` | `the_example_of_the_readme_is_what_the_program_does`, em `crates/wlbr/tests/readme.rs`, roda o comando com as URLs da página e compara a saída |
| A ajuda dos comandos e das opções | `help_describes_the_command` e `help_says_that_the_program_makes_a_list_and_points_at_sensitive_data`, no `wlbr`, `help_describes_every_command`, no `wlbr-lists`, e `help_describes_every_option`, nos dois, em `tests/cli.rs`. Uma opção nova só é conferida depois de entrar na lista do teste |
| Frase de estoque e símbolo recusado | O hook `check-writing` |
| Se o texto ainda é verdade, inclusive o do card do perfil, e se faltou uma página | Nada. É a revisão, com a seção "Documentação" do pull request |

No Claude Code, a skill `pr-self-review` pede estes passos e diz quando chamar o agente `writing-reviewer`.
