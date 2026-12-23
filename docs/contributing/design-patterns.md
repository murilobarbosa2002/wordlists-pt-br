# Design patterns

Parta do problema. Se nenhuma destas linhas descreve o seu, escreva a função simples.

| Problema | Padrão | Neste código |
| --- | --- | --- |
| Uma decisão sem entrada nem saída | Função pura | `contem_dado_pessoal`, `normalizar_termo`, `ranquear` |
| Testar um efeito de rede sem rede | O endereço entra como argumento | `Opcoes.base_url`, trocado por um servidor simulado nos testes |
| Um processamento em etapas | Linha de montagem: cada etapa lê e escreve arquivos | `coletar`, `normalizar`, `ranquear`, `gerar` |
| Uma regra que o usuário ajusta | Configuração versionada, lida para uma `struct` | `config/coleta.toml` e `Regras` |
| Dado que pode ser calculado | Derivado: calculado, nunca guardado à mão | As listas em `conteudo/` e `parametros/` |
| Garantir que o derivado está em dia | Comparar o que está no Git com o que seria gerado | `wlbr gerar --verificar`, no CI |
| Uma entrada que pode conter dado pessoal | Filtro que falha fechado, antes de qualquer escrita | `contem_dado_pessoal` dentro de `processar_linhas` |
| Uma propriedade que vale para qualquer entrada | Teste de propriedades | Normalização idempotente, todo CPF válido detectado (`proptest`) |
| Um comportamento por arquivo de dados | Uma linha de diretiva no próprio arquivo | `#! sem-plural` nas listas manuais |
| Uma lista que cresce | Um lugar que a lê, ordenada por relevância | `gerar::montar` |

## Quando não usar

- **Uma implementação e nenhuma segunda à vista:** sem `trait`, sem fábrica.
- **Estado global mutável:** esconde uma dependência e vaza entre testes. Uma regex compilada uma vez (`LazyLock`) é
  constante, não estado, e pode ficar.
- **Herança de comportamento por `trait` para compartilhar código:** componha funções.
- **Um cache:** só com uma medição, e com a regra que o esvazia no mesmo lugar.
- **`async` onde não há espera:** só o que fala com a rede é assíncrono. O resto é código comum.
- **Uma opção de linha de comando para cada detalhe:** o que muda a coleta vai para `config/`, versionado, para a
  coleta ser reproduzível.

Um padrão novo no projeto, ou um segundo para um problema desta tabela, precisa de um ADR.
