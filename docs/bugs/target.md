# Bugs: lista do alvo

O `wlbr target`: o que ele lê de um arquivo ou de uma pasta, o que vai para a lista do alvo e o que ele aponta.

O índice, as severidades e o modelo de entrada estão no [README](README.md).

## O `wlbr target` prometia apontar senha e só via a que vem antes do `@`

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `3d9ff868`
- **Versão:** `0.1.0-rc.1`

### O que aconteceu

O aviso dizia "URLs com documento, e-mail, conta ou senha". Uma URL como `https://loja.exemplo/entrar?senha=abc123` não
era contada, e a linha dela não aparecia.

### Causa raiz

A conferência olha o texto da URL atrás de um documento, de uma conta ou de um token, e uma senha não tem forma própria. O
único caso tratado era o de `usuario:senha@`. O nome do parâmetro, que diz o que o valor é, não era consultado.

### Como foi encontrado

Numa leitura de toda a documentação, ao comparar a frase do `README.md` com o código.

### Impacto

Quem confiou no aviso pode ter perdido um achado. A senha não ia para a lista, a não ser o que vem depois de um `&` sem
codificar, um limite que continua.

### Correção

Um parâmetro com nome de senha e com valor aponta a linha, também depois do `#` e numa URL dentro de outro parâmetro. A
primeira versão do conserto só via a palavra separada e deixava passar doze nomes de senha da própria lista de
parâmetros, como `newpassword`: a revisão os achou.

### Verificação

`a_password_in_a_parameter_is_reported_and_its_value_goes_nowhere`, em `crates/wlbr/src/target.rs`, falha sem o conserto.
O teste do comando inteiro confere que a senha não aparece na mensagem.

## O `wlbr target` ignorava uma URL entre aspas ou no meio da linha

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `3d8b1bc2`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

Com a linha `GET,https://app.exemplo.com.br/conta?senha=abc123`, o comando só dizia "1 linhas ignoradas". O nome `conta`
não ia para a lista, e a senha não era apontada. O mesmo valia para o JSON do `httpx` e do `katana` e para uma URL entre
aspas.

### Causa raiz

A leitura procurava uma palavra que fosse a URL, separada por espaço. Para uma tabela não virar nomes, uma vírgula ou
uma aspa antes da primeira barra descartava a linha inteira, com a URL dentro. Um teste fixava esse descarte como certo.

### Como foi encontrado

Numa revisão do `README.md` contra o programa, com URLs inventadas: a página não dizia que uma linha ignorada também
ficava fora da busca de senha.

### Impacto

Quem passou um CSV ou um JSON recebeu uma lista incompleta ou vazia, e pode ter perdido a senha que estava numa URL. O
número de linhas ignoradas aparecia, mas não o que isso significava.

### Correção

A leitura procura toda URL que começa num limite, como uma aspa, uma vírgula ou uma tag, em vez de julgar a linha. O
teste que fixava o descarte passou a exigir a leitura.

### Verificação

`a_url_is_found_anywhere_in_the_line`, em `crates/wlbr/src/target/urls.rs`, e
`target_says_the_line_of_a_password_wherever_the_url_is`, em `crates/wlbr/tests/target.rs`, falham sem o conserto.

## O `wlbr target` punha na lista a senha de uma credencial vazada

- **Data:** 2026-12-27
- **Severidade:** alta
- **Commit:** `b1add336`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

Com a linha `https://loja.exemplo/entrar:maria:Abc123`, o nome `entrar:maria:Abc123` ia para a lista do alvo, e a linha
não era apontada. `https://loja.exemplo:maria:Abc123` contava como linha sem URL.

### Causa raiz

O `:` é aceito num nome, para caminhos como `pedidos:cancelar`, e nada contava quantos havia. A busca de senha só olhava
antes do `@` e o nome dos parâmetros. Com a credencial colada ao site, a URL não abre, porque `maria` não é uma porta.

### Como foi encontrado

Na revisão da leitura de uma pasta inteira, que torna mais comum passar ao comando uma lista de credenciais.

### Impacto

A senha ficava na lista que vai para o `ffuf` e podia chegar aos logs do alvo, e quem testa não era avisado do achado.
Não se sabe de um caso.

### Correção

O endereço é separado do usuário e da senha no texto, antes de a URL ser aberta, e só ele dá nomes. A primeira versão do
conserto procurava a credencial nos pedaços da URL já aberta. Uma senha que começava por `/` ou `?` se partia, passava
sem aviso e ia para a lista. A segunda trocava `%3A` por `:` na linha toda, e um formulário com uma hora deixava de ser
apontado. A revisão achou os dois.

### Verificação

`a_leaked_credential_is_reported_and_only_the_address_gives_names`, em `crates/wlbr/src/target.rs`, e
`target_points_at_every_leaked_credential_of_a_folder`, em `crates/wlbr/tests/target.rs`, falham sem o conserto.

## O `wlbr target` lia o corpo de um formulário como endereço

- **Data:** 2026-12-27
- **Severidade:** alta
- **Commit:** `e86edce2`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

`usuario=ana.silva&senha=Abc123` contava como URL lida, sem nome e sem aviso. `usuario=ana&senha=Abc/xyz` era apontado,
mas punha `xyz`, um pedaço da senha, na lista. Com `]]></request>` no fim, como o Burp grava, a linha contava como sem
URL.

### Causa raiz

Uma linha sem `://` podia ser só um site ou um caminho. Um ponto antes da primeira barra fazia o formulário inteiro ser o
nome do site, onde a busca de senha não olha. Sem o ponto, ele era um caminho, e a barra da senha o partia em dois nomes.

### Como foi encontrado

Ao conferir um teste da correção anterior, que falhou com um valor com ponto e passou sem ele.

### Impacto

Uma senha num formulário salvo podia passar sem aviso, ou ter um pedaço na lista que vai para o `ffuf`. Não se sabe de um
caso.

### Correção

Um texto com dois campos ou mais, unidos por `&`, é lido como parâmetros: os nomes dos campos vão para a lista de
parâmetros, e o valor não vira nome. A primeira versão do conserto aceitava um campo só, e `maria:Abc=123` punha um
pedaço da senha na lista: a revisão achou.

### Verificação

`a_form_gives_its_fields_and_never_a_piece_of_the_password`, em `crates/wlbr/src/target.rs`, e
`target_points_at_the_password_of_a_form_saved_in_a_folder`, em `crates/wlbr/tests/target.rs`, falham sem o conserto.

## O `wlbr target` não apontava um login dentro de um parâmetro, com um IP ou um símbolo junto do `@`

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `e86edce2`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

`https://loja.exemplo/ir?u=https://ana:Abc123@10.0.0.5/` contava como URL lida, sem aviso de senha. O mesmo valia para
uma senha que acaba num símbolo como `!`, `$` ou `*`, como em `ana:Abc123!@outra.exemplo`. Com
`ana:Abc123@outra.exemplo`, o aviso saía.

### Causa raiz

O login só era lido na URL de fora. Na de dentro, que é o valor de um parâmetro, só olhavam o `@` a busca de uma conta,
com uma letra ou um número antes e uma letra depois, e a de um e-mail, que aceita também `.`, `_`, `%`, `+` e `-` antes
e pede um domínio. Um IP ou outro símbolo não cabia em nenhuma das duas.

### Como foi encontrado

O registro não diz. O conserto entrou junto com o da leitura de formulários, em que um campo pode ter um endereço.

### Impacto

A senha de um endereço dentro de outro passava sem aviso, na `0.1.0-rc.0` e na `0.1.0-rc.1`. Ela não ia para a lista.
Não se sabe de um caso.

### Correção

Um `://usuario:senha@` dentro de um parâmetro aponta a linha, seja qual for o site ou o IP depois do `@`.

### Verificação

`a_login_inside_a_parameter_is_reported_whatever_the_host`, em `crates/wlbr/src/target.rs`, falha sem o conserto. Em
2026-12-28, seis endereços inventados dentro de um parâmetro foram passados à `0.1.0-rc.1`, que apontou um, e ao
programa atual, que apontou os seis.

## O `wlbr target` tomava por vazia a senha que começa por um símbolo codificado

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `d0872bc9`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

`https://loja.exemplo/entrar?senha=%23Abc123` contava como URL lida, sem aviso de senha. O mesmo acontecia com `%26` e
`%3B` no começo do valor.

### Causa raiz

A busca decodificava o texto inteiro antes de separar os parâmetros. O `%23` virava `#`, que encerra o valor, e a senha
parecia vazia.

### Como foi encontrado

Na revisão da leitura de formulários, com um valor inventado.

### Impacto

Uma senha que começa por `#`, `&` ou `;` passava sem aviso. O valor não ia para a lista.

### Correção

A busca decodifica o nome do campo e olha o valor como veio, sem decodificar. A primeira versão do conserto guardava os
separadores codificados dentro do nome, e `usuario%3Dana%3Bpass%3DAbc123` deixava de ser apontado: a revisão achou.

### Verificação

`a_password_that_starts_with_an_encoded_symbol_is_reported`, em `crates/wlbr/src/target.rs`, falha sem o conserto.
`a_password_after_an_encoded_separator_is_reported` guarda o que já funcionava.

## O `wlbr target` não apontava a senha de um `.env` e punha um pedaço dela na lista

- **Data:** 2026-12-27
- **Severidade:** alta
- **Commit:** `61ff1c97`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

Num arquivo, `DB_PASSWORD=Abc.123` e `DB_PASSWORD="Abc123"` não eram apontadas, e `DB_PASSWORD=Abc/xyz` punha `xyz` na
lista. Numa pasta, nem `DB_PASSWORD=Abc123` era apontada. A senha de `DATABASE_URL=mysql://root:Abc123@127.0.0.1/loja`
também passava sem aviso.

### Causa raiz

Uma linha `NOME=valor` não era um formato conhecido. Ela era lida como o nome de um site, se tinha um ponto, ou como um
caminho, que a barra do valor partia em nomes. Com aspas ou com o nome antes do endereço, a URL não abria.

### Como foi encontrado

Na revisão da leitura de formulários, com linhas inventadas.

### Impacto

Uma senha achada num arquivo de configuração podia passar sem aviso, ou ter um pedaço na lista que vai para o `ffuf`. Não
se sabe de um caso.

### Correção

Uma linha que é só `NOME=valor` é reconhecida antes de se procurar um endereço. A partir daí só o valor é lido: ele
passa pela mesma busca de senha e de dado pessoal de uma URL, e só um endereço dá nomes. A primeira versão do conserto
voltava a ler a linha inteira, e `PASSWORD_RESET_URL=https://loja.exemplo/conta/recuperar` era tomada por senha e perdia
os nomes: a revisão achou.

### Verificação

`a_setting_with_a_password_is_reported_and_its_value_goes_nowhere`, em `crates/wlbr/src/target.rs`, e
`target_points_at_the_passwords_of_an_env_file_in_a_folder`, em `crates/wlbr/tests/target.rs`, falham sem o conserto.

## O `wlbr target` não lia a URL depois de um `:` e punha o nome do arquivo na lista

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `786bebe5`
- **Versão:** `0.1.0-rc.2`

### O que aconteceu

`INFO:root:https://loja.exemplo/painel` contava como URL lida, sem nenhum nome. A saída do `grep -r`, como
`recon/urls.txt:https://loja.exemplo/painel`, punha `recon` e `urls.txt` na lista e era apontada como se tivesse senha. A
senha de `maria:Abc123:https://loja.exemplo/entrar` passava sem aviso.

### Causa raiz

A leitura só aceitava uma URL depois de um espaço, de uma aspa ou de outro sinal de abertura, e o `:` não estava entre eles.
A linha inteira era então lida como um endereço só, com o texto da frente como esquema ou como caminho.

### Como foi encontrado

Na revisão da credencial vazada, com a ordem trocada. O caso do `grep` apareceu ao testar outros textos antes do `:`.

### Impacto

Quem passou um log ou a saída do `grep` recebeu uma lista sem os nomes da URL, ou com os nomes dos próprios arquivos.

### Correção

O `:` passa a contar como começo, menos depois de um `?`. O texto antes dele não dá nomes, e é apontado se for
`usuário:senha`. O `arquivo:linha:` do `grep` sai antes da leitura. A primeira versão do conserto tomava
`maria@loja.exemplo:12345` por um arquivo com o número da linha, sem aviso: a revisão achou.

### Verificação

`a_url_after_a_colon_is_read_and_what_comes_before_gives_no_name` e
`a_leaked_credential_before_the_address_is_reported`, em `crates/wlbr/src/target.rs`, falham sem o conserto. O login ao
lado de outra URL, que também passava sem aviso, está em `a_login_is_reported_beside_another_url`.

## O `wlbr target` perdia uma URL, um CPF ou um caminho sem dizer

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `adc09454`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

A URL e a senha de `http.url=https://loja.exemplo/painel?senha=Abc123`, no meio de uma linha, passavam sem nome e sem
aviso. Um CPF com pontos sozinho na linha não era apontado: num arquivo passado direto, contava como URL lida, e numa
pasta, como linha sem URL. De um `robots.txt`, `Disallow:/painel` se perdia com o `--host`, porque virava o endereço de
um site chamado `disallow`, e numa pasta, em que uma palavra sozinha só é lida com a `/` na frente. Uma regra com
comentário era ignorada sempre.

### Causa raiz

Cada leitura só conhecia a forma mais comum. O nome antes do `=` aceitava letras, números e `_`, com um espaço antes. Um
texto com ponto antes da primeira barra era sempre um site, e a busca de documento só olha o que vem depois do site. O
caminho de um `Disallow` só era achado como a última palavra de uma linha com mais de uma.

### Como foi encontrado

Na leitura do `README.md` contra o programa, antes de fechar a `0.1.0-rc.2`: cada frase foi conferida com linhas
inventadas.

### Impacto

Nomes que faltavam na lista, e uma senha ou um CPF sem aviso. Não se sabe de um caso. A `0.1.0-rc.2` saiu com o defeito, e
o `README.md` dela o descreve.

### Correção

Uma segunda leitura, num arquivo próprio, procura a URL depois de qualquer nome com `=`, menos dentro de outro endereço.
O documento sozinho na linha e a regra do `robots.txt` também têm uma leitura própria. As duas primeiras versões do
conserto mudavam a leitura que já existia, e a revisão as recusou:
`url=https://loja.exemplo/busca?q=d'agua&senha=Abc123` deixava de ser apontada. A terceira só acrescentava, mas relia o
resto da linha a cada URL e levava minutos numa linha de 200 KB sem espaço. Na versão final, a leitura antiga não muda,
e a nova não relê a linha a cada URL.

### Verificação

