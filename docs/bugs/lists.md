# Bugs: listas

O que o gerador produz, o que a conferência das listas aceita ou recusa, e os exemplos de como usar as listas.

O índice, as severidades e o modelo de entrada estão no [README](README.md).

Até a `0.1.0-rc.3`, o `generate`, o `combine`, o `verify` e o `diff` eram comandos do `wlbr`. Hoje são do `wlbr-lists`,
e o que uma entrada antiga cita deles em `crates/wlbr`, um arquivo ou um teste, está com o mesmo nome em
`crates/wlbr-lists`. Os testes que leem as listas do repositório, como `actions.rs`, foram junto.

## O gerador criava plurais como `cupoms` e `promocaos`

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `2ff4fcdc`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O gerador produzia palavras que não existem: `cupoms`, `promocaos`, `vendedors`.

### Causa raiz

O plural era só um `s` no fim da palavra, que não é a regra do português para `ão`, `m`, `r`, `z` e `l`.

### Como foi encontrado

Na leitura de uma amostra da primeira lista gerada.

### Impacto

Cada palavra inexistente é uma requisição gasta à toa. Nenhuma lista com esses termos foi publicada.

### Correção

`pluralize` segue as regras do português e só vale para uma palavra simples, com mais de três letras. A diretiva
`#! no-plural` desliga o plural de um arquivo inteiro.

### Verificação

`plural_follows_portuguese_rules`, em `crates/wlbr/src/variations.rs`, falha com o plural antigo.

## O gerador punha plural em verbo e sigla e mudava a grafia dos parâmetros

- **Data:** 2026-12-23
- **Severidade:** média
- **Commit:** `b70c52b8`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O gerador produzia plurais como `pagares` e `nfses`. Nos parâmetros, um nome escrito à mão como `idProduto` virava
`idproduto`, e `pedido_id` gerava também `pedido-id`.

### Causa raiz

Eram três causas. Todo termo terminado em `r` ganhava plural, e quase todo verbo termina assim. A lista de siglas sem
plural era curta. E a montagem da lista passava tudo para minúsculas, o que serve para caminhos, mas não para
parâmetros, que costumam diferenciar maiúsculas.

### Como foi encontrado

Numa revisão termo a termo das listas, antes do merge.

### Impacto

Requisições gastas com palavras que não existem, e parâmetros com uma grafia que o alvo poderia não reconhecer. `nfses`
e `pedido-id` chegaram à lista de uma branch enviada ao GitHub, mas não à `main`. `pagares` não chegou a nenhuma.

### Correção

Só palavras em `or` ou `z` ganham `es`, a lista de siglas cresceu, e um parâmetro escrito à mão mantém as maiúsculas e
não ganha variação com hífen.

### Verificação

`verbs_and_system_names_have_no_plural`, `electronic_invoice_acronyms_have_no_plural` e
`parameters_have_no_hyphen_variant`, em `crates/wlbr/src/variations.rs`, e `handwritten_parameters_keep_their_case`, em
`crates/wlbr/src/generate.rs`. Os quatro falhavam antes do conserto. Uma sigla nova que pareça uma palavra ainda ganha
plural até entrar na lista ou num arquivo com `#! no-plural`.

## A conferência das listas recusava nomes compridos legítimos

- **Data:** 2026-12-24
- **Severidade:** média
- **Commit:** `7935e0a3`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

`wlbr verify` acusava dado pessoal em nomes públicos e comuns, como
`wp-content/plugins/pagarme-payments-for-woocommerce/readme.txt`.

### Causa raiz

A conferência das listas escritas à mão usava o mesmo filtro da coleta, que trata toda sequência longa de letras,
números e hífens como um token. Na coleta, descartar na dúvida custa pouco. Numa lista revisada por pessoas, o custo é
perder um caminho útil.

### Como foi encontrado

Ao criar as listas por tecnologia: a conferência recusou nomes de plugins e de integrações.

