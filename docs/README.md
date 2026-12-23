# Documentação do wordlists-pt-br

O mapa de tudo o que está em `docs`: o que cada pasta guarda, em que idioma e quando ler. **Os nomes de arquivo e de
pasta são em inglês; o texto da documentação é em português.**

**Mantenha este arquivo em dia.** Um arquivo novo, movido ou apagado em `docs` muda este mapa no mesmo commit.

## Por onde começar

- Para montar a máquina e rodar o projeto: [setup](contributing/setup.md).
- Antes de mudar código: a página da área em [convenções](contributing/README.md).
- Antes de mexer em listas ou na coleta: [listas](contributing/lists.md) e [privacidade](contributing/privacy.md).
- Para entender o CI e o que bloqueia um PR: [CI](contributing/ci.md).
- Para saber em que base legal a coleta se apoia: [aspectos legais](legal.md) e [fontes](fontes.md).

## Convenções de código: `contributing/`

Como o código e as listas são escritos aqui, por área. Leia a página da área antes de uma mudança que não seja trivial.
Em português. Quem muda uma convenção atualiza a página no mesmo trabalho, e página nova entra no índice da pasta.

| Arquivo | O que é |
| --- | --- |
| [`contributing/README.md`](contributing/README.md) | Índice da pasta |
| [`contributing/setup.md`](contributing/setup.md) | **Montar a máquina.** O que instalar, como rodar e o que não rodar |
| [`contributing/architecture.md`](contributing/architecture.md) | **Arquitetura.** Núcleo puro e efeitos, fluxo de dados, onde fica cada coisa |
| [`contributing/code-style.md`](contributing/code-style.md) | **Estilo de código.** Nomes, literais, tipos, funções, erros, sem comentários |
| [`contributing/design-patterns.md`](contributing/design-patterns.md) | **Padrões** que o código já usa, por problema, e quando não usar |
| [`contributing/testing.md`](contributing/testing.md) | **Testes.** O que testar, em que nível, e como saber se um teste vale a pena |
| [`contributing/security.md`](contributing/security.md) | **Segurança.** Em quem confiar, comandos, caminhos, rede, segredos, dependências |
| [`contributing/lists.md`](contributing/lists.md) | **Listas.** Formato, fontes, o que é gerado, critério de entrada e revisão |
| [`contributing/privacy.md`](contributing/privacy.md) | **Privacidade.** Dado pessoal e de cliente, o que barra cada um e o que fazer se vazar |
| [`contributing/ci.md`](contributing/ci.md) | **CI.** O que cada job roda, o equivalente local e as armadilhas conhecidas |

## Base legal: arquivos soltos

| Arquivo | O que é |
| --- | --- |
| [`legal.md`](legal.md) | Aspectos legais e éticos da coleta: LGPD, Common Crawl, Internet Archive, dados pessoais |
| [`fontes.md`](fontes.md) | Registro de toda fonte usada ou consultada, com a licença e a data da consulta |