`a_url_is_found_after_any_name_and_an_equal_sign` e `a_robots_rule_gives_its_path`, em `crates/wlbr/src/target/urls.rs`,
`each_character_of_a_long_word_is_read_once`, em `target/values.rs`,
`a_document_alone_in_the_line_is_reported_and_gives_no_name`, em `crates/wlbr/src/target.rs`, e
`target_reads_a_log_a_robots_file_and_a_document_in_a_folder`, em `crates/wlbr/tests/target.rs`, falham sem o conserto.

## O `wlbr target` ainda punha um pedaço de senha na lista

- **Data:** 2026-12-28
- **Severidade:** alta
- **Commit:** `90ba5655`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

`DB_PASSWORD=Abc/xyz;` era apontada, mas `xyz` ia para a lista. De `https://loja.exemplo/entrar:LOJA/maria:Abc123`, a
senha ia inteira, sem aviso. Um pedaço dela ia também de uma credencial separada por `;` ou `|`, do campo de senha de um
`multipart/form-data` e de `API_KEY=/abc/xyz`, sem aviso, e da saída do `grep` num arquivo como `.env.production`, com
aviso.

### Causa raiz

A leitura tenta entender a linha, e o que ela não reconhece vira um caminho. Cada conserto anterior ensinava um formato, e
o seguinte continuava passando. Nada olhava a linha depois, para perguntar se um nome veio de um trecho com cara de
segredo.

### Como foi encontrado

Na leitura do `README.md` contra o programa, antes de fechar a `0.1.0-rc.2`. A medição para o conserto achou outras
formas do mesmo problema, como `+DB_PASSWORD=Abc/xyz`, do `git diff`, `DB_PASSWORD+=Abc/xyz` e
`loja.exemplo;maria;Abc/xyz`.

### Impacto

O `ffuf` pede cada nome da lista ao alvo, então a senha podia parar nos logs dele. Não se sabe de um caso.

### Correção

Uma trava depois da leitura. Ela acha o trecho com cara de segredo, troca as letras e os números por zeros, lê a linha de
novo e só deixa na lista o nome que aparece nas duas leituras. Foram recusados um leitor para cada formato antes da
leitura, porque ele podia criar um vazamento novo, e um arquivo à parte com os nomes em dúvida, porque gravaria a senha.

### Verificação

`a_piece_of_a_password_never_reaches_the_list`, `what_looks_like_a_credential_leaves_the_list_and_is_reported_apart`,
`the_value_of_a_key_leaves_the_list_and_is_reported_as_a_token`, `the_password_of_a_multipart_form_leaves_the_list` e
`a_secret_never_reaches_the_list`, em `crates/wlbr/src/target.rs`, falham sem o conserto. As formas conhecidas que ainda
passam estão no `README.md`.

## O `wlbr target` punha pedaços de uma chave privada na lista

- **Data:** 2026-12-28
- **Severidade:** alta
- **Commit:** `ddfcb799`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

De um `id_rsa` passado direto, iam para a lista os pedaços da chave entre uma `/` e outra, menos os compridos, que já
eram tomados por token. Numa pasta, só os de uma linha que começasse por `/`: de 2.400 chaves inventadas, de oito
formas, 22% puseram um pedaço na lista, e um terço dessas não tinha nenhum aviso. Nas outras, o aviso era o de token.

### Causa raiz

O corpo de uma chave é base64, que usa a `/`. Cada linha era lida sozinha, sem saber que estava dentro de um bloco
`-----BEGIN ... -----END`, e a forma dela é a de um caminho.

### Como foi encontrado

Na medição do conserto anterior, o do pedaço de senha.

### Impacto

O `ffuf` pede cada nome da lista ao alvo, então pedaços da chave podiam parar nos logs dele. Não se sabe de um caso.

### Correção

`target/pem.rs` acha as linhas de uma chave antes da leitura, e elas não dão nome. A linha em que uma chave privada
começa é apontada.

Três versões foram recusadas na revisão. A primeira reconhecia o começo da linha: não via a saída do `grep -r -A5`, sem
o número da linha, e a chave ia para a lista. A segunda confiava nas marcas: tirava os nomes que estivessem entre um
`-----BEGIN` e um `-----END` só citados, e uma senha logo abaixo de um certificado cortado perdia o aviso. A terceira
olhava se a linha tinha um trecho que parecia base64, e um log com tokens depois de uma marca citada perdia os nomes. A
que ficou exige também que as letras em volta do trecho sejam as da linha do `-----BEGIN`, e toda linha continua a
passar pela busca de senha.

### Verificação

`a_piece_of_a_private_key_never_reaches_the_list` e `a_private_key_in_one_line_is_reported`, em
`crates/wlbr/src/target.rs`, falham sem o conserto. `a_list_of_paths_after_a_quoted_mark_is_read`,
`a_line_with_a_token_after_a_quoted_mark_is_read`, `a_password_below_a_cut_key_is_still_reported` e os testes de
`target/pem.rs` guardam os casos em que as versões recusadas erravam. As formas conhecidas que ainda passam estão no
`README.md`.

## O `wlbr target` não reconhecia a chave do PuTTY nem uma chave sem o começo

- **Data:** 2026-12-28
- **Severidade:** alta
- **Commit:** `eeb04a68`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

Com o arquivo passado direto, 201 de 300 `.ppk` inventados e 290 de 300 trechos sem o `-----BEGIN`, como o de um
`tail id_rsa`, puseram pedaços da chave na lista. Numa pasta, 16 e 29, e em 272 e 267 dos 300 não havia nenhum aviso.

### Causa raiz

O conserto anterior procurava as linhas de uma chave a partir do `-----BEGIN`. Um `.ppk` não tem essa marca: ele diz
quantas linhas vêm depois, em `Private-Lines: 14`. E um arquivo cortado pode ter só o fim da chave, ou só o meio.

### Como foi encontrado

Na medição do conserto da chave privada. As duas formas ficaram escritas como limite, com uma issue própria.

### Impacto

O mesmo da chave com o `-----BEGIN`: o `ffuf` pediria os pedaços ao alvo. Não se sabe de um caso.

### Correção

Num `.ppk`, saem as linhas que ele próprio conta. Com só o `-----END`, as linhas são procuradas de trás para a frente.
Sem marca nenhuma, sai a linha só de base64 com 60 sinais ou mais, com as vizinhas da mesma largura. A linha do
`Private-Lines` e a do `-----END` sozinho são apontadas.

Três versões foram recusadas na revisão. Na primeira, um `-----END` só citado tirava os nomes de todas as linhas de
cima, porque uma linha sem base64 contava como vizinha de largura zero, e uma lista de rotas prendia o programa num laço
sem fim. Nas outras duas, o tempo crescia com o quadrado do tamanho: num arquivo com muitos `-----END` e numa linha só
com muitos `Private-Lines`.

### Verificação

