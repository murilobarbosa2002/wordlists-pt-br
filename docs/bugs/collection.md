# Bugs: coleta

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O nome de um setor podia levar a coleta a escrever fora da pasta dela

- **Data:** 2026-12-25
- **Severidade:** alta
- **Commit:** `3bbbc40d`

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

`collect_refuses_a_sector_name_that_leaves_the_raw_folder`, em `crates/wlbr/tests/cli.rs`, falha sem o conserto: o
arquivo de fora fica vazio. Em `crates/wlbr/src/config.rs`, `every_accepted_name_stays_in_its_folder` confere, com nomes
sorteados, que o caminho montado com um nome aceito continua na pasta.