### Impacto

Dois parâmetros tinham ficado de fora da lista por causa dessa regra.

### Correção

A conferência das listas ganhou uma regra própria, `is_personal_data_in_curated_list`, que aceita um nome comprido feito
de quatro ou mais palavras. O filtro da coleta e o da lista combinada não mudaram.

### Verificação

`curated_list_accepts_long_names_made_of_words` e `curated_list_still_rejects_tokens_and_identifiers`, em
`crates/wlbr/src/pii.rs`. O primeiro falha sem a regra, e o segundo garante que tokens, CPF e e-mail continuam
recusados.

## A conferência das listas passava sem conferir quando faltava uma pasta

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `a9e77ed4`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Sem as pastas `sectors/` e `seeds/`, `wlbr generate --check` respondia "listas geradas em sincronia", e `wlbr verify`,
"listas ok". Os dois saíam com sucesso sem ter conferido nada.

### Causa raiz

As duas leituras tratavam uma pasta ausente como uma pasta sem listas. O `generate` também pulava uma lista sem termos e
ignorava um erro ao listar a pasta. O `verify` conferia ainda `api/` e `subdomains/`, que não existem, e por isso não podia
falhar com uma pasta ausente.

### Como foi encontrado

Ao planejar a mudança das pastas do projeto: uma pasta renomeada deixaria o CI verde sem conferir as listas.

### Impacto

Nenhum conhecido, porque as pastas sempre existiram.

### Correção

Uma pasta que falta, que não abre ou que não tem termos é um erro nos dois comandos, e a mensagem diz qual é. O `verify`
deixou de citar as pastas que não existem.

### Verificação

`a_missing_or_empty_source_folder_stops_generate_before_it_writes` e `a_missing_or_empty_list_folder_fails_verify`, em
`crates/wlbr/tests/cli.rs`. Os dois falham sem o conserto. O erro ao listar uma pasta que abriu não tem teste.

## O `verify` e o `generate` não diziam qual arquivo falhou

- **Data:** 2026-12-26
- **Severidade:** média
- **Commit:** `c0610609`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se uma lista não abria, o `verify` mostrava só o erro do sistema, como "Acesso negado", sem dizer qual. O `generate`
fazia o mesmo ao gravar. Já o `generate --check` respondia "fora de sincronia (rode `wlbr generate`)", e gerar as listas
de novo não resolve um arquivo que não abre.

### Causa raiz

Um erro do `std::fs` não traz o caminho do arquivo, e essas leituras e gravações o deixavam subir com um `?`, sem
contexto. No `generate --check`, um `.ok()` transformava qualquer erro de leitura em lista desatualizada.

### Como foi encontrado

Na leitura do código durante a reorganização do `wlbr`. Cada caso foi depois reproduzido.

### Impacto

Nenhum conhecido. Os comandos já saíam com erro, então nada passava sem ser conferido.

### Correção

As mensagens dizem o que o comando fazia, com que arquivo ou pasta, e o motivo. No `generate --check`, só uma lista
ausente ou com outro conteúdo está fora de sincronia. Outro erro de leitura interrompe a conferência.

### Verificação

`generate_check_calls_a_missing_or_different_list_outdated`, `generate_check_names_the_list_it_could_not_read`,
`generate_names_the_list_or_the_folder_it_could_not_write` e `verify_names_the_list_it_could_not_read`, em
`crates/wlbr/tests/cli.rs`. Os três últimos falham sem o conserto, e o primeiro garante que uma lista ausente continua
fora de sincronia. O erro ao listar uma pasta que abriu não tem teste.

## O `combine` e o `diff` não diziam qual arquivo falhou

- **Data:** 2026-12-26
- **Severidade:** média
- **Commit:** `8e86416d`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se o `combine` não conseguia criar a pasta `combined`, ou se o `diff` não conseguia ler um arquivo do SecLists, a
mensagem era só o erro do sistema. Sem acesso à pasta `combined`, o `combine --check` respondia "fora de sincronia (rode
`wlbr combine`)", e gerar a lista de novo não resolve isso.

