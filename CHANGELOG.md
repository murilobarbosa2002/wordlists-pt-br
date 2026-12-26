# Changelog

Histórico técnico do `wlbr`, para quem desenvolve e mantém o projeto. Cada versão tem a própria página em
[`docs/releases`](docs/releases), e esta tabela é só o índice.

| Versão | Data | Situação | Resumo | Mudanças |
| --- | --- | --- | --- | --- |
| [Não lançado](docs/releases/unreleased.md) | — | Em desenvolvimento | O projeto ganha as primeiras listas em português do Brasil (caminhos e parâmetros ordenados por uso, uma lista por tecnologia e uma combinada com o `raft` e o SecLists) e o CLI `wlbr`, que coleta, filtra, ranqueia e gera as listas, com o filtro de dados pessoais antes de qualquer escrita em disco. O `wlbr` também monta uma lista sob medida para um teste autorizado, a partir das URLs do alvo. Ainda não há versão lançada: o benchmark não está implementado e a coleta nunca rodou contra o Wayback Machine de verdade. | Adicionado: 5<br>Alterado: 1<br>Segurança: 2<br>Build e publicação: 5<br>Testes: 1<br>Documentação: 5 |

Este arquivo é gerado por `just changelog-index`; não o edite à mão. Como registrar uma mudança e fechar uma versão
está no [guia das páginas](docs/releases/README.md). O texto para quem usa o projeto está na linha `Para quem usa` de
cada entrada e na GitHub Release.