`a_piece_of_a_putty_key_never_reaches_the_list`, `the_end_of_a_private_key_without_its_start_is_reported` e
`a_line_of_base64_without_any_mark_gives_no_names`, em `crates/wlbr/src/target.rs`, falham sem o conserto.
`an_end_that_is_only_quoted_hides_nothing`, no mesmo arquivo, `a_line_without_marks_is_found_once`, em `target/pem.rs`,
e `target_reads_many_ends_of_a_key_in_little_time`, em `crates/wlbr/tests/target.rs`, guardam os erros das versões
recusadas. O formato do `.ppk` foi conferido no [manual do
PuTTY](https://the.earth.li/~sgtatham/putty/latest/htmldoc/AppendixC.html), e as chaves do teste são inventadas: nenhuma
saiu do `puttygen`.

## O `wlbr target` deixava passar a senha com parêntese, chave, `<`, `>` ou aspas

- **Data:** 2026-12-29
- **Severidade:** alta
- **Commit:** `288ccab2`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

`https://ana:Abc)123@loja.exemplo/conta`, sozinho na linha, não era apontado, e `conta` não ia para a lista. O mesmo valia
para `}`, `<`, `>` e `"` na senha.

### Causa raiz

Duas mudanças da `0.1.0-rc.2`. A leitura passou a procurar a URL no meio da linha e a encerrá-la num desses sinais, e o
que sobrava do endereço não tinha `@`. A busca de `://usuário:senha@` na linha inteira, que cobriria o resto, deixou os
mesmos sinais de fora, para não tomar por senha um JSON ou um CSS com um `@` adiante. Nenhum teste tinha uma senha com
eles.

### Como foi encontrado

Na revisão do registro de bugs, ao passar senhas inventadas com vários sinais à `0.1.0-rc.1` e ao programa atual.

### Impacto

De 1.200 logins inventados com um ou dois sinais na senha, sozinhos na linha, a `0.1.0-rc.1` apontava todos, e a
`0.1.0-rc.2` aponta 875. Em poucos casos, um pedaço da senha também ia para a lista. Não se sabe de um caso real.

### Correção

Uma busca a mais aceita os sinais na senha. Ela se apoia no que cabe num endereço: depois de `://nome:` só vem uma porta,
e um texto que não é número é senha. A leitura da URL não mudou, e o endereço com uma senha dessas pode não dar nomes.

Três versões foram recusadas na revisão. A primeira atravessava os parâmetros de uma query até um `@` qualquer. De
`?volta=https%3A%2F%2Floja.exemplo%3A8443%2Fconta&filtro[nome]=ana&perfil=%40loja`, ela tirava `filtro[nome]` e `perfil`
da lista e apontava a linha. Também parava num `%40` no meio da senha. A segunda fazia o mesmo com um site interno e um
apóstrofo, como em `http://loja:8080/busca?q=1'&perfil=@ana`. A terceira aceitava um e-mail como usuário e tomava por
login o endereço de um repositório Git, como `ssh://git@loja.exemplo:grupo/projeto.git`: isso saiu, e ficou como limite.

### Verificação

`a_login_is_reported_whatever_the_signs_in_it`, em `crates/wlbr/src/target.rs`, passa 17 sinais, em quatro lugares da
senha e três formas de endereço, e falha sem o conserto. `a_piece_of_a_password_with_a_sign_never_reaches_the_list`
também falha. `an_address_beside_an_at_sign_keeps_its_names`, no mesmo arquivo, e
`a_port_or_a_placeholder_is_not_a_password`, em `target/logins.rs`, guardam o que não pode ser apontado. As formas
conhecidas que ainda passam estão no `README.md`.

**Lição:** quando uma leitura passa a cortar o texto, compare com a versão anterior o que ela aponta, com cada sinal que
encerra o corte. E uma medição só vale pelas formas que o gerador dela tem: a primeira versão passou em 40 mil linhas,
nenhuma com um endereço dentro de uma query, e a segunda, em 60 mil, nenhuma com um apóstrofo.

## O `wlbr target` perdia os nomes de um site interno com porta

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `2d4b358f`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

`http://intranet:8080/busca?q=abc&email=ana@loja.exemplo` não dava nome nenhum. De um caminho com `@`, como
`http://intranet:8080/npm/@app/ui`, sumia o que vem antes do `@`. De uma query com um endereço dentro, como
`?repo=ssh://gitlab.loja.exemplo:grupo/app.git&filtro=x&autor=ana@loja.exemplo`, só ficava `repo`. Um endereço IPv6
também perdia os nomes.

### Causa raiz

A trava contra o pedaço de senha procura `://usuário:senha@`. Ela só tomava o que vem depois do `:` por porta e caminho
com duas condições juntas: o nome antes dele tinha um ponto, era um IP ou era `localhost`, e o texto até a primeira `/`
era vazio ou um número. Um site interno não tem ponto, e no endereço do Git, `grupo` não é um número. Nos dois, o `@` de
um e-mail na query fechava a forma. A trava foi medida em código de bibliotecas públicas e em sites com ponto, e nenhuma
medição tinha um site interno.

### Como foi encontrado

Na revisão do conserto da senha com parêntese, ao comparar as linhas de um site interno com a `0.1.0-rc.2`.

### Impacto

De 30 mil linhas de reconhecimento inventadas, quase metade com um site interno, 4.017 perdiam nomes em relação à
`0.1.0-rc.2`. O defeito entrou na `main` em 2026-12-28, e nenhuma versão saiu com ele.

### Correção

Num endereço `http`, `https`, `ws` ou `wss`, um número de 80 a 65535 seguido de `/`, `?`, `#` ou `&` é a porta. Nos
outros, como `mysql://`, só é se há um parâmetro, como em `?user=` ou `&filtro=`. Depois de um nome com ponto, um texto
com `&nome=` é uma query. E o usuário não tem mais `[`, que abre um IPv6, nem `&`. A senha que tem uma dessas formas
volta a deixar um pedaço na lista, e o `README.md` diz isso.

### Verificação

`an_internal_site_with_a_port_keeps_its_names` e `an_address_inside_a_query_keeps_the_other_parameters`, em
`crates/wlbr/src/target.rs`, falham sem o conserto. Em 60 mil linhas inventadas, também com um endereço dentro da query,
nenhum nome da `0.1.0-rc.2` se perde. De 80 mil senhas inventadas com `/` ou `?`, 63 deixam um pedaço na lista, contra
57 antes do conserto.

**Lição:** compare uma mudança na leitura com a última versão publicada, e não só com a `main`. A regra está em
[testes](../contributing/testing.md).

## O `wlbr target` não apontava a senha com `+` num `.env` ou num parâmetro

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `74894e4e`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

`DATABASE_URL=postgres://ana:Abc+123@10.0.0.5:5432/loja` e `?u=postgres://root:Abc+123@10.0.0.5/conta` passavam sem aviso.
Sem o `+`, as duas eram apontadas. Com um domínio depois do `@` e uma letra ou um número antes dele, também.

### Causa raiz

A busca de dado pessoal troca o `+` por espaço, porque num parâmetro ele vale um espaço, e procurava o login no texto já
trocado. A expressão do login não aceita espaço na senha. O aviso só saía quando o resto tinha a forma do começo de um
e-mail, com uma letra ou um número antes do `@` e uma letra depois.

### Como foi encontrado

Na revisão do conserto da senha com parêntese, ao olhar os logins inventados que continuavam sem aviso.

### Impacto

De 14.900 logins inventados com um `+`, num `.env`, num YAML, num formulário ou num parâmetro, 5.179 passavam sem aviso.
A senha não ia para a lista. A `0.1.0-rc.2` tem o defeito nos quatro. A `0.1.0-rc.1` não apontava ali um login com um IP
depois do `@`, com ou sem o `+`. Não se sabe de um caso real.

### Correção

O login é procurado também no texto como ele está escrito. Um número que pode ser a porta continua a ser a porta, e um
texto com `&nome=`, uma query. A primeira versão do conserto não olhava o `&` e apontava um link de compartilhar, como
`?url=http://loja:8080&text=Veja+isso+de+@bia`: a revisão achou.

### Verificação

`a_login_with_a_plus_is_reported_inside_a_value`, em `crates/wlbr/src/target.rs`, falha sem o conserto.
`a_plus_that_is_a_space_is_not_a_login`, no mesmo arquivo, guarda as buscas e os links comuns. Dos mesmos 14.900 logins,
7 ficam sem aviso.

## O `wlbr target` perdia os nomes depois de uma senha vazia ou com aspa

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `3199c00a`
- **Versão:** `0.1.0-rc.3`

### O que aconteceu

De `curl -d 'usuario=ana&senha=' https://loja.exemplo/entrar/cliente`, nenhum nome saía. De
`?usuario=admin&senha='&entrar=1&perfil=2`, sumiam `entrar` e `perfil`. O mesmo acontecia num log com a senha vazia,
como `user=ana password= referer=https://loja.exemplo/area`, num CSV com uma coluna entre aspas, em código sem espaço,
como `$senha=$_POST['senha'];header("Location:https://loja.exemplo/area");`, e em `-PWD=/var/www/loja`, de um
`git diff`.

### Causa raiz

A trava contra o pedaço de senha apaga o valor de um campo de senha. Ela tomava toda aspa depois do `=` pelo começo de um
texto e apagava até a próxima aspa igual ou, sem outra, até o fim da linha. Uma aspa ali também pode fechar o texto em
volta ou ser uma sonda de injeção. E, com a senha vazia, o espaço depois do `=` fazia do campo seguinte o valor dela.

### Como foi encontrado

Na última conferência antes de publicar a `0.1.0-rc.3`, ao comparar uma pasta de reconhecimento inventada com a
`0.1.0-rc.2`. As medições anteriores já comparavam com ela, mas nenhuma linha tinha um campo de senha vazio nem um com
aspa.

### Impacto

De 10.800 linhas inventadas com a senha vazia, uma aspa ou uma sonda, em 45 formas, 5.526 perdiam um nome. A linha era
apontada, sem dizer que um nome saiu. O defeito entrou na `main` em 2026-12-28, com o conserto do pedaço de senha, e
nenhuma versão saiu com ele.

### Correção

O valor entre aspas acaba na próxima aspa igual, mas nunca passa de uma URL nem de uma requisição, como `POST /area`. Num
parâmetro, a aspa seguida de outro `&nome=` é de uma sonda, a não ser que o texto comece por letra ou número e feche no
fim do parâmetro.

Foram recusadas duas versões que devolviam um pedaço de senha à lista. A primeira encerrava toda senha no primeiro
`&nome=`. A segunda contava as aspas da linha para saber se uma estava aberta: a senha dentro de um JSON, como em
`"DB_PASSWORD=\"Abc /xyz\""`, vazava sem aviso. O custo da que ficou é a senha entre aspas num parâmetro que tem um
`&nome=` no meio e se parece com uma sonda, como `?senha='!Abc&xyz=1'`. O `README.md` já dizia que o valor de um parâmetro
com um `&` pode ir para a lista.

### Verificação

`an_empty_password_keeps_the_names_after_it` e `a_quote_sent_as_a_password_keeps_the_next_parameters`, em
`crates/wlbr/src/target.rs`, falham sem o conserto, e `a_password_in_quotes_never_reaches_the_list` falha com a segunda
versão recusada. De 21.600 linhas das 45 formas, 14 perdem um nome, todas parecidas com `senha='abc&perfil=1'`, que é
também a forma de uma senha entre aspas. De 240 mil senhas inventadas, em 40 formas, uma deixa um pedaço que não deixava
antes, e ela é igual a uma sonda.

**Lição:** uma comparação só vê as formas que estão nas linhas. Ponha nelas o campo de senha: vazio, com aspa, com uma
sonda de injeção e dentro de um JSON. A regra está em [testes](../contributing/testing.md).

## O `wlbr target` apontava uma query comum como senha

- **Data:** 2026-12-29
- **Severidade:** baixa
- **Commit:** `7af31e67`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

`https://loja.exemplo/ir?volta=http://intranet:8080&q=@bia` era apontado como senha, e não tem nenhuma. Também eram uma hora
na query, como `&hora=10:30&autor=@bia`, um link de fonte, com `&family=Inter:wght@400`, o `&scope=read:org+user:email` de
um login com OAuth e um JavaScript com uma URL entre aspas e um e-mail depois.

### Causa raiz

Duas buscas liam além do endereço. A de `://usuário:senha@` aceitava `&` no usuário e na senha, e tomava o resto da query
por um dos dois. A que olha a URL depois de um `=` a levava até o próximo espaço, com os outros parâmetros e com o que vem
depois da aspa que a fecha.

### Como foi encontrado

Na revisão do conserto da senha com `+`, e depois ao comparar 30 mil linhas inventadas com a versão publicada, antes de
fechar a `0.1.0-rc.3`.

### Impacto

De 8 mil linhas inventadas sem senha, em oito formas, 5.742 eram apontadas. Nenhum nome se perdia. A busca do login é assim
desde a `0.1.0-rc.2`, e a da URL depois de um `=` entrou na `0.1.0-rc.3`.

### Correção

Num endereço que já está dentro de uma query, o que tem `&nome=` antes do `:`, ou depois de um número que pode ser a
porta, é o resto dela. Numa URL depois de um `=`, a credencial é procurada só até o primeiro `&nome=`, e, depois da aspa
simples que a fecha, só um campo com nome de senha é procurado. O custo são formas de senha iguais a uma linha comum: a
que, num parâmetro, começa por um número de porta seguido de `&nome=`, como em `?u=mysql://ana:8080&b=1@10.0.0.5`,
depois de um parâmetro com uma URL, `&renew=true:ana:Abc123` e `&proxy=ana:Abc123@10.0.0.5:3128`, e, colado depois da
aspa, o que não tem nome de senha, como em `'--url=https://loja.exemplo/a','--proxy=ana:Abc123@10.0.0.5:3128'`. O
`README.md` diz isso. Foi recusada uma versão que cortava na aspa também a busca do campo com nome de senha: num log,
`http.url=https://loja.exemplo/a,senha='Abc123'` ficava sem aviso.

### Verificação

`a_site_and_the_rest_of_a_query_are_not_a_login`, em `crates/wlbr/src/target.rs`, falha sem o conserto e guarda também
os logins que continuam apontados. Das mesmas 8 mil linhas, nenhuma é apontada. De 120 mil logins inventados com `://`,
284 deixam de ser, todos na forma do custo. De 32 mil senhas num campo com nome, em quatro formas com aspas, nenhuma
deixa.

## O `wlbr target` punha na lista a senha de uma credencial com CPF

- **Data:** 2026-12-29
- **Severidade:** alta
- **Commit:** `7d7f5e4b`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `loja.exemplo/login.php:52998224725:Abc123`, `Abc123` ia para a lista, sem aviso. Acontecia com qualquer usuário que
é um número, num endereço sem o `https://` que acaba numa extensão que o programa conhece, como `.php`, `.html` e `.js`.
Com outra extensão, como `.aspx`, e um número de até cinco dígitos, a linha não era apontada, e ia só o pedaço da senha
depois de uma `/`. O mesmo defeito estava no número da coluna: de `recon/vazamento.txt:12:52998224725:Abc123`, a senha
também ia.

### Causa raiz

O programa tira o `arquivo:linha:` da saída do `grep -rn`, para ler a linha como se estivesse no arquivo. Ele aceitava
qualquer número como o da linha, e não olhava se o começo era um site. O que sobrava, a senha sozinha, era lido como um
caminho. A busca de credencial tinha a mesma folga, para um número de até cinco dígitos.

### Como foi encontrado

Ao preparar a #174, que acrescenta extensões à leitura do `grep`: antes de aumentar a lista, foi testado o que mais tem a
forma de `arquivo:linha:`.

### Impacto

De 12.600 credenciais inventadas com um CPF, um telefone ou uma matrícula de seis dígitos, 7.669 deixavam a senha ou um
pedaço dela na lista, quase sempre sem aviso. O defeito está na `0.1.0-rc.2` e na `0.1.0-rc.3`. Não se sabe de um caso
real.

### Correção

A leitura não mudou. A trava do pedaço de senha, que roda depois dela, passa a procurar a senha de um usuário que é um
número, pelo tamanho dele, pela forma do endereço e pela da palavra. Ela só tira nome e só acrescenta aviso. O que ainda vaza e
o custo na saída do `grep` estão no `README.md`.

Foram recusadas quatro versões que mudavam a leitura do `arquivo:linha:`. Cada uma consertava o caso da issue e calava o aviso
de outra linha, como a de uma credencial depois da coluna, a de um formulário num JavaScript minificado e a de
`arquivo:linha:CPF:123456`.

### Verificação

`the_password_of_a_numeric_user_never_reaches_the_list` e `a_lone_word_that_can_be_a_password_leaves_and_is_reported_apart`,
em `crates/wlbr/src/target.rs`, falham sem o conserto. `what_was_read_after_a_number_is_still_read` guarda as linhas que as
versões recusadas calavam. Das mesmas 12.600 credenciais, nenhuma deixa um pedaço.

**Lição:** quando um conserto na leitura é recusado duas vezes por calar outra linha, ele está no lugar errado: a trava, que só
acrescenta, não tem como calar nada. E um prefixo que o programa tira tem de ser testado também com o que só tem a mesma forma.
Os testes tinham `arquivo:linha:` e `endereço:usuário:senha`, e nenhum juntava os dois: um endereço sem o `https://` e um
usuário que é um número.

## Três formas de credencial ainda deixavam a senha na lista

- **Data:** 2026-12-29
- **Severidade:** alta
- **Commit:** `8fefe3fd`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `maria:https://loja.exemplo/entrar:Abc1/xyz`, `entrar:Abc1` e `xyz` iam para a lista, sem aviso. Acontecia também com
qualquer senha em `web/dump.sql:maria:https://loja.exemplo/entrar:Abc123`, e com um usuário escrito com sinais. Com uma
`/` no usuário, como em `11.222.333/0001-81`, ia qualquer senha se ele vinha antes do endereço. Depois do endereço, ia a
que tem uma `/` ou um `?`.

### Causa raiz

A leitura procura a senha para tirá-la, e desiste diante de um sinal que não espera. `read_after_a_colon` só aceitava a
senha sem uma `/`, para não perder uma rota como `pedidos:cancelar/1a`. `ends_with_a_user` não aceitava um `:` antes do
usuário, e o do nome do arquivo está ali quando o `grep` roda sem o `-n`. E `length_of_a_user` acabava na `/` ou no
parêntese do próprio usuário. Nos três casos a leitura desistia sem avisar, e o resto era lido como um caminho.

### Como foi encontrado

Ao escrever os limites do conserto da credencial com CPF, foram cruzados usuários, endereços, tipos de senha e começos
de linha. O cruzamento mostrou formas que vazavam com qualquer usuário, e não só com um número.

### Impacto

De 12 mil credenciais inventadas nessas formas, 6.069 deixavam a senha ou um pedaço dela na lista, 5.510 delas sem
aviso. A primeira forma está na `0.1.0-rc.2` e na `0.1.0-rc.3`, e as outras duas, em todas as versões publicadas até a
`0.1.0-rc.3`. Não se sabe de um caso real.

### Correção

A leitura não mudou. A trava que roda depois dela, em `leading_users.rs` e `signed_users.rs`, tira tudo o que vem depois
de `usuario:https://endereço:`, menos o que começa como uma rota, e a senha de um usuário escrito com sinais, antes ou
depois do endereço.

A primeira versão do conserto foi recusada: a trava reconhecia o usuário com as mesmas funções da leitura, e desistia
nos mesmos lugares. `Abc.1/xyz`, `12:maria:` e `LOJA/maria:` ainda vazavam. Ela também chegou a calar o aviso de
`;12.345-maria;Abc1/xyz`. A segunda apontava como senha toda linha de um log com milésimos, como `10:20:30.123:INFO`,
porque não pedia um endereço antes do número. A terceira ainda fazia isso com a hora de fuso negativo, como
`10:20:30.123-03:00`, e perdia as colunas de `12:https://loja.exemplo/a,10.0.0.5:8080,/conta`.

### Verificação

`the_password_of_a_user_before_the_address_never_reaches_the_list` e
`the_password_of_a_user_written_with_signs_never_reaches_the_list`, em `crates/wlbr/src/target.rs`, falham sem o
conserto. `a_text_before_an_address_with_a_colon_is_still_read` guarda as linhas comuns com a mesma forma, e um JSON e
um CSV em que o conserto chegou a engolir a URL seguinte. `a_number_with_signs_in_a_log_is_not_a_user` guarda as linhas
de log.

**Lição:** uma trava não pergunta se aquilo é uma senha, e sim se é uma rota: na dúvida, tira e avisa. A conta que media
o conserto só punha um sinal no fim da senha, e dava zero com `Abc.1/xyz` vazando: uma medição só vale para as formas
que ela tem, e um sorteio, só depois de pegar um defeito conhecido. E procurar de cada ponto até o fim da linha pode
levar segundos: as duas primeiras versões levavam mais de nove, uma com cinco mil credenciais numa linha só e a outra
com um texto em hexadecimal, e agora as duas linhas levam menos de um décimo.

## O `wlbr target` punha na lista a senha que vem depois de um `:` no caminho

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `5e79ffff`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `https://loja.exemplo/entrar::Abc123`, com o usuário em branco, a senha ia inteira para a lista, sem aviso. Também em
`https://loja.exemplo/entrar/maria:Abc123`, em `maria: https://loja.exemplo/entrar:Abc123`, em `maria:/entrar:Abc123`,
em `loja.exemplo/maria:Abc123`, que é como o Impacket escreve, e em `/p:Abc123`. De
`https://loja.exemplo/entrar,maria,Abc/xyz`, como no CSV do LastPass, ia `xyz`. E de
`https://loja.exemplo/a,200,application/json`, `json` virava nome.

### Causa raiz

A leitura só tira a senha quando acha o usuário entre dois `:`. Sem ele, com ele no próprio caminho ou com o endereço no
lugar errado, `entrar:Abc123` tem a mesma forma de `pedidos:cancelar`, e ela ficava com o nome. Cada conserto anterior
ensinou uma ordem de campos, e as outras continuavam passando. A trava das colunas só conhecia o `;` e o `|`, porque a
vírgula também aparece dentro de um caminho.

### Como foi encontrado

Na medição de 508 formas de linha, feita para decidir quando uma senha que passa vira um conserto. A saída da vírgula
apareceu na leitura de um CSV com o tipo de conteúdo numa coluna.

### Impacto

De cada 100 senhas, iam para a lista de 40 a 46, quase todas sem aviso, e na vírgula, 3. Estava em todas as versões
publicadas até a `0.1.0-rc.3`. Não se sabe de um caso real.

### Correção

A leitura das credenciais não mudou. A trava que roda depois dela deixa de depender da ordem dos campos: olha o que vem
depois de um `:` num caminho, com ou sem o `https://`, e pergunta se aquilo tem a forma de uma rota. Uma palavra, um
número e uma versão têm, e o sinal que vem depois deles também conta. O resto sai da lista, e a linha é apontada entre
as que têm cara de credencial. A vírgula passa a separar colunas quando há um usuário e uma senha depois do endereço. Um
tipo de conteúdo comum numa coluna sai antes da leitura.

A primeira versão tomava `://ana:Abc123@` por um caminho e perdia os nomes da URL. A segunda tomava `#topo;2026` por
senha e levava mais de 50 segundos numa linha de 40 mil caracteres com um `:` a cada dois. A terceira perdia a URL de
`config/app.cnf:91:5:url=`, da saída do `rg --vimgrep`, e quem mostrou foi o teste das saídas reais. A quarta tomava por
senha uma palavra com uma parte curta, como `:clienteId` e `contas:signIn`, deixava passar o `%3A` no lugar do `:` e
calava o aviso de um CPF em `;video/529.982.247-25`: a revisão achou as três.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`what_has_no_shape_of_a_route_after_a_colon_is_a_password`, em `crates/wlbr/src/target/passwords_in_paths.rs`, falham
sem o conserto. `a_route_with_a_colon_is_not_a_password` guarda as rotas que não podem sair da lista. Nas formas
consertadas, passa menos de uma senha em cada 100. Nenhuma das 508 formas piorou. Em 24 mil linhas inventadas de log, de
CSV e de lista de URLs e em 580 mil linhas de código público, só somem `html` e `json` e um nome de uma URL malformada.

**Lição:** ensinar uma ordem de campos por vez deixa sempre uma de fora. Olhar o valor, e não o lugar dele, consertou
também formas que não estavam na issue, como `ERROR:maria:https://loja.exemplo/entrar:Abc?def` e
`intranet/entrar:LOJA/maria:Abc123`. E uma regra que tira nome precisa de rotas de verdade para ser testada: as linhas
inventadas para ela não tinham nenhuma em camelCase.

## O `wlbr target` punha na lista a senha de um hash quebrado

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `804adb06`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `$P$B1234567/abcdefghijklmnopqrstu:Abc123`, uma linha do `hashcat.potfile`, `abcdefghijklmnopqrstu:Abc123` ia para a
lista, sem aviso. Vale para o bcrypt, às vezes com o aviso de token, o do `.htpasswd`, os do Linux, o do Django e o do
LDAP. Um hash sozinho, sem a senha, também punha um pedaço dele. De `?:Abc123`, na saída do `john --show`, a senha ia
para a lista de parâmetros. E de `maria;Abc1/xyz`, num CSV sem o endereço, ia `xyz`. Quase tudo só num arquivo passado
direto: numa pasta, iam 1 ou 2 senhas em cada 100, como a de `?:Abc123=x`.

### Causa raiz

Num arquivo passado direto, uma palavra sozinha na linha é lida como um caminho. O alfabeto de muitos hashes tem a `/`,
e o que vem depois da última virava um nome, com a senha junto. A leitura não sabia o que é um hash. O `?` do `john`,
que é um usuário desconhecido, era lido como o começo de uma query.

### Como foi encontrado

Na medição de 508 formas de linha, feita para decidir quando uma senha que passa vira um conserto. O hash sozinho
apareceu ao medir a forma sem a senha, para este conserto.

### Impacto

De cada 100 senhas, iam para a lista 10 de um hash quebrado, somando todos os tipos, de 13 a 25 se o hash tem uma `/`,
40 da saída do `john --show` e 2 do CSV. De um hash sozinho, quase metade das linhas punha um pedaço dele. O defeito
está em todas as versões publicadas até a `0.1.0-rc.3`. Não se sabe de um caso real.

### Correção

A trava reconhece o começo de um hash, como `$2y$`, `$P$` e `{SSHA}`, e tira a linha dali até um espaço ou outra URL.
Tira também o que vem depois de `?:`. Num CSV sem endereço, tira a coluna depois de um usuário, se ela tem uma `/` ou um
`?` e não a forma de um caminho.

A primeira versão tomava por senha a coluna `loja.exemplo/painel` de `11.222.333/0001-81;loja.exemplo/painel;ativo` e a
de `rota;pedidos/lote2`. A segunda tomava o `:` da porta por um separador, e `intranet:8080/oauth2/token` não dava nome
nenhum: a revisão achou. Ela não conhecia também um hash depois de `{bcrypt}` nem na saída do `grep -C`.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, `a_hash_and_the_password_after_it_are_a_secret` e
`the_password_of_a_user_that_john_does_not_know_is_a_secret`, em `crates/wlbr/src/target/cracked_hashes.rs`, falham sem
o conserto. Nenhuma das 508 formas piorou. Em 24 mil linhas inventadas de log, de CSV e de lista de URLs e em 57 mil de
código público, nenhum nome se perde. Em 31 mil linhas montadas com nomes das listas deste projeto, em 21 formas, só
perde nomes o CSV de rotas sem o site e sem a `/` do começo, em 17 de cada 100 linhas, sempre com aviso.

**Lição:** meça também a linha sem a senha: o hash sozinho não tem nenhuma, e por isso nenhuma conta de senhas mostrava
que ele ia para a lista. E confira os nomes perdidos com nomes de verdade, em endereços com porta e sem o `https://`: as
linhas inventadas à mão não tinham essa forma, e o erro passou por elas.

## O `wlbr target` punha na lista a senha de um login escrito com uma barra

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `e2b210d8`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `maria.silva/Abc123`, uma linha de um arquivo passado direto, `Abc123` ia para a lista, sem aviso. O mesmo acontecia
com `LOJA\maria/Abc123` e com uma matrícula ou um CPF ou CNPJ com pontos no lugar do usuário. Com um e-mail, um telefone
ou um CPF ou CNPJ sem pontos, a senha também ia, mas a linha era apontada. Numa pasta, onde uma palavra sozinha não é
lida, passava menos de uma senha em cada 100.

### Causa raiz

Num arquivo passado direto, uma palavra sozinha na linha é lida como um caminho, e `maria.silva/Abc123` tem a forma de
`loja.app/pedidos`. A leitura não olhava se o que vem antes da `/` pode ser um site ou uma pasta.

### Como foi encontrado

Na medição de 508 formas de linha, em que estava `ana.x/Abc123`: com um sobrenome de uma letra, ela continua sendo um
limite. As formas com `\`, com CNPJ e com telefone foram achadas na revisão do conserto.

### Impacto

De cada 100 senhas, 40 iam para a lista, inteiras ou em pedaço. O defeito está em todas as versões publicadas até a
`0.1.0-rc.3`. Não se sabe de um caso real.

### Correção

Se a linha é só um login, e o usuário quase nunca é uma pasta, como `nome.sobrenome`, um e-mail, `LOJA\maria` ou um
número comprido, o que vem depois da `/` sai da lista, a não ser que tenha a forma de uma rota ou de um arquivo.

Duas versões foram recusadas na revisão. A primeira valia também para um usuário de um nome só, como em `maria/Abc123`:
tirava `MATA410`, de `rest/MATA410`, e `relatorio2024`, de `painel/relatorio2024`, e apontava como credencial uma linha
comum de um certificado. As duas formas não se separam, e `maria/Abc123` virou uma exceção no
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue).
A segunda não exigia que a linha fosse só o login: de `10482 /nfe4/consulta`, a saída de um `sort | uniq -c`, e de
`processo=12345/2024&vara=3`, um formulário, não saía mais nome nenhum depois da `/`, também numa pasta.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`what_comes_after_a_user_that_is_not_a_folder_is_found`, em `crates/wlbr/src/target/logins_with_a_slash.rs`, falham sem
o conserto. `a_form_is_not_a_login`, no mesmo arquivo, e `a_line_without_a_secret_stays_whole`, em `target/secrets.rs`,
guardam as linhas que a segunda versão perdia. Com 4.000 senhas em cada forma, passa menos de uma em cada 100. Nenhuma
das 508 formas piorou. Nenhum nome se perde nos 38 mil termos das listas deste projeto, em 24 mil linhas inventadas de
log, de CSV e de lista de URLs nem em 580 mil de código público. Num arquivo passado direto, sai com aviso o que vem
depois de uma pasta que é um número comprido ou que tem a forma de `nome.sobrenome`, se o primeiro nome tem um número ou
um sinal.

**Lição:** as coleções de linhas não tinham uma contagem antes do caminho nem um formulário com uma `/`, e os dois erros
da segunda versão passaram por mais de 600 mil linhas. Uma regra nova sobre a linha inteira precisa de casos com algo
antes e algo depois do que ela procura.

## O `wlbr target` punha na lista a senha de um login com barra depois de um endereço

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `2a929d24`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `https://loja.exemplo/entrar;maria.silva/Abc123`, a senha ia para a lista, sem aviso, também numa pasta. O mesmo
acontecia com `|`, `,` ou `:` no lugar do `;` e com outra coluna no meio. Com um e-mail, um telefone, um CPF ou um CNPJ
no lugar do usuário, a senha também ia, mas a linha era apontada.

### Causa raiz

A trava procura, depois de um endereço, um usuário numa coluna e a senha na outra. Aqui os dois estão na mesma coluna,
separados por uma `/`, e ela era lida como o resto do caminho da URL. O conserto do login sozinho na linha não ajudava:
ele só olhava a primeira `/` da linha, que é a do endereço.

### Como foi encontrado

Na revisão do conserto do login sozinho na linha. A forma com `:` apareceu ao medir esta.

### Impacto

De cada 100 senhas, 46 iam para a lista, inteiras ou em pedaço. O defeito está em todas as versões publicadas até a
`0.1.0-rc.3`. Não se sabe de um caso real.

### Correção

Cada coluna da linha, e a linha inteira, passam pela mesma pergunta: isto é um login com uma `/`? Se é, o que vem depois
da `/` sai da lista. Depois de um `:`, a pergunta só é feita se antes dele há um caminho, e nunca sobre a porta de um
site. Sem isso, a porta seria um usuário: em `https://loja.exemplo/painel,loja.exemplo:10443/lote2`, `10443` tem a forma
de uma matrícula, e `lote2` sairia.

A primeira versão procurava o endereço antes da coluna, com uma expressão para cada separador, e cada uma conhecia
endereços diferentes: `intranet/entrar;maria.silva/Abc123` ficava protegido, e `intranet/entrar,maria.silva/Abc123`,
não. A revisão achou, e a pergunta passou a valer para toda coluna.

Com um usuário de um nome só, como em `https://loja.exemplo/entrar;maria/Abc123`, a senha continua passando. A regra que
a tirava perdia nomes em 13 de cada 100 linhas com um caminho numa coluna, como em
`https://loja.exemplo/painel;ws/NFeAutorizacao4`: é a exceção do
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue).

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`the_password_of_a_login_with_a_slash_is_masked_in_every_column`, em `crates/wlbr/src/target/secrets.rs`, falham sem o
conserto. Com 4.000 senhas em cada forma, passa menos de uma em cada 100, e uma com um e-mail ou um telefone numa
coluna. Nenhuma das 508 formas piorou. Nenhum nome se perde em 24 mil linhas com um caminho numa coluna depois do
endereço, montadas com os termos das listas deste projeto, nem em 580 mil de código público. Perde o nome que vem
depois, com aviso, um parâmetro no meio do caminho com um número comprido, como em `/api/users;id=12345/V2x9`, e uma
porta de cinco dígitos depois de um site sem ponto, como em `/proxy/interno:10443/oauth2`.

