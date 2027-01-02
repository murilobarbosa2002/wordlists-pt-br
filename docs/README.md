# Documentação do wordlists-pt-br

O mapa de tudo o que está em `docs`: o que cada pasta guarda, em que idioma e quando ler. **Os nomes de arquivo e de
pasta são em inglês; o texto da documentação é em português.**

<!-- só no GitHub -->
Tudo aqui aparece também no [site da documentação](https://murilobarbosa2002.github.io/wordlists-pt-br/), com menu e busca.
<!-- fim -->

**Mantenha este arquivo em dia.** Um arquivo novo, movido ou apagado em `docs` muda este mapa no mesmo commit.

## Por onde começar

- Para usar as listas num teste: [o passo a passo](guide/using-the-lists.md) e as [listas por tecnologia](../lists/frameworks/README.md).
- Para montar uma lista com as URLs do seu teste: [a lista do alvo](guide/target-list.md) e [como instalar o
  `wlbr`](guide/install.md).
- Para montar a máquina e rodar o projeto: [setup](contributing/setup.md).
- Antes de abrir uma issue ou um pull request: [o fluxo](contributing/issues-branches-and-pull-requests.md).
- Antes de mudar código: a página da área em [convenções](contributing/README.md).
- Antes de mexer em listas: [listas](contributing/lists.md) e [privacidade](contributing/privacy.md).
- Para entender o CI e o que bloqueia um PR: [CI](contributing/ci.md).
- Para saber por que algo é como é, antes de mudá-lo: [decisões](adr/README.md).
- Para não repetir um erro que já aconteceu: [registro de bugs](bugs/README.md).
- Para registrar uma mudança ou saber o que mudou: [versões](releases/README.md).
- Para saber em que base legal o projeto se apoia: [aspectos legais](legal.md) e [fontes](sources.md).

## Guia: `guide/`

Para quem está num teste.

| Arquivo | O que é |
| --- | --- |
| [`guide/using-the-lists.md`](guide/using-the-lists.md) | **Usar as listas num teste.** Que lista rodar, em que ordem e quanto tempo leva, o que tirar antes, o teste com login, o site que responde igual a tudo, uma API e quanto as listas acharam |
| [`guide/install.md`](guide/install.md) | **Instalar o `wlbr`.** Baixar, conferir, pôr no `PATH` e compilar |
| [`guide/target-list.md`](guide/target-list.md) | **A lista do alvo.** O passo a passo do `wlbr target`: montar a lista, conferir, tirar as ações e rodar, com um resumo do que pode passar |
| [`guide/target-list-reference.md`](guide/target-list-reference.md) | **O que o `wlbr` lê e aponta.** Os arquivos e os formatos que o `target` lê e os que não lê, o que vai para a lista e o que cada aviso quer dizer |
| [`guide/target-list-measurements.md`](guide/target-list-measurements.md) | **O que foi medido na lista do alvo.** Quantas rotas ela achou, quantas senhas, de cada 100, ainda passam e cada forma conhecida em que isso acontece |

## Convenções de código: `contributing/`

Como o código e as listas são escritos aqui, por área. Leia a página da área antes de uma mudança que não seja trivial.
Em português. Toda mudança entra com a [documentação dela em dia](contributing/documentation-upkeep.md), e página nova
entra no índice da pasta.

| Arquivo | O que é |
| --- | --- |
| [`contributing/README.md`](contributing/README.md) | Índice da pasta |
| [`contributing/setup.md`](contributing/setup.md) | **Montar a máquina.** O que instalar, como rodar e o que não rodar |
| [`contributing/issues-branches-and-pull-requests.md`](contributing/issues-branches-and-pull-requests.md) | **Fluxo.** Issue, branch e pull request, as exceções e o que confere cada regra |
| [`contributing/commits.md`](contributing/commits.md) | **Commits.** Cabeçalho, corpo, tipos e o que recusa uma mensagem |
| [`contributing/writing.md`](contributing/writing.md) | **Escrita.** Como escrever páginas, ADRs, issues e commits, o que cortar e como revisar um texto |
| [`contributing/documentation-upkeep.md`](contributing/documentation-upkeep.md) | **Documentação em dia.** Que páginas abrir para cada tipo de mudança, e o que dizer no pull request |
| [`contributing/architecture.md`](contributing/architecture.md) | **Arquitetura.** Que arquivo abrir para cada mudança, núcleo puro e efeitos, fluxo de dados |
| [`contributing/code-style.md`](contributing/code-style.md) | **Estilo de código.** Nomes, quando usar `enum` ou constante, tipos, funções, erros, sem comentários |
| [`contributing/design-principles.md`](contributing/design-principles.md) | **Princípios.** Regra da dependência, núcleo puro, SOLID, código limpo e quando não aplicar |
| [`contributing/design-patterns.md`](contributing/design-patterns.md) | **Padrões** por problema, os clássicos e o que viram em Rust, e quando não usar |
| [`contributing/testing.md`](contributing/testing.md) | **Testes.** O que testar, em que nível, como saber se um teste vale a pena e como refatorar |
| [`contributing/security.md`](contributing/security.md) | **Segurança.** Em quem confiar, comandos, caminhos, rede, segredos, dependências |
| [`contributing/lists.md`](contributing/lists.md) | **Listas.** Formato, fontes, o que é gerado, critério de entrada e revisão |
| [`contributing/privacy.md`](contributing/privacy.md) | **Privacidade.** Dado pessoal e de cliente, o que barra cada um e o que fazer se vazar |
| [`contributing/ci.md`](contributing/ci.md) | **CI.** O que cada job roda, o equivalente local e as armadilhas conhecidas |
| [`contributing/documentation-site.md`](contributing/documentation-site.md) | **Site.** Como montar o site da documentação, o que entra, o menu e os links |

## Decisões: `adr/`

Uma página por decisão importante: o problema, o que foi decidido, o que isso custa e o que faria rever. O índice, com
todas elas, e as regras para escrever uma nova estão em [`adr/README.md`](adr/README.md).

## Bugs corrigidos: `bugs/`

Cada bug já corrigido, com a causa raiz, a versão do conserto, como foi achado e como saber que não voltou. Leia o
índice antes de um trabalho que não seja trivial.

| Arquivo | O que é |
| --- | --- |
| [`bugs/README.md`](bugs/README.md) | O índice, as severidades, o modelo de entrada e como registrar |
| [`bugs/ci-and-github.md`](bugs/ci-and-github.md) | Jobs do CI, actions, pull requests, modelos do GitHub e o site da documentação |
| [`bugs/collection.md`](bugs/collection.md) | A coleta, que saiu do `wlbr`: a entrada fica pela lição |
| [`bugs/hooks-and-tests.md`](bugs/hooks-and-tests.md) | Os hooks e os testes do repositório |
| [`bugs/lists.md`](bugs/lists.md) | O gerador, a conferência das listas e os exemplos de uso |
| [`bugs/target.md`](bugs/target.md) | O `wlbr target`: o que ele lê, o que vai para a lista do alvo e o que ele aponta |
| [`bugs/workflow-and-process.md`](bugs/workflow-and-process.md) | Worktrees, branches, commits, envio, versões e instruções de trabalho |

## O que mudou: `releases/`

O histórico técnico do projeto. O [`CHANGELOG.md`](../CHANGELOG.md) da raiz é só o índice desta pasta, gerado.

| Arquivo | O que é |
| --- | --- |
| [`releases/README.md`](releases/README.md) | Como registrar uma mudança, fechar uma versão e publicá-la |
| [`releases/unreleased.md`](releases/unreleased.md) | O que mudou e ainda não saiu numa versão |

Cada versão fechada ganha uma página `X.Y.Z.md`, com a linha dela no `CHANGELOG.md`.

## Base legal e fontes: arquivos soltos

| Arquivo | O que é |
| --- | --- |
| [`legal.md`](legal.md) | Aspectos legais e éticos: LGPD, dados pessoais, licenças das listas e termos do Wayback Machine e do Common Crawl |
| [`sources.md`](sources.md) | Registro das fontes das listas gerais e da base legal, com a data da consulta |
| [`framework-sources.md`](framework-sources.md) | De onde veio cada arquivo de `lists/frameworks/` |

## Documentação fora de `docs`

| Arquivo | O que é |
| --- | --- |
| [`README.md`](../README.md) | O que são as listas e o `wlbr`, com um exemplo, o que o projeto não faz, o que vem, a medição e as licenças |
| [`CONTRIBUTING.md`](../CONTRIBUTING.md) | Como contribuir, do ambiente ao pull request |
| [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) | O que se espera de quem participa e como denunciar |
| [`SECURITY.md`](../SECURITY.md) | Como reportar uma falha ou um dado pessoal achado numa lista |
| [`lists/frameworks/README.md`](../lists/frameworks/README.md) | Índice das listas por tecnologia, como usar e os cuidados em produção |
| [`third-party/README.md`](../third-party/README.md) | As listas de terceiros e a licença de cada uma. O [`raft`](../third-party/raft/README.md) e o [SecLists](../third-party/seclists/README.md) têm a própria página |
| [`lists/combined/README.md`](../lists/combined/README.md) | A lista combinada: como é feita e o que a GPL pede a quem a redistribui |
| [`crates/wlbr/tests/reading/README.md`](../crates/wlbr/tests/reading/README.md) | As linhas e as saídas de ferramentas que o teste passa ao `wlbr target`, e como gravar outra |
