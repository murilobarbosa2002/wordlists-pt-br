# Design patterns

Parta do problema. Se nenhuma destas linhas descreve o seu, escreva a função simples.

| Problema | Padrão | Neste código |
| --- | --- | --- |
| Uma decisão sem entrada nem saída | Função pura | `contains_personal_data`, `normalize_term`, `rank_terms` |
| Testar um efeito de rede sem rede | O endereço entra como argumento | `Options.base_url`, trocado por um servidor simulado nos testes |
| Um processamento em etapas | Linha de montagem: cada etapa lê e escreve arquivos | `collect`, `normalize`, `rank`, `generate`, `combine` |
| Uma regra que o usuário ajusta | Configuração versionada, lida para uma `struct` | `config/collection.toml` e `Rules` |
| Dado que pode ser calculado | Derivado: calculado, nunca guardado à mão | As listas em `content/`, `parameters/` e `combined/`, e o `CHANGELOG.md` |
| Garantir que o derivado está em dia | Comparar o que está no Git com o que seria gerado | `wlbr generate --check`, `wlbr combine --check` e `just changelog-check`, no CI |
| Uma entrada que pode conter dado pessoal | Filtro que falha fechado, antes de qualquer escrita | `contains_personal_data` dentro de `write_names_from_urls` |
| Uma entrada de quem testa, com dado pessoal no meio | Filtro por nome: sai o pedaço, e o resto é aproveitado | `clean_name`, no `target` |
| Uma propriedade que vale para qualquer entrada | Teste de propriedades | Normalização idempotente, todo CPF válido detectado (`proptest`) |
| Um comportamento por arquivo de dados | Uma linha de diretiva no próprio arquivo | `#! no-plural` e `#! literal` nas listas manuais |
| Um arquivo de terceiros que não pode mudar | O hash gravado ao lado, comparado por um teste | `third-party/SHA256SUMS` e `tests/third_party.rs` |
| Um índice escrito à mão que precisa citar todos os arquivos | Um teste compara o índice com a pasta | `tests/frameworks.rs`, com `frameworks/README.md` e `docs/framework-sources.md` |
| Uma lista que cresce | Um lugar que a lê, ordenada por relevância | `generate::build_list` |

## Quando não usar

- **Uma implementação e nenhuma segunda à vista:** sem `trait`, sem fábrica.
- **Estado global mutável:** esconde uma dependência e vaza entre testes. Uma regex compilada uma vez (`LazyLock`) é
  constante, não estado, e pode ficar.
- **Herança de comportamento por `trait` para compartilhar código:** componha funções.
- **Um cache:** só com uma medição, e com a regra que o esvazia no mesmo lugar.
- **`async` onde não há espera:** só o que fala com a rede é assíncrono. O resto é código comum.
- **Uma opção de linha de comando para cada detalhe:** o que muda a coleta vai para `config/`, versionado, para a
  coleta ser reproduzível.

Um padrão novo no projeto, ou um segundo para um problema desta tabela, precisa de um [ADR](../adr/README.md).