**Lição:** um conserto que só olha o começo da linha deixa a mesma forma passar no meio dela. Ao consertar uma forma de
credencial, meça também a mesma forma depois de um endereço e numa coluna.

## O `wlbr target` não apontava a senha de um arquivo de configuração na saída do `grep`

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `f6542ef9`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

`my.cnf:3:password = Abc123` e `settings.toml:3:password = "Abc123"` não eram apontadas, e a mesma linha num `.conf`
era. Sem o número da linha, nem a do `.conf`. De `etc/app.conf:DB_PASSWORD=flamengo /panorama`, `panorama` ia para a
lista, e de `app/.env.local:4:DATABASE_URL=mysql://ana:Abc1,xyz9@10.0.0.5/loja`, `ana:Abc1` e o nome da pasta, `app`.

### Causa raiz

A leitura só tira o `arquivo:linha:` de uma lista de extensões, e o resto é lido como se estivesse no próprio arquivo.
Com outra extensão, ou sem o número, a linha inteira era lida como um caminho ou um texto. A trava que procura a senha
num campo exigia o número da linha e não dava certeza a um valor com espaços em volta do `=`, porque é assim que se
escreve código, como `password = senha`.

### Como foi encontrado

Ao preparar a leitura de mais extensões do `grep`. A senha com `,` ou `;` apareceu na saída real do `grep` e do `rg`.

### Impacto

De cada 100 senhas, 1 ou 2 iam para a lista em pedaço, as que têm `,` ou `;` antes do `@` ou um espaço. O que mais
faltava era o aviso: com espaços em volta do `=`, quase nenhuma linha era apontada num arquivo como `my.cnf`, nem num
`.conf` sem o número da linha. O defeito está em todas as versões publicadas até a `0.1.0-rc.3`. Não se sabe de um caso
real.

### Correção

A trava reconhece o nome de um arquivo de configuração antes da linha, com ou sem os números, e lê o resto como uma
linha de configuração. Se é uma senha, nada dela vai para a lista, e a linha é apontada. De uma URL de banco com login,
como `mysql://`, nada da URL vai, nem o nome do banco, e de uma página, como `https://ana:Abc123@loja.exemplo/api`, só o
login fica de fora. Outra URL na mesma linha continua na lista. A leitura não mudou: acrescentar extensões a ela tiraria
`painel` de `x.toml:3:origins = ["https://loja.exemplo/painel"]`.

O nome de uma variável, como `var.senha` e `${SENHA}`, uma chamada, como `credentials('banco')`, um valor como `yes` ou
`"7.3"` e o nome de um arquivo ou de um endereço, como em `password_file`, não acrescentam aviso. Num arquivo de código,
como `main.go`, só conta um valor entre aspas.

A primeira versão tomava o primeiro `-N-` do caminho pelo número da linha, e
`backup-2026-12-30/my.cnf:3:password = Abc123` continuava sem aviso. Ela também não conhecia a coluna do `rg --vimgrep`
nem uma pasta do Windows que começa por `t`, como em `C:\teste\my.cnf`, e tirava da lista as rotas de uma URL `https://`
com login. A revisão achou.

### Verificação

`every_line_is_read_as_recorded` e `every_tool_output_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`a_setting_with_a_typed_value_is_a_secret`, em `crates/wlbr/src/target/settings_found_by_grep.rs`, falham sem o
conserto. Com 2.000 senhas em cada forma, 98 ou mais de cada 100 são apontadas num arquivo de configuração, e 70 num
arquivo de código, com aspas. Vai para a lista menos de uma em cada 1.000, de um `mysql://` com um sinal como `#` na
senha. A que tem um espaço antes do `@` continua passando. Em 185 mil linhas de arquivos públicos, o conserto acrescenta
12 avisos, todos dos mesmos dois exemplos do `openssl.cnf`, e nenhum nome se perde.

