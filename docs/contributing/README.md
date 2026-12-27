# Convenções de código

Leia a página da área que você vai mudar, antes de mudá-la. O [`CONTRIBUTING.md`](../../CONTRIBUTING.md) traz o resumo
para quem chega, e o registro de cada mudança fica em [`docs/releases`](../releases/README.md).

| Página | O que ela define |
| --- | --- |
| [Montar a máquina](setup.md) | O que instalar, como rodar os mesmos comandos do CI e o que não rodar |
| [Issues, branches e pull requests](issues-branches-and-pull-requests.md) | O caminho de uma mudança, os nomes, as exceções e o que confere cada regra |
| [Commits](commits.md) | Cabeçalho, corpo, tipos e o que recusa uma mensagem |
| [Escrita](writing.md) | Como escrever páginas, ADRs, issues e commits, o que cortar e como revisar um texto |
| [Documentação em dia](documentation-upkeep.md) | Toda mudança conserta as páginas que deixou erradas: que páginas abrir para cada tipo de mudança |
| [Arquitetura](architecture.md) | Que arquivo abrir para cada mudança, o que é regra e o que é programa, onde entra o código novo |
| [Estilo de código](code-style.md) | Nomes, quando usar `enum` ou constante, tipos, funções, erros e a regra de não ter comentários |
| [Princípios de desenho](design-principles.md) | Regra da dependência, núcleo puro, SOLID e código limpo, com exemplos daqui e quando não aplicar |
| [Design patterns](design-patterns.md) | Padrões por problema, os clássicos e o que viram em Rust, e quando não usar |
| [Testes](testing.md) | O que testar, em que nível, como saber se um teste vale a pena e como refatorar com segurança |
| [Segurança](security.md) | Em quem confiar, comandos, caminhos, rede, segredos e dependências |
| [Listas](lists.md) | Formato, fontes, o que é gerado, critério de entrada e revisão |
| [Privacidade](privacy.md) | Dado pessoal e de cliente: o que barra cada um e o que fazer se vazar |
| [CI](ci.md) | O que cada job roda, o equivalente local e as armadilhas conhecidas |
| [O site da documentação](documentation-site.md) | Como montar, o que entra, o menu, os links e a publicação |

O porquê das escolhas maiores está nos [ADRs](../adr/README.md).

Estas páginas são para código novo e para o código que uma mudança toca. Não são motivo para reescrever o que ninguém
pediu para mudar. Quando a sua mudança deixar uma página errada, qualquer que seja, o conserto entra no mesmo pull
request. Se ela já estava errada, abra uma issue. O passo a passo está em [documentação em
dia](documentation-upkeep.md).

Uma regra que muda aqui pode estar repetida no `CONTRIBUTING.md`, no `CLAUDE.md`, num ADR, em `.claude` ou em `.github`.
Procure-a com `git grep` e corrija tudo no mesmo trabalho: nada confere isso sozinho.
