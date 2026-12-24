# Convenções de código

Leia a página da área que você vai mudar, antes de mudá-la. O processo (issue, branch, pull request) está no
[`CONTRIBUTING.md`](../../CONTRIBUTING.md), e o registro de cada mudança, em [`docs/releases`](../releases/README.md).

| Página | O que ela define |
| --- | --- |
| [Montar a máquina](setup.md) | O que instalar, como rodar os mesmos comandos do CI e o que não rodar |
| [Arquitetura](architecture.md) | Núcleo puro e efeitos, o fluxo de dados, onde entra o código novo |
| [Estilo de código](code-style.md) | Nomes, literais, tipos, funções, erros e a regra de não ter comentários |
| [Design patterns](design-patterns.md) | Padrões que este código já usa, por problema, e quando não usar |
| [Testes](testing.md) | O que testar, em que nível, e como saber se um teste vale a pena |
| [Segurança](security.md) | Em quem confiar, comandos, caminhos, rede, segredos e dependências |
| [Listas](lists.md) | Formato, fontes, o que é gerado, critério de entrada e revisão |
| [Privacidade](privacy.md) | Dado pessoal e de cliente: o que barra cada um e o que fazer se vazar |
| [CI](ci.md) | O que cada job roda, o equivalente local e as armadilhas conhecidas |

O porquê das escolhas maiores está nos [ADRs](../adr/README.md).

Estas páginas são para código novo e para o código que uma mudança toca. Não são motivo para reescrever o que ninguém
pediu para mudar. Quando uma delas deixar de bater com o projeto, corrija-a no mesmo trabalho que mostrou isso.

O código que já existe ainda usa nomes em português e tem comentários: a migração para o que estas páginas definem é
uma issue própria, e não se faz de passagem.