**Lição:** quando a leitura não pode mudar sem perder nomes, a trava resolve: ela só tira nome e só acrescenta aviso. O
preço dela é o aviso à toa, e ele se mede em arquivos públicos, não em exemplos escritos à mão.

## Uma query com um caminho e um `:` perdia o parâmetro seguinte e era apontada à toa

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `6a25d621`
- **Versão:** `0.1.0-rc.4`

### O que aconteceu

De `https://loja.exemplo/login?redirect_uri=http://loja.exemplo/cb&scope=read:org+user:email&state=abc`, um link de
login com OAuth, `state` não ia para a lista, e a linha era apontada como credencial. De
`https://loja.exemplo/busca?volta=/conta&filtro=status:aberto&ordem=nome`, `ordem` sumia. A `0.1.0-rc.3` dava os dois.

### Causa raiz

A busca da senha que vem depois de um `:` no caminho lê o caminho até o `:`. O caminho podia ser o valor de um
parâmetro, como `volta=/conta`, e ela não parava no `&` do parâmetro seguinte: `/conta&filtro=status` era lido como um
caminho só, e o que vinha depois do `:`, como uma senha.

### Como foi encontrado

Na leitura das notas da versão contra o programa, antes de fechar a `0.1.0-rc.4`: os exemplos de uma entrada não davam
mais o que ela dizia.

### Impacto