### Causa raiz

A do [caso anterior](#o-verify-e-o-generate-não-diziam-qual-arquivo-falhou): um `?` sem contexto. No `combine --check`, a
pergunta era feita com `Path::exists`, que responde "não" também quando não consegue descobrir.

### Como foi encontrado

Ao consertar o caso anterior, procurando o mesmo defeito nos outros comandos.

### Impacto

Nenhum conhecido. Os comandos já saíam com erro, então nada passava sem ser conferido.

### Correção

As mensagens dizem o que o comando fazia, com que arquivo ou pasta, e o motivo. O `combine --check` compara os bytes da
lista, como o `generate --check`, e só uma lista ausente ou com outro conteúdo está fora de sincronia.

### Verificação

`combine_names_the_list_or_the_folder_it_could_not_write`, `combine_check_names_the_list_it_could_not_reach`,
`combine_check_calls_a_missing_or_different_list_outdated` e `diff_names_the_seclists_file_it_could_not_read`, em
`crates/wlbr/tests/cli.rs`. Os quatro falham sem o conserto. O erro ao listar uma pasta que abriu não tem teste.

## O `verify` e o `diff` pulavam em silêncio um link que não conseguiam seguir

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `d262daa7`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se uma subpasta de listas era um link com o destino apagado, o `verify` respondia "listas ok" e saía com sucesso, sem dizer
que não tinha lido nada dali. O `diff` também a pulava, e contava como novos os termos das listas fora de alcance. Uma
pasta comum sem permissão de leitura já era um erro nos dois.

### Causa raiz

Os dois perguntavam com `Path::is_dir` se cada item era uma pasta, e essa função responde "não" também quando não consegue
descobrir. O item não era uma pasta nem um `.txt`, e o laço seguia adiante.

### Como foi encontrado

Na revisão do conserto [anterior](#o-combine-e-o-diff-não-diziam-qual-arquivo-falhou), em que `Path::exists` tinha o mesmo
defeito.

### Impacto

Nenhum conhecido. As pastas de listas do repositório não têm links.

### Correção

Os dois comandos consultam o item com `fs::metadata`, que devolve o erro, e param com o caminho e o motivo. Vale para um
link quebrado com qualquer nome, porque não há como saber se ele levava a uma pasta com listas. Vale também para um link
que leva a uma pasta acima dele: antes, os comandos liam as mesmas listas dezenas de vezes, até o sistema desistir, e
terminavam com sucesso.

### Verificação

`verify_and_diff_name_the_link_they_could_not_follow`, em `crates/wlbr/tests/cli.rs`, com um link para si mesmo e um com o
destino apagado. Falha sem o conserto de cada comando. O link para uma pasta acima foi conferido à mão, no Windows, e não
tem teste.

## Três comandos ignoravam listas sem avisar

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `eb905bf4`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

- Com uma lista numa subpasta de `sectors/` ou `seeds/`, o `verify` a aprovava, e o `generate` não a lia. Os termos não
  chegavam às listas finais, e o `generate --check` respondia "listas geradas em sincronia". O `generate` pulava
  também um link quebrado nessas pastas, se o nome não terminava em `.txt`.
- Um arquivo com a extensão `.TXT` era pulado pelo `verify`, pelo `generate` e pelo `diff`. O `verify` respondia "listas
  ok" mesmo que ele tivesse uma linha repetida ou um dado pessoal. Os testes do índice de `frameworks/` e das licenças de
  `third-party/` também não o viam.
- Com uma pasta do SecLists sem nenhuma lista, o `diff` mostrava 0% de sobreposição, como se todo termo fosse novo.

### Causa raiz

A leitura das pastas passava por cima do que não reconhecia, sem dizer. A do `generate` não olhava se um item era uma
pasta, a extensão era comparada com `txt` exatamente, e o `diff` não conferia se tinha achado alguma lista, como o
`generate` e o `verify` já faziam.

### Como foi encontrado

Na revisão do conserto [anterior](#o-verify-e-o-diff-pulavam-em-silêncio-um-link-que-não-conseguiam-seguir), ao procurar
outras formas de um comando terminar com sucesso sem ter lido tudo.

### Impacto

Nenhum conhecido. O repositório nunca teve subpasta em `sectors/` ou `seeds/`, nem arquivo `.TXT`.

### Correção

O `generate` recusa uma subpasta e um link que não consegue seguir, e diz qual é. A extensão é comparada sem diferenciar
maiúsculas, também nesses dois testes. O `diff` falha quando a pasta do SecLists não tem nenhuma lista.

### Verificação

`generate_refuses_a_subfolder_in_the_sources`, `generate_names_the_link_it_could_not_follow`,
`a_list_with_an_uppercase_extension_is_read` e `diff_refuses_a_seclists_folder_without_lists`, em
`crates/wlbr/tests/cli.rs`. Os quatro falham sem o conserto. Os filtros dos dois testes do repositório foram conferidos
com um `.TXT` plantado em cada pasta. Um arquivo com outra extensão, como `.md`, continua sendo pulado sem aviso.

## Uma versão `-top1k` antiga sobrava quando a lista encolhia

- **Data:** 2026-12-26
- **Severidade:** média
- **Commit:** `07d8fd2f`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se uma lista encolhia para 1.000 termos ou menos, a `-top1k` antiga ficava em `content/` ou `parameters/`, com termos que
já tinham saído da lista. O `generate --check` respondia "listas geradas em sincronia". O mesmo valia para a `-top10k`.

### Causa raiz

O `generate` só conhecia as versões que ia gravar. Uma versão que deixava de ser gerada saía da conta: nem a gravação nem
a conferência olhavam para ela.

### Como foi encontrado

Ao escrever os testes dos cortes, antes de mudar o programa de pasta. Foi depois reproduzido.

### Impacto

Nenhum conhecido. Nenhuma lista encolheu a esse ponto: a mais próxima do limite tem 1.272 termos.

### Correção

A regra dos cortes passa a dizer também quais a lista não alcança. O `generate` apaga essas versões, depois de gravar as
listas, e diz qual apagou. Só avisar deixaria alguém com a tarefa de apagar à mão um arquivo que é gerado e está no Git. O
`--check` as acusa como fora de sincronia. Nenhum outro arquivo da pasta é apagado.

### Verificação

`a_cut_that_the_list_no_longer_reaches_is_outdated_and_removed`, `generate_removes_nothing_but_its_own_cuts` e
`generate_names_the_cut_it_could_not_remove`, em `crates/wlbr/tests/cli.rs`, e `a_cut_is_either_written_or_unused`, em
`crates/wlbr/src/generate.rs`. Os três do CLI falham sem o conserto. Uma pasta com o nome de um corte é acusada pelo
`--check`, e o `generate` não a apaga: ele para e diz qual é. Uma lista que troca de nome ou deixa de existir era
[outro defeito](#uma-lista-que-mudava-de-nome-deixava-o-arquivo-antigo).

## O `verify` aprovava uma lista fora das pastas que ele conhece

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `312d129a`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O `verify` respondia "listas ok" com uma pasta nova em `lists/` ou em `vocabulary/`, ou com um `.txt` solto direto numa das
duas, mesmo que a lista tivesse um e-mail e linhas repetidas. O CI ficava verde.

### Causa raiz

As seis pastas conferidas estão escritas uma a uma em `repository.rs`, e o `verify` só abria essas. Ele não olhava o que
havia ao lado delas, e não tinha como dizer que deixou algo de fora.

### Como foi encontrado

Na revisão da mudança que juntou as pastas em `lists/` e `vocabulary/`, e confirmado com uma lista ruim em `lists/api/`.

### Impacto

Nenhum conhecido. O repositório nunca teve outra pasta de listas nem uma lista solta. O caso ia acontecer na primeira
categoria nova, que o [ADR-0020](../adr/0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md) manda
criar em `lists/`.

### Correção

O `verify` lista o que há em `lists/` e em `vocabulary/`. Uma pasta que não está entre as seis e um `.txt` solto viram um
problema, com o caminho e o que fazer. Outro arquivo, como um `README.md`, continua aceito. A recusa vale também para uma
pasta vazia ou que o Git ignora, como a que um editor cria: isentá-la deixaria uma lista escondida nela passar.

### Verificação

`verify_refuses_what_is_outside_the_list_folders` e
`verify_names_the_link_beside_the_list_folders_it_could_not_follow`, em `crates/wlbr/tests/cli.rs`. Os dois falham sem o
conserto. Uma lista numa pasta nova da raiz, fora de `lists/` e de `vocabulary/`, continua sem conferência.

**Lição:** uma lista fixa do que conferir precisa de alguém que diga o que ficou fora dela.

## No Windows, os erros do `combine` misturavam os separadores

- **Data:** 2026-12-26
- **Severidade:** baixa
- **Commit:** `b211b125`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

No Windows, um erro do `combine` ao ler ou gravar uma lista, ou ao criar a pasta dela, mostrava os dois separadores no
mesmo caminho, como em `C:\raiz\lists/content/directories.txt`. O `generate` e o `verify` já convertiam o nome da pasta.

### Causa raiz

O nome de uma lista é escrito com `/`, porque aparece assim na tela, e o `combine` o juntava à raiz sem convertê-lo. Os
outros dois comandos já convertiam o nome das pastas.

### Como foi encontrado

Na revisão da mudança que juntou as pastas em `lists/` e `vocabulary/`.

### Impacto

Só na leitura da mensagem: o Windows abre um caminho com os dois separadores.

### Correção

O `combine` monta cada caminho que abre com `native_path`, a mesma função dos outros comandos. O nome relativo que ele
mostra, como em `escrito lists/combined/directories.txt`, continua com `/`. A raiz sai como foi digitada, nos três
comandos: um `--root C:/raiz` ainda aparece com `/`.

### Verificação

`combine_names_each_source_it_could_not_read`, `combine_names_the_list_or_the_folder_it_could_not_write`,
`combine_check_names_the_list_it_could_not_read` e `combine_check_names_the_list_it_could_not_reach`, em
`crates/wlbr/tests/cli.rs`, comparam o começo da mensagem com o caminho do sistema. Os quatro falham no Windows sem o
conserto. No Linux eles passam dos dois jeitos, porque lá o separador já é `/`.

## O filtro de dados pessoais não reconhecia o CNPJ com letras

- **Data:** 2026-12-26
- **Severidade:** alta
- **Commit:** `c567f12a`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

O `verify` aceitava uma lista com um CNPJ com letras, o `combine` não o tirava das listas de terceiros, e o `target` não
apontava a linha em que ele estava. Na lista do alvo, um CNPJ com poucos números entrava, inteiro ou em pedaços.

Ao revisar o conserto apareceu outro caso, mais antigo: o `verify` e a lista do alvo aceitavam um e-mail cujo nome antes
do `@` tinha quatro ou mais palavras e 32 ou mais caracteres.

### Causa raiz

O filtro procurava só sequências de números. A partir de julho de 2026, as 12 primeiras posições de um CNPJ novo podem
ter letras. O `target` também contava com isso: ele confere um nome por vez, e um documento partido pela barra só saía
da lista porque nenhum pedaço dele tinha letras.

O e-mail passava porque, numa lista escrita à mão, um nome comprido feito de palavras é retirado antes da conferência,
para não ser tomado por um token. O começo do e-mail saía junto, e o resto não parecia mais um.

### Como foi encontrado

Numa revisão do filtro, ao comparar o que ele reconhece com o formato em vigor. A parte do `target` apareceu num teste
escrito para o conserto, e a do e-mail, na revisão dele.

### Impacto

Nenhum conhecido. Nenhuma lista do repositório tem um CNPJ com letras nem um e-mail desses.

### Correção

A conta do dígito verificador vale para os dois formatos, com o valor que a Receita dá a cada letra: o código ASCII
menos 48. O filtro procura as 14 posições em maiúsculas ou minúsculas, todas juntas ou com a barra e o hífen, e no
`target` dois pedaços da URL que juntos formam um CNPJ saem os dois. O documento e o e-mail são procurados no termo
inteiro, antes de um nome comprido ser retirado.

### Verificação

`validates_the_example_of_a_cnpj_with_letters` usa o exemplo do [documento da
Receita](https://www.gov.br/receitafederal/pt-br/centrais-de-conteudo/publicacoes/perguntas-e-respostas/cnpj/cnpj-alfanumerico.pdf),
e `every_valid_cnpj_with_letters_is_detected` confere números gerados ao acaso, em `pii.rs`.
`both_halves_of_a_document_split_by_a_slash_leave`, em `target.rs`, confere a lista do alvo, e
`curated_list_rejects_an_email_with_a_long_name`, o e-mail. Os quatro falham sem o conserto.

O filtro deixa de fora, por escolha, o que acusaria nomes comuns: um CNPJ com letras colado a outra palavra, como em
`cnpj12ABC34501DE35`, e um com a barra e sem o hífen. Com eles, `/produtos/104705` e um código comprido qualquer teriam
uma chance em cem de ser tomados por um CNPJ. Essa chance continua num código solto de 14 posições que termina em dois
números e em `/noticias/2024-02`, uma palavra de oito letras com o ano e o mês. Em 12.000 URLs comuns inventadas, só
esse último caso apareceu, 17 vezes, e nenhum nome saiu da lista por isso.

## Uma diretiva escrita errada mudava a lista em silêncio

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `6135a68c`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Num arquivo de `vocabulary/`, uma diretiva com um erro de digitação, como `#!literal` ou `#! no-plurals`, não valia, e
ninguém ficava sabendo. O `generate` gravava a lista como se ela não existisse: `Corpore.Net` saía como `corpore.net`, e
um nome de marca ganhava plural. O `verify` respondia "listas ok".

### Causa raiz

Uma diretiva só era reconhecida pelo texto exato, e uma linha que começa por `#` é um comentário. O que não era uma das
duas diretivas caía nos comentários, que são ignorados.

### Como foi encontrado

Na revisão da mudança que fez o `verify` conferir a forma de cada termo, ao ler o que ele trata como comentário.

### Impacto

Nenhum conhecido. As sete diretivas do repositório estão certas.

### Correção

O módulo `directives.rs` diz quais diretivas existem. Uma linha que começa por `#!` e não é uma delas é um erro: o
`generate` para antes de gravar, e o `verify` aponta o arquivo e a linha. A mensagem diz quais existem.

### Verificação

`a_misspelled_directive_stops_generate_before_it_writes_and_fails_verify`, em `crates/wlbr/tests/cli.rs`, falha sem o
conserto.

Três enganos continuam sem aviso no `generate`: sem o `!`, como em `#literal`, ou com um espaço antes dele, a linha é um
comentário; sem o `#`, `!literal` vira um termo; e, num arquivo que começa com a marca do UTF-8, a diretiva da primeira
linha também vira. O `verify` só pega o último.

Uma diretiva nova não compila até o `generate` dizer o que ela faz.

**Lição:** quando um texto livre e um comando usam a mesma marca, o que parece comando e não é tem de ser um erro.

## Uma lista que mudava de nome deixava o arquivo antigo

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `cb813f27`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se uma lista gerada mudasse de nome ou deixasse de existir, o arquivo antigo ficaria em `lists/content/` ou em
`lists/parameters/`, sem nunca mais ser atualizado. O `generate --check` e o `verify` aprovavam.

### Causa raiz

O `--check` partia das listas que o `generate` produz e procurava cada uma na pasta. Nada fazia o caminho contrário, da
pasta para as listas.

### Como foi encontrado

Ao registrar a [versão `-top1k` antiga que sobrava](#uma-versão--top1k-antiga-sobrava-quando-a-lista-encolhia): o
conserto dela só olha os cortes que o código conhece.

### Impacto

Nenhum conhecido. Quando as listas passaram a ter nomes em inglês, os arquivos foram movidos no mesmo commit, e nenhum
antigo ficou.

### Correção

O `generate --check` percorre as pastas onde o `generate` grava, com as subpastas, e falha se acha um `.txt` que ele não
gera. A mensagem diz qual é e o que fazer. O `generate` continua apagando só os próprios cortes: um arquivo que ele não
conhece pode ter sido posto ali por engano, com termos que não estão em outro lugar.

### Verificação

`generate_check_refuses_a_list_that_generate_does_not_write` e
`generate_check_says_what_is_outdated_and_what_is_left_over`, em `crates/wlbr/tests/cli.rs`, falham sem o conserto. Um
arquivo com outra extensão não é acusado. Se uma pasta inteira deixa de ser gerada, o `--check` não a percorre mais: quem
a acusa é o `verify`, e só depois que ela sai de `LIST_FOLDERS`. O `combine --check` tinha o
[mesmo defeito](#a-lista-combinada-que-mudava-de-nome-deixava-o-arquivo-antigo).

**Lição:** conferir se o que deveria existir está lá não diz nada sobre o que está lá e não deveria.

## A lista combinada que mudava de nome deixava o arquivo antigo

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `ab3866ab`
- **Versão:** `0.1.0-rc.0`

### O que aconteceu

Se a lista combinada mudasse de nome, o arquivo antigo ficaria em `lists/combined/`, sem nunca mais ser atualizado. O
`combine --check` respondia "lista combinada em sincronia", e o `verify` aprovava.

### Causa raiz

A mesma do [caso anterior](#uma-lista-que-mudava-de-nome-deixava-o-arquivo-antigo): o `--check` procurava na pasta a
lista que o comando produz, e nada olhava o que mais havia ali. O conserto de lá ficou dentro do `generate`.

### Como foi encontrado

Na revisão do conserto do `generate --check`. Foi depois reproduzido.

### Impacto

Nenhum conhecido. A lista combinada só mudou de pasta, junto com o arquivo.

### Correção

A regra que acha a lista que sobrou, e a frase dela, passam para `text_files.rs`, e os dois comandos as usam. O
`combine` também não apaga o arquivo.

### Verificação

`combine_check_refuses_a_list_that_combine_does_not_write`,
`combine_check_says_that_a_renamed_list_is_outdated_and_left_over` e
`combine_check_says_what_is_outdated_before_a_leftover_it_could_not_read`, em `crates/wlbr/tests/cli.rs`, falham sem o
conserto. Um comando novo que grave listas precisa chamar `find_leftovers` no `--check` dele. A skill `add-command` pede,
mas nenhuma conferência obriga.

**Lição:** quando dois comandos têm a mesma promessa, um defeito achado num deles se procura no outro no mesmo dia.

## O exemplo do `feroxbuster` visitava também os links de sair e de excluir

- **Data:** 2026-12-28
- **Severidade:** alta
- **Commit:** `4f0e7c30`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

O `README.md` mandava tirar da lista os nomes de ação antes de rodá-la em produção. O comando do `feroxbuster`, logo
abaixo, não desligava a extração de links: ele visita os endereços que acha nas páginas, e um `/logout` ou um
`/clientes/5/excluir` do HTML entram, mesmo com a lista limpa. Ele também repete a lista em cada pasta achada, até 4
níveis.

### Causa raiz

O exemplo foi escrito como o do `ffuf`, que só pede o que está na lista. Ninguém leu os padrões do `feroxbuster`: a
extração de links e a repetição nas pastas vêm ligadas.

### Como foi encontrado

Na leitura das páginas contra o código, antes de fechar a `0.1.0-rc.2`, no código da versão 2.14.0 do `feroxbuster`.

### Impacto

Quem seguiu o exemplo num sistema em produção pode ter encerrado a própria sessão ou executado uma ação. Não se sabe de
um caso.

### Correção

O comando leva `--no-recursion` e `--dont-extract-links`, e o comentário dele diz por quê.

### Verificação

Contra um servidor local de teste, o comando antigo pediu `/clientes/5/excluir`, que só estava num link da página, e fez
2.023 requisições. O novo não o pediu e fez 1.009. Nada confere um exemplo do `README.md`: ao pôr nele uma ferramenta
nova, leia o que ela faz sem nenhuma opção.

## Os comandos do `README.md` pediam nomes que executam uma ação

- **Data:** 2026-12-29
- **Severidade:** alta
- **Commit:** `f92e8071`
- **Versão:** ainda não lançada

### O que aconteceu

O `README.md` mandava rodar a lista de parâmetros com `?FUZZ=1`, sem dizer que ela tem `excluir`, `editar` e `enviar`. O
comando que tira os nomes de ação deixava `sign-out`, `signout`, `logout_all`, `estornar`, `gerar-boleto`,
`emitir-nota-fiscal` e `finalizar-compra`, e só servia às listas de `lists/content/`.

### Causa raiz

O aviso de produção foi escrito pensando nos caminhos, e o exemplo de parâmetros copiou o valor mais comum das
ferramentas, o `1`, que num sistema é também o número do primeiro registro. O filtro comparava a linha inteira com
`01-actions.txt`, que tem uma grafia de cada nome. As variações são geradas, e as ações de um setor não podem ir para
esse arquivo, porque subiriam na lista principal.

### Como foi encontrado

Ao seguir o `README.md` do começo ao fim, como quem nunca viu o projeto, e ler o que sobrava depois do filtro.

### Impacto

Quem seguiu os exemplos num sistema em produção pode ter apagado um registro, emitido uma cobrança ou encerrado a
própria sessão. O efeito não foi testado em nenhum sistema, e não se sabe de um caso. O exemplo de parâmetros está em
todas as versões publicadas até a `0.1.0-rc.3`, e o filtro, desde a `0.1.0-rc.2`.

### Correção

Um filtro pela raiz do verbo, `lists/actions.grep`, serve a todas as listas, e os exemplos da `-top1k`, dos parâmetros e
da lista do alvo usam o resultado dele. O valor dos parâmetros não é um número.

A primeira versão do filtro conhecia só o infinitivo e a palavra inteira, e a revisão achou `gera_boleto.php`,
`cancelaPedido.php` e `enviarEmail` passando, que são as formas comuns num sistema brasileiro. A segunda cobria a
terceira pessoa, mas deixava `restoreBackup` e `closeOrder`: com o `-i`, o `grep` não vê a maiúscula que separa as
palavras. O filtro passou a cruzar o verbo com o objeto. Cruzar demais também erra: `change` com `log` tirava o
`CHANGELOG.txt`, e `make` com `file`, o `Makefile`.

### Verificação

`crates/wlbr/tests/actions.rs` falha se um nome de ação de `01-actions.txt` ou da lista do teste passar pelo filtro, se
um nome bom sair, ou se o `README.md` mandar parâmetros de uma lista sem filtro. Uma ação com um verbo ou um objeto que
ninguém pôs no filtro ainda passa.

**Lição:** um exemplo é copiado como está. O valor de exemplo de um comando que faz pedidos não pode ser um que exista
no sistema, e um filtro de segurança é testado pelo que ele deixa passar, com as formas que um sistema usa, e não só com
as da nossa lista.
