# Bugs: coleta

O índice, as severidades e o modelo de entrada estão no [README](README.md).

A coleta saiu do `wlbr` em 2026-12-26 ([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)). A entrada fica pela lição:
um nome lido de um arquivo é validado antes de virar nome de arquivo.

## O nome de um setor podia levar a coleta a escrever fora da pasta dela

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `3bbbc40d`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Com um setor chamado `../../outside` em `config/domains.toml`, o `wlbr collect` criava, esvaziava ou sobrescrevia
um arquivo `.tsv` fora de `data/raw/`, mesmo quando a coleta falhava logo depois.

### Causa raiz

O nome do setor era um texto qualquer, usado direto para montar o nome do arquivo. A página de
[segurança](../contributing/security.md#caminhos) já pedia para validar um nome assim, mas o código era anterior a ela e
nada conferia.

### Como foi encontrado

Numa leitura do código em busca de dados de fora que viram caminho. Depois foi reproduzido numa pasta temporária.

### Impacto

Nenhum conhecido. O `config/domains.toml` do repositório não tem domínios, e a coleta nunca rodou contra o serviço real.
Para causar dano, alguém precisaria rodar o `collect` com uma configuração escrita por outra pessoa, e só arquivos
`.tsv` seriam atingidos. Por isso o relatório privado diz gravidade baixa. A severidade alta daqui segue a escala deste
registro: algo agia onde não devia.

### Correção

O nome passou a ser o tipo `SectorName`, que só aceita letras sem acento, números e hífen. Um nome inválido é recusado ao
ler a configuração, antes de qualquer escrita.

### Verificação

Um teste do CLI falhava sem o conserto, com o arquivo de fora vazio, e uma propriedade conferia, com nomes sorteados, que o
caminho montado com um nome aceito continuava na pasta. Os dois saíram junto com o comando.