De 4.000 URLs inventadas com essa forma, 3.133 passaram a ser apontadas, e cada uma perdia um parâmetro. O defeito
entrou na `main` com o conserto da [senha depois de um `:` no
caminho](#o-wlbr-target-punha-na-lista-a-senha-que-vem-depois-de-um--no-caminho) e não chegou a uma versão.

### Correção

Dentro de uma query, um `&` separa um valor do outro: o caminho acaba nele, e a busca recomeça depois. Uma senha achada
numa query acaba no `&nome=` seguinte. Fora de uma query nada mudou.

A primeira versão cortava em qualquer `&nome=`, com ou sem o `?` antes. Com ela,
`https://loja.exemplo/a&u=maria:Abc123/xyz` voltava a pôr um pedaço da senha na lista, um nome como `filter%5Bstatus%5D`
continuava perdendo o parâmetro seguinte, e uma query de 360 mil caracteres levava 26 segundos. A revisão achou.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, falha sem o conserto, nas linhas de query que ele
acrescenta. As 4.000 URLs dão os mesmos nomes da `0.1.0-rc.3`, sem nenhum aviso novo, e nenhuma das 508 formas de senha
piorou. De 120 mil linhas sorteadas com senha, `&`, `:` e duas URLs, nenhuma deixa passar mais que a `0.1.0-rc.3`. Uma
senha com um `&` no valor de um parâmetro ainda dá um nome, como naquela versão.

**Lição:** a coleção de linhas comuns tinha queries com `:` e queries com um caminho, e nenhuma com os dois. Uma regra
sobre o caminho de uma URL precisa ser medida também com um caminho dentro de um parâmetro. E os exemplos das notas da
versão são um teste: rodá-los no programa antes de publicar achou o que as medições não viram.

## O `wlbr target` punha na lista a senha de uma conta do Windows depois de um caminho

- **Data:** 2026-12-30
- **Severidade:** alta
- **Commit:** `d0994977`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `/entrar;LOJA\maria:Abc123`, `maria:Abc123` ia para a lista, sem aviso, também numa pasta. O mesmo acontecia com `|`
ou `,` no lugar do `;`, com outra coluna no meio, com um sinal ou um `login=` antes da conta, e com `.\maria:Abc123` e
`10.0.0.5\maria:Abc123`, as contas de uma máquina. Num arquivo passado direto, passava também a senha das duas últimas
sozinhas na linha, a de `200;LOJA\maria:Abc123` e a de `loja.exemplo/entrar;LOJA\maria:Abc123`. Com o `https://` na
frente do caminho, a senha não ia.

### Causa raiz

A trava que olha as colunas depois de um caminho conhece o domínio do Windows com uma `/`, como `LOJA/maria:senha`. Com
uma `\`, ela só tirava a senha que tem uma `/`, um `?` ou uma `\`. Outra trava conhecia a conta com `\`, mas só quando
ela era a linha inteira. Uma URL com o `https://` acaba na `\`, e um caminho sem ele, não: o que vem depois dela é lido
como mais um nome.

### Como foi encontrado

Na revisão das páginas antes da `0.1.0-rc.4`: a lista do alvo dizia que numa pasta só uma forma passava muito, e a
conferência da frase achou esta. As contas com um IP no lugar do domínio foram achadas na revisão do conserto.

### Impacto

De cada 100 senhas, 36 iam para a lista com o nome da conta. O defeito está em todas as versões publicadas até a
`0.1.0-rc.4`. Não se sabe de um caso real.

### Correção

Cada coluna da linha passa por uma pergunta: isto é um domínio, uma `\`, um usuário, um `:` e uma senha? A trava da
linha inteira continua.

Três versões foram recusadas. A primeira tomava um arquivo por usuário: de `recon\acesso.log:GET /entrar`, a saída do
`findstr`, sumia `entrar`. A segunda recusava todo usuário com nome de arquivo e tomou o lugar da trava da linha
inteira. Com ela, a senha de `LOJA\svc.sql:Abc123`, que não passava, voltou a ir para a lista em 39 de cada 100, a de
`LOJA\maria:Ab;c1/d2` voltou em pedaço, e `/busca?tela=App\Painel:index&ordem=nome` perdia `ordem`. A terceira tomava
por senha o que o `rg` acha num arquivo: de `.\conf\deploy.sh:API_URL=https://loja.exemplo/api/v2/clientes`, sumia a URL
inteira, também numa pasta. A revisão achou as três. Agora um usuário que pode ser um arquivo ou uma classe continua
sendo uma conta, e o que decide é o texto depois do `:`: se tem a forma de uma rota, fica na lista. Uma URL e um
`nome=/caminho` nunca são uma senha.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e `a_windows_account_is_masked_in_every_column`, em
`crates/wlbr/src/target/secrets.rs`, falham sem o conserto. Com 2.000 senhas em cada uma de 24 formas de linha com uma
conta do Windows, passam até 1,4 em cada 100, e menos de uma na maioria. Nenhuma das 514 formas medidas antes piorou.
Nenhum nome se perde em 580 mil linhas de código público, em 185 mil da saída do `grep` em arquivos públicos nem em 200
mil inventadas de log, de CSV e de URLs. De 60 mil linhas inventadas com caminhos do Windows e classes, 95 perdem algum
nome num arquivo passado direto: em 37, só um como `Painel.cs:rotas`, e em 58, também o de uma pasta ou de uma rota,
como `views` e `painel`.

**Lição:** as coleções somavam quase um milhão de linhas, e quase nenhuma tinha uma `\` antes de um `:`: nelas, nem a
primeira versão perdia um nome. Antes de confiar numa comparação, conte quantas linhas dela têm a forma que a regra
procura, e rode também as ferramentas que a escrevem, aqui o `rg` e o `findstr` no Windows. E uma regra nova que toma o
lugar de uma antiga precisa ser medida em tudo o que a antiga cobria.

## O `wlbr target` perdia o nome que vem antes de uma barra vertical

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `7313df62`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `/painel/entrar|200` e de `https://loja.exemplo/painel/entrar|200`, `entrar` não ia para a lista, e nada avisava. Com
`;` no lugar do `|`, com um espaço antes dele ou com uma query, ia.

### Causa raiz

Um nome acaba num `;`, numa `,` ou num `(`, e o `|` não estava na lista: `entrar|200` era um nome só, descartado por ter
um sinal que nenhum nome tem.

### Como foi encontrado

No conserto da senha de uma conta do Windows: de `/entrar|LOJA\maria:Abc123`, a senha saía, e `entrar` também.

### Impacto

De um arquivo com o caminho e o código de resposta separados por `|`, a lista perdia a última pasta de cada rota. O
defeito está em todas as versões publicadas até a `0.1.0-rc.4`. A lista do alvo dizia, sobre uma credencial, que com `|`
o último nome não entrava, como se fosse de propósito, e um teste fixava isso como certo.

### Correção

O primeiro `|` depois de um caminho ou de uma URL encerra o nome.

Uma versão maior foi recusada, porque o defeito escondia senhas e ela as trazia de volta. Ela lia também as colunas de
um log, como `10.0.0.5|GET|/painel|200`: a senha de `10.0.0.5|maria|/Abc123|/entrar`, que não ia para a lista, passou a
ir em 40 de cada 100. E valia também para uma URL sem caminho: `https://loja.exemplo|maria/Abc123` virava o site
`loja.exemplo;maria`, e a senha ia em 46 de cada 100. A revisão achou as duas coisas. A leitura de um log em colunas
ficou para [outro conserto](#o-wlbr-target-perdia-as-rotas-de-um-log-em-colunas), e o `|` só encerra um nome que não
pode ser parte de uma credencial.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e `a_pipe_ends_the_address_as_a_semicolon_does`, em
`crates/wlbr/src/target/urls.rs`, falham sem o conserto. `a_pipe_that_can_be_in_a_password_or_in_a_query_stays`, no
mesmo arquivo, falha com a versão recusada. As 514 formas de senha medidas antes ficam iguais. Nenhum nome se perde em
580 mil linhas de código público nem em 200 mil inventadas de log, de CSV e de URLs, e em quase 2 mil destas volta
algum.

**Lição:** um defeito que perde nomes pode estar escondendo senhas. Ao consertar um, meça também as formas de senha, e
não só os nomes que voltam.

## O `wlbr target` perdia as rotas de um log em colunas

- **Data:** 2026-12-30
- **Severidade:** média
- **Commit:** `57c60ead`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `10.0.0.5|GET|/painel/entrar|200`, nada ia para a lista, num arquivo nem numa pasta, e nada avisava. O mesmo
acontecia com `,`, com aspas, com espaços em volta do separador e com uma hora antes do método. Com `;`, a linha só era
lida se o arquivo fosse passado direto, e com o `--host` a rota do próprio alvo ficava de fora.

### Causa raiz

A leitura conhecia o caminho sozinho, no começo, no fim depois de espaços e depois de um método e um espaço, e não
conhecia colunas. Num arquivo, a linha sem espaços era lida como um endereço só: `10.0.0.5|GET|` era o site, inválido, e
`loja.exemplo;GET;`, um site que nenhum `--host` reconhece. Numa pasta, uma linha sem espaços que não começa por `/` nem
tem parâmetros não é lida, porque pode vir de uma lista de usuários.

### Como foi encontrado

Na medição do conserto do [nome antes de uma barra
vertical](#o-wlbr-target-perdia-o-nome-que-vem-antes-de-uma-barra-vertical): a mesma linha dava nomes com `;` e nenhum
com `|`.

### Impacto

De 297 linhas inventadas de log em colunas, escritas a partir dos formatos do nginx, do Apache, do Gin, do HAProxy, do
IIS e de outros, 81 davam todos os nomes numa pasta, e 92, num arquivo. O defeito está em todas as versões publicadas
até a `0.1.0-rc.4`.

### Correção

A coluna que começa por `/` logo depois de um método é o caminho. Ele é acrescentado ao que a linha já dava, se traz um
nome novo, e nada do que era lido muda. Das 297 linhas, 229 dão agora todos os nomes numa pasta, e 233, num arquivo.

Duas versões foram recusadas. A primeira lia também o caminho sem um método, se as outras colunas eram um IP, uma data,
um número ou um site, e usava o site da coluna. Com ela, a senha de `10.0.0.5|123456|/Abc123|200`, em que o usuário é
uma matrícula, passava a ir para a lista em 45 de cada 100, os caminhos de um log de erro, como `/var/www`, viravam
rotas, e o `--host` descartava uma rota do próprio alvo se outra coluna tinha cara de site. O que ela lia a mais numa
pasta eram 10 das 297 linhas. A segunda trocava a leitura antiga da linha pela nova, em vez de somar as duas: de
`/painel/entrar;GET;/conta;200;"curl/8.4.0"` sumiam `painel` e `entrar`, o aviso da senha de
`2026-12-30|POST|/entrar|usuario=maria&senha=Abc123|401` também, e a senha de `10:20:30;POST;/entrar;maria;/Abc123;401`
passava a ir para a lista.

### Verificação

`every_line_is_read_as_recorded` e `every_tool_output_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`the_path_after_a_method_is_found`, em `crates/wlbr/src/target/columns_of_a_log.rs`, falham sem o conserto.
`a_column_that_can_be_a_password_is_not_a_path`, no mesmo arquivo, guarda as credenciais. De 1.097 formas de linha com
senha, só passam mais as que têm a senha no caminho depois de um método, ou na query dele, e as 514 medidas antes ficam
iguais. Nenhum nome se perde em 580 mil linhas de código público, em 185 mil da saída do `grep` em arquivos públicos nem
em 315 mil inventadas.

**Lição:** a regra foi julgada por linhas de log e de credenciais escritas por quem não a conhecia, e mesmo assim
nenhuma tinha um usuário numérico antes de uma senha com `/`. Quando uma parte de uma regra rende pouco e abre muitos
casos, tirá-la é melhor do que tapar um por um. E uma leitura nova deve somar à antiga, e não tomar o lugar dela.

## O `wlbr target` levava segundos numa linha enorme com o mesmo padrão repetido

- **Data:** 2026-12-31
- **Severidade:** baixa
- **Commit:** `d6383b6b`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

Num arquivo passado direto, `x/a.js:12:` repetido até 200 mil caracteres levava 2,6 segundos, e `a/b.c:1:2:3x;`, 6,5. O
tempo quadruplicava a cada vez que a linha dobrava, e a leitura parecia travada.

### Causa raiz

Três buscas percorriam a linha de novo a cada sinal:

- `starts_a_credential`, a cada `:`, procurava um `://`, um `?` e um `#` desde o começo do endereço, e uma aspa e um
  ponto desde a última `/`, que pode não existir;
- `length_of_a_name`, a cada `%3A` de um caminho, procurava o fim do nome até o fim da linha, antes de ver o `%3A`
  seguinte, e a pergunta "isto é uma linha de código?" procurava um `:` do mesmo jeito;
- `end_without_quotes`, a cada senha, ia até o fim da linha e só depois cortava na primeira URL.

### Como foi encontrado

A primeira, na medição do conserto da [senha depois de um `:` no
caminho](#o-wlbr-target-punha-na-lista-a-senha-que-vem-depois-de-um--no-caminho). As outras duas, ao repetir 40 mil
combinações de pedaços até 6 ou 10 mil caracteres e medir de novo, em tamanhos maiores, as que demoravam mais.

### Impacto

Nenhum nome se perdia. Também numa pasta, com um caminho cheio de `%3A`, 40 mil caracteres levavam 2 segundos, e com
senhas seguidas de uma URL, 200 mil levavam 10. Uma linha enorme de texto comum, como milhares de linhas de código
juntas numa só, já era rápida. A primeira busca está nas versões publicadas desde a `0.1.0-rc.2`, a da senha, desde a
`0.1.0-rc.3`, e a do `%3A`, na `0.1.0-rc.4`.

### Correção

A primeira busca e a pergunta sobre a linha de código anotam uma vez, e só se precisarem, onde estão os sinais que
procuram. A do fim de um nome e a do fim de uma senha param no primeiro sinal que as encerra.

Duas versões foram refeitas. A primeira anotava os sinais em toda linha, e o uso comum ficou de 25% a 40% mais lento. A
segunda reescrevia à mão o `\w` da expressão que reconhece uma linha de código, e a leitura mudava: de um nome com o
acento separado da letra, como o de um arquivo vindo do macOS, a rota de `/painel/1.situação:campo=/Relatorio2` se
perdia. A revisão achou, porque nenhuma das linhas sorteadas tinha um acento assim.

### Verificação

`a_huge_address_with_many_colons_is_read_only_once`, em `crates/wlbr/src/target/credentials.rs`,
`a_huge_path_with_encoded_colons_is_read_only_once`, em `target/passwords_in_paths.rs`, e
`a_huge_line_with_passwords_and_addresses_is_read_only_once`, em `target/secrets.rs`, terminam juntos em menos de 5
segundos, e sem o conserto nenhum deles termina em 45. As duas linhas da issue levam menos de meio segundo, e o uso
comum não ficou mais lento. Cada função mudada dá a mesma resposta da anterior em 4,5 milhões de textos sorteados, com
acentos separados da letra, e o sorteio acusa o erro da segunda versão quando ele volta.

**Lição:** trocar uma expressão por código escrito à mão muda o que é lido nos cantos: compare as duas funções, lado a
lado, com caracteres de fora do português comum. A issue citava duas linhas, e havia três buscas lentas. Um conserto de
lentidão precisa ser procurado, com muitos padrões e em mais de um tamanho, e medido também no uso comum, que ele pode
piorar.

## O `wlbr target` tomava por e-mail uma imagem como `logo@2x.png`

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `05da1bbe`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

`https://loja.exemplo/img/logo@2x.png` era apontado como e-mail, e `/npm/swiper@latest/swiper.js`, como conta. Com 120
imagens assim num arquivo e uma senha na linha 121, o relato mostrava as linhas de 1 a 100 e reticências, e a 121 não
aparecia.

### Causa raiz

`logo@2x.png` tem a forma de um e-mail, com `2x.png` no lugar do domínio, e a expressão `EMAIL`, de `pii.rs`, aceita
qualquer final de duas letras ou mais. `swiper@latest` tem a de uma conta de rede interna, como `suporte@intranet`, que
a expressão `ACCOUNT`, de `target.rs`, procura. Sozinhos na linha de um arquivo passado direto, os dois eram lidos como
o usuário e o site de um endereço. Nenhuma dessas buscas separava um site de uma densidade ou de uma versão.

### Como foi encontrado

Nas medições do conserto de outro aviso à toa, com o endereço de uma imagem dentro de um parâmetro, como em
`/ir?url=https://localhost:3000/logo@2x.png&w=100`.

### Impacto

A lista não mudava, porque um nome com `@` no meio nunca entra nela. O aviso perdia o valor: num site com mais de 100
imagens assim antes de uma senha, a linha da senha só era somada ao total, e o número dela não aparecia. O defeito está
em todas as versões publicadas até a `0.1.0-rc.4`.

### Correção

Antes da busca, um `+` toma o lugar do `@` da densidade, se depois dela vem a extensão de uma imagem, e o do `@latest`.
O que está em volta continua sendo conferido, e por isso o CPF de `529.982.247-25@2x.png` é apontado. A expressão
`EMAIL` não mudou, porque o `verify` e o `combine` a usam para conferir as listas públicas.

A primeira versão não punha nada no lugar, e a revisão achou duas perdas. `529.982.247-25@2x.4f3a2b1c.png` virava
`529.982.247-25.4f3a2b1c.png`: o CPF se juntava ao número do hash e não era mais reconhecido. E qualquer palavra de
cinco letras valia como hash, também o `digital` de `ana@5x.digital.png`. Agora o hash tem de ter um número, e a
densidade, um dígito antes do ponto.

Outras versões que começam por uma letra, como `@next` e `@main`, continuam apontadas
([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#status)).

### Verificação

`target_shows_a_password_after_more_images_than_the_report_shows`, em `crates/wlbr/tests/target.rs`, e
`the_density_of_an_image_is_not_an_account` e `the_newest_version_of_a_package_is_not_an_account`, em
`crates/wlbr/src/target.rs`, falham sem o conserto. Em 120 mil linhas com um documento, um e-mail ou uma conta perto do
`@`, nenhum aviso deles se perde, e a mesma comparação acusa a primeira versão.
`personal_data_beside_the_density_of_an_image_is_still_reported`, no mesmo arquivo, passa também sem ele, e falha se a
regra tirar demais. Nada confere a regra contra imagens de um site de verdade.

**Lição:** um aviso com limite de linhas esconde o que importa quando enche de casos à toa. Ao medir um aviso, conte
também quantas linhas à toa ele mostra antes da certa. E tirar um pedaço do texto junta os dois lados dele: ponha no
lugar um sinal que separa.

## O código de um anúncio escondia um token de verdade no relato do `wlbr target`

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `2ed5575e`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

O valor de `gclid`, `fbclid`, `msclkid` e outros parâmetros de anúncio era apontado na lista de token e telefone. Com
300 URLs de uma campanha e um token na linha 301, o relato mostrava as linhas de 1 a 10 e reticências, e a 301 não
aparecia.

### Causa raiz

`find_sensitive_data` chama de token um trecho com 32 ou mais letras, números, `_` ou `-` seguidos, a não ser um nome
feito de quatro palavras ou mais, e o código de um anúncio tem a mesma forma. O número de uma campanha com 10 dígitos
tem a de um telefone fixo com DDD: com `gad_campaignid`, 91% dos números sorteados eram apontados. A busca não olhava o
nome do parâmetro.

### Como foi encontrado

Numa pasta de teste inventada, com 300 URLs com `gclid` antes de um token.

### Impacto

A lista não mudava. O aviso perdia o valor: a linha do token só era somada ao total, e o número dela não aparecia. O
defeito está em todas as versões publicadas até a `0.1.0-rc.4`.

### Correção

O valor de dez parâmetros de anúncio sai do texto antes da busca de token e de telefone, e só dela: um documento, um
e-mail ou uma senha continua sendo procurado neles. Só saem os sinais que esses códigos usam, e por isso o `token` de
`?gclid=abc%26token%3D...` continua apontado. Sozinho na linha, o parâmetro era lido como uma configuração, e o nome
dele se perdia antes da busca: agora vai junto.

O `_ga` ficou de fora: o valor dele tem números curtos separados por pontos e nunca foi apontado. De onde veio cada
nome:

- `gad_campaignid`, `gbraid` e `wbraid`: a ajuda do [Google Ads](https://support.google.com/google-ads/answer/16193746)
  e a do [Google Analytics](https://support.google.com/analytics/answer/11367152);
- `srsltid`: a do [Merchant Center](https://support.google.com/merchants/answer/15191080);
- `_gl`: a do [Google tag](https://developers.google.com/tag-platform/devguides/cross-domain), que o mostra também
  depois de um `#`;
- `fbclid`: a da [Meta](https://developers.facebook.com/docs/marketing-api/conversions-api/parameters/fbp-and-fbc);
- `gclid`, `msclkid` e `ttclid`: uma [tabela no blog de Simo
  Ahava](https://www.simoahava.com/analytics/common-mistakes-click-identifiers/);
- `li_fat_id`: a ajuda do [Matomo](https://matomo.org/faq/reports/how-to-track-ad-click-ids-in-matomo/).

### Verificação

`target_shows_a_token_after_more_ads_than_the_report_shows`, em `crates/wlbr/tests/target.rs`, e
`the_code_of_an_ad_is_not_a_token`, em `crates/wlbr/src/target.rs`, falham sem o conserto.
`a_token_beside_the_code_of_an_ad_is_still_reported`, no mesmo arquivo, falha se a regra tirar demais. Nada confere a
regra contra URLs de uma campanha de verdade.

**Lição:** a mesma da [imagem tomada por e-mail](#o-wlbr-target-tomava-por-e-mail-uma-imagem-como-logo2xpng). Ao
consertar um aviso à toa, meça também os parecidos que a issue não cita: um dos quatro parâmetros que ela cita nunca foi
apontado, e sete que ela não cita eram.

## O `wlbr target` perdia a rota de um log depois de uma senha vazia

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `dbfab3d4`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `usuario=ana senha= [POST /entrar/cliente] 200`, nenhum nome saía, e a linha era apontada como senha. O mesmo valia
com `(`, `{` ou `*` no lugar do `[`, com um campo ou uma hora antes do método, como em `request=[POST /entrar/cliente]`
e `[10:20:30][POST /entrar/cliente]`, e com uma tabulação ou dois espaços entre o método e a rota.

### Causa raiz

Com a senha vazia, o que vem depois do `=` é tomado pelo valor dela, a não ser que seja uma requisição. A expressão que
a reconhece, `REQUEST`, em `field_values.rs`, só aceitava o método seguido de um espaço, com uma aspa antes ou nada. Em
`[POST`, a trava contra o pedaço de senha escondia o método, e sem ele a rota no meio da linha não é lida.

### Como foi encontrado

Na medição do [conserto da senha vazia](#o-wlbr-target-perdia-os-nomes-depois-de-uma-senha-vazia-ou-com-aspa), que criou
essa expressão. A página da `0.1.0-rc.3` já dizia que a requisição entre colchetes ou com tabulação se perdia.

### Impacto

De 5.850 linhas inventadas de log com um campo de senha, 2.397 perdiam uma rota que a mesma linha dá com outro nome de
campo. O aviso dizia que havia uma senha, e não que a rota saiu. O defeito está na `0.1.0-rc.3` e na `0.1.0-rc.4`. A
`0.1.0-rc.2`, que não tinha a trava, dava as 2.397.

### Correção

O valor sem aspas acaba no sinal que vem logo antes de uma requisição, e ela aceita qualquer espaço entre o método e a
rota. O que está antes do sinal continua sendo a senha, e a linha é apontada, como em
`[senha=Abc123][POST /entrar/cliente]`: antes, o aviso só aparecia porque a rota se perdia junto. Onde a rota já
entrava, nada muda: depois de um separador de coluna ou de uma aspa, como em
`usuario=ana senha=Abc123|POST /entrar/cliente`, a linha continua sem aviso. Um valor que começa por um separador ou por
um sinal que fecha, como `|302`, é um campo vazio e a coluna seguinte.

A revisão recusou duas versões. A primeira procurava a requisição a partir do `=`, com até três sinais e um campo antes
dela: em `senha=QWJjMTI==|POST /entrar/cliente`, a senha passava por um campo vazio, e o aviso sumia. A segunda apontava
todo valor colado a uma requisição: cada linha de um log com a senha vazia, como
`usuario=ana senha=|10.0.0.17|POST /entrar/cliente` e `usuario=ana senha= request="POST /entrar/cliente"`, saía como
senha.

Um caminho sem o método no fim da linha, como em `"usuario=ana&senha=" /entrar/cliente`, continua de fora: ele tem a
mesma forma de uma senha que começa por `/`. Aceitá-lo devolveria à lista de 458 a 1.906 de 60 mil senhas inventadas,
sem aviso.

### Verificação

`a_request_after_an_empty_password_keeps_its_path` e `a_password_glued_to_a_request_is_still_reported`, em
`crates/wlbr/src/target.rs`, falham sem o conserto. `a_lone_path_after_an_empty_password_can_be_the_password`, no mesmo
arquivo, guarda o que ficou de fora.

- Das 5.850 linhas, nenhuma perde mais a rota por causa do campo de senha.
- De 360 mil senhas sorteadas, em 25 formas de linha, nenhuma deixa um pedaço que não deixava antes. Nenhuma delas tem
  um método seguido de um espaço.
- De 40 mil senhas feitas com essa forma, como `!POST /Abc123`, 27.011 deixam um pedaço na lista, quase todas sem aviso.
  Antes eram 13.433. A linha é a mesma de um log com a senha vazia.
- De 777 linhas com a senha vazia ou `null`, em 37 formas de log, 122 eram apontadas, e agora 108.
- De 40 mil linhas com a senha preenchida e um espaço depois do método, 647 perdem o aviso, todas com uma aspa, um `<`,
  um `>` ou um `&` colado ao método, como `DB_PASSWORD = Abc123"POST /entrar`. Não achamos um log escrito assim.
- Com uma tabulação ou dois espaços depois do método, a linha passa a ser lida como a de um espaço, e pode perder o
  aviso que com um espaço nunca teve, como em `usuario=ana senha=Abc123|POST` seguido de uma tabulação, da rota e de
  outra coluna.

**Lição:** para saber se a trava tira um nome à toa, leia a mesma linha com `senha=` e com um nome que não é de senha,
como `origem=`. O que só a segunda dá foi a trava que tirou. E um conserto que devolve um nome mexe no aviso que
dependia da perda dele: conte os que somem com a senha preenchida e os que aparecem com ela vazia. A regra está em
[testes](../contributing/testing.md).

## O `wlbr target` lia mal uma saída com cor

- **Data:** 2026-12-31
- **Severidade:** alta
- **Commit:** `6e1b3a6f`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

Da saída do `grep -rn --color=always`, um nome ia para a lista, e da mesma saída sem cor vão 15. A senha de uma URL
colorida, como `https://loja.exemplo/entrar?senha=Abc123`, não era apontada. E de
`https://loja.exemplo/entrar;maria;Abc/xyz`, com o `maria` colorido pelo `grep`, `xyz` ia para a lista sem aviso. O
mesmo valia para um log em JSON, em que o código de cor aparece escrito, como em `\u001b[32m`.

### Causa raiz

A ferramenta marca a cor com um código no meio do texto: o caractere ESC, um `[`, números e um `m`. A leitura procura
uma URL no começo da linha ou depois de um espaço, de uma aspa ou de alguns sinais, e o `m` do código ficava colado a
ela. Com a cor no meio, o usuário de uma credencial e o nome de um campo de senha deixavam de ser reconhecidos, e a
trava contra senhas não agia. Nada tirava os códigos antes da leitura.

### Como foi encontrado

Ao gravar a saída de ferramentas de verdade para os [testes da leitura](../../crates/wlbr/tests/reading/README.md). A do
`grep` com cor foi gravada como estava, com um nome só. A senha na lista só apareceu na revisão do conserto, ao comparar
cada linha colorida com ela mesma sem cor.

### Impacto

Os 573 casos da leitura gravada foram postos em cinco formatos (a saída como ela é, um log do Docker em JSON, um `repr`
do Python, o `cat -v` e o `syslog`), com os códigos em até dez lugares, e lidos num arquivo passado direto e numa pasta.
De 74.490 leituras, 32.649 eram diferentes da linha sem código, 12.772 perdiam o aviso e 619 punham na lista um pedaço
de senha ou de chave a mais, 398 delas sem aviso. O defeito está em todas as versões publicadas até a `0.1.0-rc.4`.

### Correção

`without_terminal_codes`, em `target/terminal_codes.rs`, tira do texto, antes de tudo, os códigos de cor, os de apagar e
o título da aba, e também os escritos, como `\u001b[32m`, `\x1b[32m`, `\033[32m`, `\e[32m`, o `#033[32m` do `rsyslog` e
o `^[[32m` do `cat -v`. O que está em volta fica junto, como na tela. O código que move o cursor vira um espaço, menos
no começo da linha e logo depois de uma aspa.

A revisão recusou duas versões, que punham o espaço também nesses lugares: a primeira, em todo código, e a segunda, só
no escrito. Numa linha que uma barra de progresso limpou antes, as regras da saída do `grep` não agiam mais, e o aviso
de uma senha sumia.

Ficam como estavam o código que perdeu o ESC, como `[32m`, porque um `[5m]` pode ser o intervalo de uma consulta do
Prometheus, o link clicável, que tem uma URL dentro, o código partido no meio por outro e a linha que o progresso
reescreve no meio, como `Progress: 5 / 18`, um retorno ao começo e `/entrar`.

### Verificação

`the_colors_of_grep_do_not_change_what_is_read`, em `crates/wlbr/tests/reading.rs`, e
`a_password_beside_a_colored_user_never_reaches_the_list`, `a_password_in_a_colored_output_is_reported` e
`the_colors_of_a_terminal_do_not_change_what_is_read`, em `crates/wlbr/src/target.rs`, falham sem o conserto.

- Das 74.490 leituras, quatro são diferentes da linha sem código, todas com um código que o sorteio pôs no meio de um
  `\\u0026`. Nenhuma perde o aviso nem põe na lista um pedaço a mais.
- Em 2.390 linhas de código público com algo parecido com um código, nenhum nome nem aviso some.
- Treze saídas do `grep`, do `git`, do `diff`, do `ls` e do `rg`, com e sem cor, dão o mesmo.
- A saída com cor do `ffuf`, do `feroxbuster`, do `nuclei` e do `rsyslog` não foi gravada: só foram conferidas linhas
  escritas à mão, a partir do formato conhecido.

**Lição:** uma saída gravada em que quase nada é lido já mostra o defeito. Ao gravar uma, compare-a com a mesma saída
sem o que ela tem de diferente, e olhe também o que ela põe a mais na lista.

## O `wlbr target` perdia as rotas da tela do `gobuster`, do `nmap` e do `nikto`

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `2d040916`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

Da tela do `gobuster` 3.8.2, com 10 rotas, nenhuma ia para a lista, e nada avisava. Do `http-enum` do `nmap` também não,
e do `http-robots.txt` ia só o último caminho de cada linha. Do `nikto`, nenhum. Da linha em que o `hydra` diz o
formulário que vai atacar, `http-post-form://loja.exemplo:80/conta/entrar:usuario=^USER^...`, ia só `conta`.

### Causa raiz

A leitura aceita um caminho no começo da linha, depois de um método ou no fim dela, e com a `/`. O `gobuster` deixou de
escrever a `/` na 3.8.1, de 27/08/2025, e a linha passou a começar por uma palavra comum, completada com espaços até o
`(Status: 200)`. O `nmap` põe um `|` antes do caminho, e o `nikto`, um `+` e às vezes um número, e os dois escrevem um
texto depois. Na linha do `hydra`, o que vem depois do `:` tem a forma de um usuário e uma senha, e o último nome do
endereço saía com eles.

### Como foi encontrado

Ao gravar a saída de ferramentas de verdade para os [testes da leitura](../../crates/wlbr/tests/reading/README.md).

### Impacto

De 37 formas de linha dessas ferramentas, tiradas de saídas gravadas e do código delas, 29 perdiam uma rota ou mais. O
defeito está em todas as versões publicadas até a `0.1.0-rc.4`.

### Correção

`addresses_on_the_screen_of_a_tool`, em `target/screens_of_tools.rs`, conhece a forma de cada linha, com o que vem antes
e depois do caminho. Uma palavra sem a `/` só entra com o `(Status: 200)` depois dela e com o alinhamento do `gobuster`,
que completa a palavra com espaços até 20 colunas. Por isso uma wordlist numa pasta continua sem ser lida.

A revisão recusou duas versões. A primeira não olhava o alinhamento: `Abc123 (Status: 200)`, que um programa de força
bruta pode escrever, ia para a lista. A segunda lia a linha do `hydra` de qualquer serviço, e em
`cisco-enable://(2 targets):23/Abc123` o que vem depois da porta pode ser uma senha. Agora ela só vale para `http`.

A tela do `ffuf` ficou de fora. Ela escreve a palavra testada e o resultado, e não diz se a palavra foi para o caminho
ou para uma senha: a linha de `-d "senha=FUZZ"` é igual. A senha achada iria para a lista.

### Verificação

`every_tool_output_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e
`the_screen_of_a_tool_is_read_from_a_file_and_from_a_folder`, em `crates/wlbr/src/target.rs`, falham sem o conserto.
`what_can_be_a_password_or_a_common_text_is_not_a_path`, em `target/screens_of_tools.rs`, guarda o que não pode entrar.
De 24 formas de linha com uma senha inventada, só passam mais as duas em que a ferramenta põe um caminho naquele lugar,
como `+ /Abc123: texto`, e 3 em cada 100 de uma em que o número de espaços coincide com o do `gobuster`.

Foram rodados o `gobuster` 3.8.2, o `nmap` 7.98, o `nikto` 2.1.5 e o `hydra` 9.6. As linhas das outras versões saíram do
código, e a do `nikto` com um número entre colchetes, como `+ [001436] /admin/:`, de uma leitura parcial dele, sem uma
saída que a mostre. Ela foi confirmada depois, no código da `main` do `nikto` de 2026-12-31.

**Lição:** uma ferramenta muda a saída dela numa versão pequena. Grave a saída com o número da versão, e confira a forma
no código da ferramenta antes de escrever a regra.

## O `wlbr target` perdia a rota de um log em colunas ao lado de uma senha

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `9c6dc248`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `10.0.0.5|usuario=ana&senha=Abc123|POST|/entrar/cliente|200`, nenhum nome ia para a lista, também com `;`, com `,` e
com a senha vazia. O mesmo valia para o corpo entre aspas numa tabela, como em
`10.0.0.5 | "usuario=ana&senha=" | POST | /entrar/cliente | 200`. Nas duas, a linha era apontada como senha. E de
`'POST /entrar/cliente' 200`, com aspas simples, ia só `entrar`, sem aviso.

### Causa raiz

O valor de um campo de senha acaba antes de uma requisição, e só `POST /entrar` contava como uma: `POST|/entrar`, com o
método e o caminho em colunas separadas, era tomado pelo resto da senha. A leitura das colunas, que acha essa rota,
recebia a linha já sem ela. Nas aspas simples, a que fecha ficava colada ao último nome, porque um endereço pode ter
uma, como em `/d'agua`, e o nome com uma aspa é descartado.

### Como foi encontrado

Ao medir o [conserto da senha vazia](#o-wlbr-target-perdia-a-rota-de-um-log-depois-de-uma-senha-vazia) com a mesma linha
lida com `senha=` e com `origem=`.

### Impacto

De 8.640 leituras de log em colunas, 2.294 perdiam uma rota que a mesma linha dá com outro nome de campo. De 3.456
linhas com a requisição entre aspas simples, 900 perdiam o último nome. O defeito está em todas as versões publicadas
até a `0.1.0-rc.4`: as anteriores à leitura de um log em colunas perdiam essas rotas também sem o campo de senha.

### Correção

`REQUEST`, em `target/field_values.rs`, reconhece também o método e o caminho em colunas, com ou sem aspas e espaços e
com o separador dobrado, como em `||`, e o caminho entre aspas depois do método, como o `gin` escreve. A senha
preenchida e colada à coluna do método continua apontada, em `is_glued_to_a_request`: antes, o aviso saía porque a rota
se perdia. A requisição entre aspas simples é lida como se as aspas fossem duplas, em `text_to_read`, se depois da que
fecha não vem uma letra nem um número.

A revisão recusou duas versões, que calavam o aviso de uma senha preenchida. A primeira só o mantinha com tudo colado, e
não com o método alinhado por espaços ou o caminho entre aspas. A segunda o perdia quando a senha começava por um sinal,
como em `senha=)Abc123|POST|/entrar`, que ela tomava por um campo vazio. Na primeira, também, em
`'POST /entrar'|'ana'|'Abc123/xyz'`, a troca das aspas ia até a última da linha, e um pedaço da senha entrava na lista.

### Verificação

`a_request_after_an_empty_password_keeps_its_path`, `a_password_glued_to_a_request_is_still_reported` e
`a_request_in_single_quotes_gives_the_whole_path`, em `crates/wlbr/src/target.rs`, falham sem o conserto.

- Das 8.640 leituras em colunas, nenhuma perde mais a rota. Das 3.456 linhas com aspas simples, 48 ainda perdem: são as
  que começam por um `nome=`, como `req='POST /entrar/cliente'`, lidas como uma linha de configuração.
- Em 120 mil linhas com senhas sorteadas, em 24 formas, nenhuma deixa um pedaço que não deixava antes. O aviso some em
  dois casos: quando a senha começa pelo mesmo separador do log, como em
  `10.0.0.5;usuario=ana&senha=;Abc123;POST;/entrar`, que é igual a um campo vazio, e na linha com a requisição entre
  aspas simples e sem a versão do HTTP, em que o endereço atravessava as colunas até a senha. Ela passa a ser
  lida como a de aspas duplas, que nunca teve esse aviso.

**Lição:** o que é lido em mais de um lugar tem de ser reconhecido em todos. A leitura de um log em colunas ganhou uma
forma nova de requisição, e a trava contra senhas continuou só com a antiga.

## O `wlbr target` não lia o XML do `nmap` e apontava à toa a linha do `hydra`

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `c4c4e802`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

Do arquivo do `-oX` do `nmap`, nenhuma rota ia para a lista, e um CPF, uma chave privada ou a senha de um endereço dele
podia não ser apontado. Do `http-robots.txt`, na saída normal, uma palavra comum no meio da linha, como em
`| /painel/ admin /conta/`, fazia perder as outras. E a linha em que o `hydra` diz o formulário que vai atacar era
apontada como senha por causa do `senha=^PASS^`, que só marca onde a senha entra.

### Causa raiz

O XML traz a saída de cada script numa linha só, com `&#xa;` no lugar das quebras, e a leitura é feita por linha. No
`robots.txt`, uma linha solta com uma palavra comum pode ser um texto ou uma credencial, e por isso era recusada: quem
diz que ali só há regras é a linha de cima, `http-robots.txt: 3 disallowed entries`, que a leitura não lembrava. Na do
`hydra`, o corpo do formulário vem depois de um `:`, como numa credencial, e `^PASS^` tinha a forma de uma senha.

### Como foi encontrado

Na revisão do [conserto da tela das ferramentas](#o-wlbr-target-perdia-as-rotas-da-tela-do-gobuster-do-nmap-e-do-nikto),
que os deixou escritos como limite.

### Impacto

Do mesmo teste do `nmap`, o `-oN` dava 12 nomes, e o `-oX`, nenhum. O defeito está em todas as versões publicadas até a
`0.1.0-rc.4`.

### Correção

`with_the_scripts_of_nmap_in_lines`, em `target/nmap_scripts.rs`, roda antes de toda a leitura: desfaz a linha do XML
nas da saída normal e guarda o número da original, para o aviso. Assim, a busca de senhas e a de chaves leem o mesmo que
leem no `-oN`. A linha que abre o `http-robots.txt` diz quantas regras vêm, e `lines_with_the_rules`, no mesmo arquivo,
conta as palavras até a linha que começa por `|_`: se são tantas, cada uma é uma regra, lida sozinha. Se a conta não
fecha, as linhas são lidas como antes, porque podem ser de outro script, com uma senha.
`with_the_form_of_hydra_as_a_query`, em `target/screens_of_tools.rs`, lê um formulário simples como uma query, sem as
marcas: os campos entram na lista de parâmetros, e uma senha ou um token de verdade nele é apontado. O corpo em JSON ou
em XML e o que tem um `:` ficam como antes, e a linha ainda pode ser apontada.

O relato passa também a dizer em que arquivos há palavras da tela do `ffuf`, que ficam de fora, e o que passar no lugar.

### Verificação

`the_xml_of_nmap_gives_the_names_of_the_normal_output`, em `crates/wlbr/tests/reading.rs`,
`a_word_in_the_rules_of_nmap_does_not_hide_the_others` e `a_form_of_hydra_only_with_marks_is_not_reported`, em
`crates/wlbr/src/target.rs`, falham sem o conserto. O XML e o `-oN` gravados do mesmo teste dão os mesmos nomes, e 9 mil
pares inventados, com senhas, chaves e certificados, os mesmos nomes e avisos. Só o `nmap` 7.98 e o `hydra` 9.6 foram
rodados.

**Lição:** quando um formato traz várias linhas numa só, desfaça-o antes de toda a leitura. A primeira versão deste
conserto o desfazia só na busca de endereços: a busca de chaves não via o `BEGIN`, e pedaços de um certificado iam para
a lista. E quando uma linha é ambígua sozinha, procure quem a explica: a de cima, o começo do arquivo ou o formato dele.

## O `wlbr target` não lia uma coleção do Postman e punha `:id` e `FUZZ` na lista

- **Data:** 2026-12-31
- **Severidade:** alta
- **Commit:** `36f04228`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De uma coleção do Postman, nenhuma rota escrita com `{{baseUrl}}` ia para a lista. Entravam `collection`, `json` e
`v2.1.0`, do endereço do esquema do próprio Postman. E de `/api/pedidos/:idPedido` e `https://loja.exemplo/FUZZ`,
`:idPedido` e `FUZZ` entravam como caminhos. De `https://{{sub}}.loja.exemplo/entrar/maria:Abc123`, e também com `{sub}`
ou `${sub}` no lugar, a senha ia para a lista sem aviso.

### Causa raiz

`{{baseUrl}}/api` não começa por `http://` nem por `/`: não era lido, nem contado entre os caminhos que não deram nome,
que só olham o que começa por `/` ou por `${...}/`. Os nomes eram limpos um a um, pela forma, e `:` e `$` são aceitos
num caminho: nada sabia que ali estava o lugar de outro valor. E as travas de senha não reconheciam um site com chaves
no nome.

### Como foi encontrado

Numa revisão dos formatos que um teste costuma juntar, com uma coleção inventada.

### Impacto

Quem passava uma coleção recebia uma lista quase vazia, sem aviso. O defeito está em todas as versões publicadas até a
`0.1.0-rc.4`.

### Correção

`target/templates.rs` reúne o que se escreve num endereço para outro valor entrar no lugar.
`with_a_site_in_place_of_a_variable` troca a variável por um site inventado, antes da leitura, e a linha passa pelas
mesmas regras das outras, com os mesmos limites. Se a variável é só um pedaço do nome do site, ela vira a palavra
`variable`, e o domínio escrito fica, para o `--host`. `segment_of_a_route` diz se um pedaço do caminho é um nome, um
parâmetro ou uma variável, e `is_a_word_of_a_fuzzer`, se é o `FUZZ`. Os endereços do Postman não dão nome, e uma chave
neles, como a de `?access_key=`, continua apontada.

### Verificação

`a_variable_is_read_like_the_site_in_its_place`, `a_variable_in_place_of_the_site_enters_with_the_host`,
`a_parameter_of_a_route_goes_to_the_list_of_parameters` e `a_mark_that_is_not_in_a_route_gives_no_name`, em
`crates/wlbr/src/target.rs`, falham sem o conserto, e a coleção `postman-2.1-colecao.json` está entre as saídas
gravadas. Ela foi escrita à mão, e nenhuma exportada do programa foi lida.

**Lição:** um formato novo entra pela leitura que já existe. Trocar a variável por um site deixou todas as travas de
senha valendo sem uma regra a mais. E tirar um site da lista não é deixar de ler a linha: a primeira versão deste
conserto calava também o aviso de uma chave num endereço do Postman.

## O XML do Burp em base64 perdia os campos dos formulários e as senhas

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `9f3c2d03`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

Do XML do "Save items" do Burp com as mensagens em base64, só as URLs eram aproveitadas. Os campos de um formulário não
iam para a lista de parâmetros, a senha dele não era apontada, e o `Referer` e o `Location` não davam rotas. Sem o
base64, numa pasta, o arquivo com uma imagem no começo era pulado, e o relato dizia só que ele não era texto.

### Causa raiz

A leitura é por linha, e a mensagem em base64 é uma linha só, sem nada que pareça uma URL ou um campo. E um arquivo de
uma pasta é tomado por binário se há um byte zero nos primeiros 8 mil: a imagem de uma resposta põe um ali.

### Como foi encontrado

Numa conferência dos formatos que um teste costuma juntar, com um histórico inventado.

### Impacto

O mesmo histórico dava duas listas, conforme a opção marcada ao salvar, e com o base64 a senha de um formulário passava
sem aviso. Ela não ia para a lista. O defeito está em todas as versões publicadas até a `0.1.0-rc.4`.

### Correção

`with_the_messages_of_burp`, em `target/burp.rs`, troca antes da leitura cada mensagem em base64 pelo texto dela e
guarda o número da linha do arquivo. O corpo que não é texto é pulado nas duas formas, e num formulário, só o arquivo
enviado que não é texto. Uma mensagem cortada acaba onde a próxima começa. `looks_like_text` aceita o arquivo que começa
por `<` e diz a versão do Burp.

### Verificação

`the_history_of_burp_gives_the_same_with_and_without_base64`, em `crates/wlbr/tests/reading.rs`, e
`target_reads_a_history_of_burp_with_an_image_in_a_folder`, em `crates/wlbr/tests/target.rs`, falham sem o conserto. O
XML foi escrito por um script, e nenhum que tenha saído do Burp foi lido.

**Lição:** o mesmo dado em duas formas pede um teste que compare as duas. Só a forma sem o base64 tinha um teste, e a
outra não era lida por nenhum. E um byte estranho não faz de um texto um binário: a primeira versão deste conserto
pulava a página inteira por causa de um só, e com ela a senha.

## A rota com acento na saída do `nmap` virava um nome cortado

- **Data:** 2026-12-31
- **Severidade:** média
- **Commit:** `00ce376f`
- **Versão:** `0.1.0-rc.5`

### O que aconteceu

De `|   /usu\xC3\xA1rios/: Pasta`, do script `http-enum` do `nmap`, a lista ficava com `usu`, que não existe no alvo, no
lugar de `usuários`. De `/entrar?senha=\xC3\xA7Abc1/x`, a senha não era apontada, e com o acento era.

### Causa raiz

O `nmap` troca todo byte fora do ASCII que se imprime por `\x` e dois algarismos, em `escape_for_screen` e
`protect_xml`, do `output.cc` dele. Um endereço, na leitura, acaba numa barra invertida.

### Como foi encontrado

Na revisão da leitura do XML do `nmap`, ao conferir no código dele como um acento é escrito.

### Impacto

Toda rota com acento achada pelo `nmap` entrava cortada, sem aviso, e a que começa pelo acento, como `/área/`, não
entrava. Nas versões publicadas, até a `0.1.0-rc.4`, isso acontece com uma URL inteira, como a do redirecionamento no
`http-title`, e com o último caminho de cada linha do `http-robots.txt`: o resto dos scripts elas não leem.

### Correção

`with_the_letters`, em `target/nmap_scripts.rs`, desfaz os bytes antes da leitura, nas linhas que começam por `|` e nas
dos elementos do XML do `nmap`. Os bytes de um caractere de controle, como `\x1B`, ficam como estão.

### Verificação

`a_letter_that_nmap_writes_as_bytes_is_undone`, em `crates/wlbr/src/target/nmap_scripts.rs`, e
`a_letter_written_as_bytes_by_nmap_is_read_like_the_letter`, em `crates/wlbr/src/target.rs`, falham sem o conserto.
Nenhuma saída do `nmap` com acento foi gravada: a forma foi lida no código dele.

**Lição:** ao ler a saída de uma ferramenta, veja no código dela o que ela faz com um caractere que não é ASCII. Um
exemplo só com letras comuns não mostra isso.

## A senha depois de um endereço com query ia para a lista

- **Data:** 2027-01-01
- **Severidade:** alta
- **Commit:** `5e218c1b`
- **Versão:** `0.1.0-rc.6`

### O que aconteceu

De `https://loja.exemplo/entrar?id=10:ana.x:Abc&Xyz12`, uma linha de lista vazada, `Xyz12` ia para a lista de
parâmetros, sem aviso, também numa pasta. Acontecia o mesmo com `;`, `|` ou `,` no lugar do `:`, e com o usuário antes
de um endereço sem caminho, em `ana.x:https://loja.exemplo?id=10:Abc&Xyz12`. De `https://loja.exemplo/entrar?sair:Abc123`, a senha ia
inteira, como o parâmetro `sair:Abc123`. Sem query, com um `;jsessionid=A1B2C3` no endereço, ia o pedaço depois de uma
`/`: de `ana.x:https://loja.exemplo/entrar;jsessionid=A1B2C3:Abc1/xyz`, `xyz`.

### Causa raiz

Três partes tomavam o que vem depois do endereço pelo que aquilo costuma ser num endereço comum:

- todo `:` depois de um `=` era parte do valor do parâmetro, por causa de `?ordem=nome:cidade:asc`, e a busca por uma
  credencial parava ali. O `&` da senha começava, então, um parâmetro novo;
- um nome de parâmetro pode ter um `:`, como os do JSF, em `?form:dados:cpf=1`, e valia o mesmo sem o `=`;
- o `;jsessionid=A1B2C3` era lido como uma coluna, e a senha, procurada depois do separador errado.

### Como foi encontrado

Na leitura do texto da `0.1.0`, ao medir de novo as formas que a página da lista do alvo dava como limite. A página dizia
que a credencial no valor de um parâmetro passava sem aviso, e não dizia que um pedaço da senha ia para a lista. A do
parâmetro sem valor, a pior das três, foi achada na revisão do conserto.

### Impacto

De cada 100 senhas, passavam de 1 a 3 com um valor na query ou com o `;jsessionid=`, e de 39 a 46 depois de um parâmetro
sem valor. Uma senha de lista vazada podia ir nos pedidos do `ffuf` ao alvo. O defeito está em todas as versões
publicadas até a `0.1.0-rc.5`.

### Correção

`passwords_of_logins_after_a_query`, em `target/logins_after_a_query.rs`, acha o usuário dentro do valor ou antes do
endereço e toma o resto por uma senha, se depois de um `&` tem um pedaço sem `=` que não é uma palavra. Depois de um
parâmetro sem valor, toma por senha o que não tem a forma de uma rota. `PARAMETER_OF_A_PATH`, em
`target/credentials.rs`, faz do `;nome=valor` uma parte do endereço. Nas linhas em volta do `grep -C`, o usuário passou a
ser procurado também depois do nome do arquivo.

Duas versões foram recusadas na revisão. A primeira tomava por senha todo nome que não fosse feito de palavras, e um
parâmetro comum do JSF, `form:painel:j_idt45_input`, não passava: sumiam ele e os seguintes, com um aviso de senha. Ela
tirava também o `_embed` do WordPress e, de uma linha com duas URLs sem espaço entre elas, a segunda inteira. A segunda
deixava passar a senha inteira em `?sair:maria:Flamengo2024;ip=10.0.0.5`, porque o `=` da outra coluna a fazia parecer um
nome, perdia rotas entre crases num JavaScript e lia uma linha enorme em tempo que crescia ao quadrado. A regra pelo nome
ficou só para o que tem dois `:` e uma letra logo depois de um número.

### Verificação

`every_line_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, e os testes de `target/logins_after_a_query.rs`,
`the_password_is_the_word_after_the_address_of_a_user`, em `target/leading_users.rs`, e
`a_parameter_of_the_path_is_part_of_the_address`, em `target/secrets.rs`, falham sem a parte do conserto que cada um
cobre. Em 1 milhão de linhas de código público e 190 mil endereços inventados com query, a leitura é a mesma, e nenhuma
de 408 formas de senha medidas antes piorou. O que ainda passa está em
[as senhas que ainda podem ir para a lista](../guide/target-list-measurements.md#as-senhas-que-ainda-podem-ir-para-a-lista).

**Lição:** "passa sem aviso" não diz se a senha vai ou não para a lista. Um limite escrito na página diz as duas coisas,
com o número medido. E as linhas inventadas para achar um nome perdido não podem vir só de quem escreveu a regra: as da
primeira versão só tinham um nome do JSF, sem número, e nada do WordPress, e a perda não apareceu.

## O acento no log do nginx e do Apache escondia a senha da linha

- **Data:** 2027-01-01
- **Severidade:** alta
- **Commit:** `64bb143b`
- **Versão:** `0.1.0-rc.7`

### O que aconteceu

De `GET /servi\xC3\xA7os/entrar?usuario=ana&senha=Abc123`, numa linha de log, a lista ficava com `servi`, que não existe
no alvo, e a senha não era apontada. Um CPF depois do acento também não era. De `GET
/login/maria.silva:cora\xC3\xA7ao2024`, um pedaço da senha, `maria.silva:cora`, ia para a lista sem aviso, também numa
pasta.

### Causa raiz

O nginx e o Apache trocam por `\x` e dois algarismos todo byte fora do ASCII. Um endereço, na leitura, acaba numa barra
invertida: o resto deixava de ser parte dele, e com ele os parâmetros.

### Como foi encontrado

O nome cortado foi visto ao consertar [o mesmo defeito na saída do
`nmap`](#a-rota-com-acento-na-saída-do-nmap-virava-um-nome-cortado) e ficou numa issue. Ela dizia que a senha "pode
deixar de ser apontada", e não que um pedaço ia para a lista. Isso só foi medido na leitura do texto da `0.1.0`.

### Impacto

No formato `combined` e num log separado por `|`, nenhuma senha de parâmetro depois do acento era apontada. Num caminho
sem o site, sozinho na linha ou num log separado por `;`, ela já era. Um pedaço da senha ia para a lista num login do
caminho ou da query, se o que vinha antes do acento tinha a forma de uma rota: só letras, um número de até três dígitos
ou com cara de ano, ou uma versão. Um navegador codifica o acento, e no formato comum do log ele fica `%C3%A7`, que já
era lido. Mas um log com o caminho já decodificado, como o `$uri` do nginx e o `%U` do Apache, escreve `\xC3\xA7` para
qualquer acento. Pelo código, o defeito existe desde a `0.1.0-rc.2`: nas duas primeiras versões, um endereço não acabava
na barra.

### Correção

`with_the_letters_of_a_log`, em `target/bytes_in_a_log.rs`, desfaz os bytes antes de toda a leitura. Os que formam uma
letra em UTF-8 são desfeitos em qualquer lugar, porque não podem ser outra coisa. Um byte sozinho, como `\xE7`, pode ser
também o começo de um usuário do Windows, como em `LOJA\xe7ana`, e só é desfeito na requisição, onde quem o escreveu foi
o servidor.

Três versões foram recusadas na revisão:

- a primeira tirava a regra que já existia para o `nmap`, e uma rota dele com um acento em Latin-1 voltava a sair
  cortada;
- as duas primeiras tentavam separar o byte da conta do Windows pelo `:` da senha. Com outro sinal depois, a conta
  virava um caminho: de `/entrar;LOJA\xfelipe/Abc123`, a senha passava a ir para a lista;
- as três desfaziam também a aspa e a barra, `\x22` e `\x5C`. A barra é a de uma conta, e sem ela a de
  `LOJA\x5Cmaria/Abc123` deixava de ser reconhecida: na terceira, bastava o site ter uma porta. A aspa e a barra ficaram
  como estavam, e são um limite.

### Verificação

`a_letter_written_as_bytes_in_a_log_is_read_like_the_letter`, em `crates/wlbr/src/target.rs`, e
`every_line_is_read_as_recorded` e `every_tool_output_is_read_as_recorded`, em `crates/wlbr/tests/reading.rs`, falham
sem o conserto. O último lê quatro logs gravados pelo nginx 1.28.3 e pelo Apache 2.4.72. Em 300 mil leituras de linhas
sorteadas, nenhuma conta do Windows fora de uma requisição mudou, e nenhum aviso se perdeu, a não ser os que a mesma
linha com a letra também não tem.

**Lição:** um defeito que corta o nome corta também o aviso. Ao registrar um, meça o que acontece com uma senha na mesma
linha antes de dizer a severidade. E, quando o mesmo texto pode ser duas coisas, é melhor achar o lugar em que só pode
ser uma do que adivinhar pelo que vem depois. O que não estava na issue entrou no conserto sem ser medido à parte, e foi
de onde veio a última regressão.
