# Changelog

Histórico técnico das listas e do `wlbr`, para quem mantém o projeto. Cada versão tem a própria página em
[`docs/releases`](docs/releases), e esta tabela é só o índice.

| Versão | Data | Situação | Resumo | Mudanças |
| --- | --- | --- | --- | --- |
| [Não lançado](docs/releases/unreleased.md) | — | Em desenvolvimento | O `wlbr target` deixa fora da lista a senha de uma credencial com um CPF, um telefone ou uma matrícula como usuário, que ia para ela sem aviso. Ele também deixa de apontar como senha um site com porta, uma hora ou um link de fonte dentro de uma query. | Corrigido: 2 |
| [0.1.0-rc.3](docs/releases/0.1.0-rc.3.md) | 29/12/2026 | Pré-lançamento | O `wlbr target` lê mais linhas de um log, de um HTML e de um `robots.txt`, e aponta um CPF ou CNPJ sozinho na linha. Ele também deixa fora da lista o pedaço de senha que ainda passava em vários formatos e o texto de uma chave privada, e aponta a linha em que ela começa. A senha com parêntese ou aspas antes do `@` volta a ser apontada, e a com `+` num `.env` passa a ser. O texto do projeto no perfil do mantenedor no GitHub passa a ser mantido neste repositório, em inglês, e muda junto com o projeto. | Corrigido: 5<br>Documentação: 3 |
| [0.1.0-rc.2](docs/releases/0.1.0-rc.2.md) | 28/12/2026 | Pré-lançamento | As listas ganham uma seleção de 150 linhas para a primeira passada em cada site. O `wlbr target` lê a pasta inteira de um teste, com a saída do `httpx`, do `katana` e de um CSV como ela vem, e, com o `--host`, deixa de fora as URLs de outros sites. Uma lista do alvo feita com uma versão anterior pode ter uma senha: gere-a de novo. A documentação ganha um site, com menu e busca. Ela foi revista contra o código, diz o que fazer com um dado pessoal numa versão publicada e resume a redação vigente da LGPD. A release da `0.1.0-rc.0` foi apagada do GitHub, porque o programa de Windows dela levava uma biblioteca da Microsoft sem autorização clara para isso: quem o baixou deve trocá-lo pelo desta versão. | Adicionado: 2<br>Corrigido: 6<br>Build e publicação: 1<br>Documentação: 6 |
| [0.1.0-rc.1](docs/releases/0.1.0-rc.1.md) | 27/12/2026 | Pré-lançamento | O programa de Windows deixa de levar a biblioteca de C da Microsoft, o `wlbr target` passa a apontar a linha de uma senha num parâmetro, e a documentação ganha uma convenção de escrita. | Alterado: 1<br>Corrigido: 1<br>Documentação: 2 |
| [0.1.0-rc.0](docs/releases/0.1.0-rc.0.md) | 27/12/2026 | Pré-lançamento | O projeto ganha as primeiras listas em português do Brasil (caminhos e parâmetros ordenados por uso, uma lista por tecnologia e uma combinada com o `raft` e o SecLists) e o CLI `wlbr`, que gera e confere as listas e monta uma lista sob medida para um teste autorizado, a partir das URLs do alvo. | Adicionado: 6<br>Alterado: 1<br>Segurança: 1<br>Build e publicação: 6<br>Testes: 1<br>Documentação: 5 |

Este arquivo é gerado por `just changelog-index`; não o edite à mão. Como registrar uma mudança e fechar uma versão
está no [guia das páginas](docs/releases/README.md). O texto para quem usa o projeto está nas linhas `Para quem usa`
de cada página e na GitHub Release.
