# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` deixa fora da lista a senha de uma conta do Windows, como `LOJA\maria:senha`, numa coluna,
  e a de `.\maria:senha` sozinha na linha. Ele lê também as rotas de um log em colunas em que o caminho vem logo depois
  do método, como o do Gin, a que vem entre colchetes depois de uma senha vazia e o último nome de um caminho seguido de
  uma barra vertical sem espaço, que se perdiam. Uma linha enorme com o mesmo trecho repetido não leva mais segundos,
  uma imagem como `logo@2x.png` não é mais apontada como e-mail, um `.wav`, um `.avi` ou um `.tiff` não entra mais na
  lista, o código de um anúncio, como o `gclid`, não é mais apontado como token, e uma saída com cor é lida como a sem
  cor. As rotas da tela do `gobuster`, do `nmap`, também no XML dele, e do `nikto` entram na lista, e as de um log em
  colunas ao lado de uma senha e as de uma coleção do Postman também, e o XML do Burp em base64 é lido como o outro. O
  relato tem um aviso para cada tipo de dado, com a senha primeiro, e diz quantos caminhos entre aspas não deram nome.
  Uma página nova diz como usar as listas num teste e quanto elas acharam em três sistemas instalados. Os pacotes trazem
  a licença do `compiler-builtins` e, no Linux, a da `libunwind`, duas partes que vêm com a biblioteca padrão do Rust.

## Alterado

### O relato do `wlbr target` tem um aviso para cada tipo e diz o que não deu nome

Documento, e-mail, conta, senha e chave privada saíam num aviso só, e era preciso abrir cada linha para saber qual era.
Agora cada tipo tem o seu, com a senha e a chave privada primeiro. O relato diz também quantos caminhos entre aspas não
deram nome e, sem o `--host`, de que sites vieram os nomes.

**Por quê.** Uma senha se perdia no meio de centenas de e-mails. Uma especificação de API numa linha só dava "2 URLs
lidas, 0 linhas sem URL", e as rotas dela sumiam sem aviso. E os nomes de sites de terceiros entravam na lista sem que o
relato dissesse.

**Como funciona.** Uma linha com mais de um tipo aparece uma vez, no mais grave. O que tem cara de credencial passou na
frente de token e telefone: `+5511999998888/Abc123` saía junto com os tokens, e agora sai como credencial. Os limites
são 100 linhas por arquivo para senha, chave privada, documento e e-mail, cada um com os seus 100, e 10 para os outros.

Cada nome perdido conta uma vez, no primeiro arquivo em que aparece, e o relato mostra os 10 arquivos com mais deles,
com as linhas. O caminho não aparece, porque pode ter uma senha. O nome de um site só aparece se está numa linha sem
aviso e sem `@`, escrito como numa URL, e se não tem cara de documento, telefone ou token, porque um pedaço de senha
pode ser lido como site. Os outros são só contados.

O que vem antes do `@` de um endereço, sem senha, sai como senha se parece um token, como em
`https://<token>@git.exemplo/loja.git`, ou se a linha é uma configuração com um `redis://`, como
`REDIS_URL=redis://Abc123@cache.exemplo`.

**Onde está.** `SensitiveData` e `find_sensitive_data`, em `crates/wlbr/src/target.rs`, `target/lost_paths.rs`,
`target/sites_of_the_names.rs` e `describe_reading_of`, em `bin/wlbr/target.rs`.

**Limites.** Um caminho sem aspas que não deu nome não é contado, nem um que não começa por `/`, como `"api/pedidos"`,
nem uma rota que comece por uma pasta do sistema, como `/opt/out`. Uma linha com um e-mail e algo com cara de credencial
aparece só como e-mail. O nome de um arquivo sai como ele é, mesmo com um CPF, e o de uma pessoa num domínio aparece
entre os sites. O relato não diz a porcentagem de linhas sem URL, porque ela engana: a tela do `feroxbuster` tem 92% das
linhas sem URL e é lida certa.

**Testes.** Treze da regra na biblioteca, três do programa e o tipo de cada um dos 563 casos da leitura gravada. Em 1,3
milhão de linhas de código público e inventadas, nenhum nome muda e nenhum aviso some, e 14 linhas inventadas com uma
senha que não era apontada ganharam o aviso. Em 300 mil logins inventados, com senhas difíceis e o `@` escrito de cinco
jeitos, nenhum pedaço de senha nem usuário aparece como site.

**Para quem usa:** o relato do `wlbr target` separa senha, chave privada, credencial, token, CPF ou CNPJ, e-mail e
telefone, diz quantos caminhos entre aspas não deram nome e, sem o `--host`, de que sites vieram os nomes. As frases
mudaram: ajuste um script que as leia.

## Corrigido

### O `wlbr target` punha na lista a senha de uma conta do Windows depois de um caminho

De `/entrar;LOJA\maria:Abc123`, `maria:Abc123` ia para a lista em 36 de cada 100 senhas, sem aviso, também numa pasta. O
mesmo valia com `|` ou `,` no lugar do `;`, com outra coluna no meio, com um sinal ou um `login=` antes da conta, e com
`.\maria:Abc123` e `10.0.0.5\maria:Abc123`, as contas de uma máquina. Num arquivo passado direto, passava também a senha
das duas últimas sozinhas na linha, a de `200;LOJA\maria:Abc123` e a de `loja.exemplo/entrar;LOJA\maria:Abc123`.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele, com o nome da
conta.

**Como funciona.** Cada coluna da linha passa por mais uma pergunta: isto é um domínio, uma `\`, um usuário, um `:` e
uma senha? Se é, a conta e a senha saem da lista, e a linha é apontada, se delas saía um nome. O que vem depois do `:`
não é uma senha se é um número de linha, um método como `GET`, uma URL ou um `nome=/caminho`, como na saída do `rg` e do
`findstr`. Se o usuário pode ser um arquivo, como `svc.sql`, ou se há mais de uma `\`, como em
`App\Controller\Painel:index`, só sai o que não tem a forma de uma rota. A trava que já olhava a linha inteira continua,
e ainda tira essa classe quando ela está sozinha na linha.

**Onde está.** `account_with_a_password`, em `crates/wlbr/src/target/windows_accounts.rs`, chamada por
`windows_account_in`, em `target/secrets.rs`, para cada coluna que `logins_in_columns` separa.

**Limites.** Uma classe com um nível só, como `App\Kernel:boot`, tem a mesma forma de uma conta e sai, com aviso. Sai
também a rota depois de um arquivo com uma extensão que o comando não conhece, como em `/entrar;src\Painel.cs:pedidos`,
e, depois de qualquer arquivo, o nome da pasta, se o texto junta letras e números, como o `web` de
`/entrar;loja\web\painel.php:api2/pedidos`. Continua passando a senha que começa por `/`, a que é um número de até três
dígitos ou com cara de ano, a que tem a forma de uma rota, se o usuário parece um arquivo ou vem depois de duas `\`,
como em `/entrar;LOJA\svc.sql:flamengo`, e a que vem depois de uma `\`, como em `/entrar;maria.silva\Abc123`.

**Testes.** Unitários em `target/windows_accounts.rs` e `target/secrets.rs` e as linhas guardadas de `tests/reading`.
Com 2.000 senhas em cada uma de 24 formas de linha com uma conta do Windows, passam até 1,4 em cada 100, e menos de uma
na maioria. Nenhuma das 514 formas medidas antes piorou, nem as 71 gravadas de ferramentas. Nenhum nome se perde nos 38
mil termos das listas deste projeto, em 580 mil linhas de código público, em 185 mil da saída do `grep` em arquivos
públicos nem em 200 mil inventadas de log, de CSV e de URLs. De 60 mil linhas inventadas com caminhos do Windows e
classes em colunas, 95 perdem algum nome num arquivo passado direto, e 37 delas também numa pasta.

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de uma conta do Windows, como `LOJA\maria:senha`, numa
coluna, e a de `.\maria:senha` e `10.0.0.5\maria:senha` sozinhas na linha, e aponta a linha, se dela saía um nome. A
senha que começa por uma barra e a que é um número curto ainda podem entrar: leia a lista antes de usá-la. Uma lista
feita com uma versão anterior a partir de linhas assim pode ter senhas: gere-a de novo.

### O `wlbr target` perdia o nome que vem antes de uma barra vertical

De `/painel/entrar|200` e de `https://loja.exemplo/painel/entrar|200`, `entrar` não ia para a lista, e nada avisava. Com
`;` no lugar do `|`, com um espaço antes dele ou com uma query, ia.

**Por quê.** De um arquivo com o caminho e o código de resposta separados por `|`, a lista perdia a última pasta de cada
rota.

**Como funciona.** O primeiro `|` depois de um caminho ou de uma URL encerra o nome, como o `;`. Ele fica como estava
quando o que vem antes pode ser uma credencial: sem o `https://` e sem a `/` do começo, como em `maria/Abc123|200`, e
com um `:`, um `;` ou uma `,` no caminho. Numa query também.

**Onde está.** `with_a_semicolon_after_the_address` e `ends_with_a_name`, em `crates/wlbr/src/target/urls.rs`.

**Limites.** Por causa dessa trava, `entrar` continua fora em `loja.exemplo/painel/entrar|200`, e `itens`, em
`/api/:clienteId/itens|200`. Uma senha no lugar de uma pasta, como em `/conta/Abc123|200`, passa agora em 40 de cada
100, como já passava em `/conta/Abc123`.

**Testes.** Unitários em `target/urls.rs` e as linhas guardadas de `tests/reading`. De 180 formas de linha com senha e
um `|`, um `;` ou nenhum dos dois, só passam mais as que têm a senha no lugar de uma pasta. As 514 formas medidas antes
e as 71 gravadas de ferramentas ficam iguais. Nenhum nome se perde nos 38 mil termos das listas deste projeto, em 580
mil linhas de código público nem em 200 mil inventadas de log, de CSV e de URLs, e em quase 2 mil destas volta algum.

**Para quem usa:** o `wlbr target` lê o nome que vem antes de uma barra vertical sem espaço, como o `entrar` de
`/painel/entrar|200`. Se você montou uma lista a partir de um arquivo assim, gere-a de novo: ela pode ter perdido rotas.

### O `wlbr target` perdia as rotas de um log em colunas

De `10.0.0.5|GET|/painel/entrar|200`, nada ia para a lista, e nada avisava. O mesmo valia com `,`, com aspas, com
espaços em volta do separador e com uma hora antes do método. Com `;`, a linha só era lida se o arquivo fosse passado
direto, e com `--host loja.exemplo` a rota de `loja.exemplo;GET;/painel;200` ficava de fora, como se fosse de outro
site.

**Por quê.** A lista do alvo recomenda passar a pasta do teste. Quem tinha nela um log assim, como o do Gin, um CSV do
Excel ou um `log_format` do nginx feito à mão, perdia todas as rotas dele.

**Como funciona.** A linha é separada por `;`, `|` ou `,`, e a coluna que começa por `/` logo depois de um método, como
`GET`, é o caminho, até a primeira `,`, `;` ou `|` dentro dela, porque o que vem depois pode ser um usuário e uma senha.
Se a coluna seguinte começa por `?` e tem um `=`, é a query dele. Se ela também começa por `/` e não tem espaço, uma das
duas pode ser uma senha, e nada é acrescentado. O que já era lido não muda: o caminho só é acrescentado se traz um nome
que a linha ainda não dava. A rota entra como um caminho sem site, que o `--host` não descarta.

**Onde está.** `path_in_columns`, em `crates/wlbr/src/target/columns_of_a_log.rs`, chamada por `add_the_path_of_a_log`,
em `target/urls.rs`.

**Limites.** Um log sem o método, ou com outra coluna entre ele e o caminho, continua de fora. Sem o método, a mesma
linha pode ser `ip|usuário|senha`, ou trazer um arquivo do servidor, como `/var/www/index.php`. O site de outra coluna
não é olhado, e a rota de `outro.exemplo|GET|/conta|200` entra também com o `--host`. Uma senha que começa por `/` na
coluna depois de um método, como em `10.0.0.5|POST|/Abc123|401`, vai para a lista em 47 de cada 100, também numa pasta:
a linha é igual à de um log.

**Testes.** Unitários em `target/columns_of_a_log.rs`, `target/urls.rs` e `target.rs`, as linhas guardadas de
`tests/reading` e a saída em CSV do `nikto`, que passa a ser lida. De 1.097 formas de linha com senha, a maioria em
colunas, só passam mais as que têm a senha no caminho depois de um método, ou na query dele. As 514 formas medidas antes
e as 71 gravadas de ferramentas ficam iguais. Nenhum nome se perde nos 38 mil termos das listas deste projeto, em 580
mil linhas de código público, em 185 mil da saída do `grep` em arquivos públicos nem em 315 mil inventadas.

**Para quem usa:** o `wlbr target` lê as rotas de um log separado por `|`, `;` ou `,`, também numa pasta, se o caminho
vem logo depois do método, como em `10.0.0.5|GET|/painel|200`. Se você montou uma lista a partir de um log assim, gere-a
de novo: ela pode ter perdido as rotas dele. Uma senha que começa por uma barra, nessa coluna, também entra: leia a
lista antes de usá-la.

### O `wlbr target` levava segundos numa linha enorme com o mesmo padrão repetido

Com `a/b.c:1:2:3x;` repetido até 200 mil caracteres, como num arquivo gerado sem quebra de linha, o `wlbr target` levava
6,5 segundos num arquivo passado direto. Também numa pasta, um caminho cheio de `%3A` levava 2 segundos em só 40 mil
caracteres, e muitas senhas seguidas de uma URL, mais de 10 em 200 mil. O tempo quadruplicava a cada vez que a linha
dobrava.

**Por quê.** Quem passa a pasta do teste não escolhe o que tem nela, e um arquivo assim parecia travar o comando.

**Como funciona.** Três buscas voltavam ao começo da linha, ou iam até o fim dela, a cada `:` ou a cada senha. A do
endereço antes de uma credencial e a que reconhece uma linha de código anotam uma vez, e só se precisarem, onde estão os
sinais que procuram. A do fim de um nome e a do fim de uma senha param no primeiro sinal que as encerra. A conferência
de um documento deixa de olhar duas vezes o texto que não tem `%`. O que é lido não muda.

**Onde está.** `SignPositions`, em `crates/wlbr/src/target/credentials.rs`, `length_of_a_name` e `is_code_in_a_file`, em
`target/passwords_in_paths.rs`, `end_without_quotes`, em `target/field_values.rs`, e `is_true_raw_or_decoded`, em
`pii.rs`.

**Limites.** O tempo ainda cresce com o tamanho da linha: uma de 200 mil caracteres com um acento a cada dois leva um
segundo. Uma linha enorme de texto comum já era rápida, e continua.

**Testes.** Três unitários com entradas de 400 mil caracteres a 2,6 milhões, que a versão anterior não termina em 45
segundos. Cada função mudada dá a mesma resposta da anterior em 4,5 milhões de textos sorteados. De 40 mil combinações
de pedaços repetidos, nenhuma cresce mais com o quadrado do tamanho.

**Para quem usa:** o `wlbr target` não demora mais numa linha enorme em que o mesmo trecho se repete, como a de um
arquivo gerado. A lista não muda.

### O `wlbr target` tomava por e-mail uma imagem como `logo@2x.png`

`https://loja.exemplo/img/logo@2x.png` era apontado como e-mail, e `/npm/swiper@latest/swiper.js`, como conta. O relato
mostrava num aviso só as 100 primeiras linhas de cada arquivo com um documento, um e-mail, uma conta ou uma senha: com
120 imagens assim antes dela, a linha com `?senha=Abc123` não aparecia.

**Por quê.** Num site que usa imagens com `@2x` no nome, o aviso que serve para achar uma senha enchia delas.

**Como funciona.** Antes da busca, o comando troca por um `+` o `@` seguido de uma densidade, como `2x` e `1.5x`, se
depois dela vem a extensão de uma imagem, com ou sem o hash que o webpack e o Vite põem no meio. Faz o mesmo com o
`@latest`. O `+` não junta os números dos dois lados, e o resto do texto é conferido como antes: `ana@2x.com`,
`suporte@intranet`, `fotos/ana@loja.exemplo.png` e `529.982.247-25@2x.png` continuam apontados. A busca de dado pessoal
do `verify` e do `combine` não mudou.

**Onde está.** `without_marks` e `ends_with_a_mark`, em `crates/wlbr/src/target/marks_after_an_at_sign.rs`, e
`find_sensitive_data` e `IMAGE_EXTENSIONS`, em `target.rs`.

**Limites.** Uma conta num servidor chamado `latest`, como `ana@latest`, não é mais apontada. Ainda são apontados à toa
outra versão que começa por uma letra, como `vue@next` e `loja@main`, um arquivo com a versão no nome, como
`jquery@3.7.1.min.js`, `sprite@2x.json`, `logo@2x.min.png` e `logo@2x.png:200`. A regra não foi medida com as imagens de
um site de verdade.

**Testes.** Seis da regra na biblioteca, um do programa, com 120 imagens antes da senha, e sete linhas na leitura
gravada. Em 900 mil linhas sorteadas, nenhum nome novo entra na lista, e em 120 mil com um documento, um e-mail ou uma
conta perto do `@`, nenhum aviso deles se perde.

**Para quem usa:** uma imagem como `logo@2x.png` e um pacote como `swiper@latest` não aparecem mais como e-mail ou conta
no relato do `wlbr target`, e uma senha não fica escondida atrás deles.

### Um `.wav`, um `.avi` ou um `.tiff` dava nome para a lista do `wlbr target`

De `https://loja.exemplo/som/abertura.wav`, `abertura.wav` ia para a lista. O nome de uma imagem, de um áudio e de um
vídeo não serve para o fuzzing, e os dos outros formatos comuns já ficavam de fora. Agora só entra a pasta, `som`.

**Onde está.** `IMAGE_EXTENSIONS` e `OTHER_STATIC_EXTENSIONS`, em `crates/wlbr/src/target.rs`.

**Limites.** Formatos menos comuns, como `.tif`, `.mov` e `.ogg`, ainda dão nome.

**Testes.** `static_files_leave_and_their_folders_stay` passou a cobrir os três, e a leitura gravada tem uma linha com
um `.wav`.

**Para quem usa:** arquivos `.wav`, `.avi` e `.tiff` saem da lista do `wlbr target`, como os outros formatos mais comuns
de imagem, som e vídeo.

### O código de um anúncio escondia um token de verdade no relato do `wlbr target`

De `https://loja.exemplo/oferta?gclid=...`, o valor era apontado como token. O relato mostrava num aviso só as 10
primeiras linhas de cada arquivo com um token ou um telefone: com 300 URLs de uma campanha antes dela, a linha com
`?token=...` não aparecia.

**Por quê.** O Google, a Meta e outros põem um código comprido na URL de cada clique, e ele tem a mesma forma de um
token. Não dá acesso a nada, e repetido em centenas de URLs ocupa o aviso inteiro.

**Como funciona.** Antes da busca de token e de telefone, o comando apaga o valor de dez parâmetros: `gclid`, `gbraid`,
`wbraid`, `srsltid`, `_gl` e `gad_campaignid`, do Google, `fbclid`, da Meta, `msclkid`, da Microsoft, `ttclid`, do
TikTok, e `li_fat_id`, do LinkedIn. O `gad_campaignid` é o número da campanha, que com 10 dígitos quase sempre parece um
telefone. Vale também depois de um `#`, com o parâmetro sozinho na linha e na URL codificada dentro de outra, uma ou
mais vezes. O resto da URL é conferido como antes, e um e-mail, um CPF ou uma senha nela é apontado, mesmo no valor de
um deles.

**Onde está.** `PARAMETERS_OF_ADS` e `without_codes_of_ads`, em `crates/wlbr/src/target/codes_of_ads.rs`,
`find_sensitive_data`, em `target.rs`, e `value_of_a_setting`, em `target/urls.rs`.

**Limites.** Um token ou um telefone posto no valor de um desses parâmetros não é apontado. O código de outros serviços,
como o `_hsenc`, do HubSpot, ainda é, e um número de campanha em outro parâmetro também, quando parece um telefone.
Cerca de um em cada cem números de campanha com 11 dígitos passa por acaso na conta do CPF. Os códigos dos testes são
inventados: a regra não foi medida com URLs de uma campanha de verdade.

**Testes.** Quatro da regra na biblioteca, um do programa, com 300 URLs antes do token, e cinco linhas na leitura
gravada. Em 450 mil linhas sorteadas, a lista não muda.

**Para quem usa:** o código de um anúncio, como o `gclid` do Google e o `fbclid` da Meta, não aparece mais como token no
relato do `wlbr target`, e um token de verdade não fica escondido atrás dele.

### O `wlbr target` perdia a rota de um log depois de uma senha vazia

De `usuario=ana senha= [POST /entrar/cliente] 200`, nada ia para a lista, e a linha era apontada como senha. O mesmo
valia com `(` no lugar do `[`, com `request=[POST /entrar/cliente]` e com uma tabulação ou dois espaços depois do
método. A `0.1.0-rc.2` dava essas rotas.

**Por quê.** Num log de login que grava a senha vazia e põe a requisição entre colchetes, ou separa as colunas com
tabulação, sumia a rota de cada linha com a senha vazia.

**Como funciona.** O valor de um campo de senha sem aspas acaba no sinal que vem logo antes de uma requisição, como
`POST /entrar`, com qualquer espaço entre o método e a rota. O que está antes do sinal continua sendo a senha: de
`[senha=Abc123][POST /entrar/cliente]`, a rota entra e a linha é apontada. Vale também para o campo de uma chave, como
`api_key=`.

**Onde está.** `REQUEST` e `is_glued_to_a_request`, em `crates/wlbr/src/target/field_values.rs`, e `secrets_in_fields`,
em `target/secrets.rs`.

**Limites.** Um caminho sem o método no fim da linha, como em `"usuario=ana&senha=" /entrar/cliente`, continua de fora,
com aviso: ele tem a mesma forma de uma senha que começa por `/`. O que vem entre a senha vazia e a requisição, como o
`request` de `senha= request=[POST /entrar]`, é apontado como senha, mas a rota entra. Uma senha que tem um método, um
espaço e uma `/` vai para a lista, quase sempre sem aviso: `POST /Abc123` já ia, e agora vão também `!POST /Abc123` e a
que tem dois espaços. Uma senha preenchida antes de um separador de coluna e de um método com uma tabulação depois pode
perder o aviso, que com um espaço ela nunca teve. Perde também a que tem uma aspa colada ao método, como
`DB_PASSWORD = Abc123"POST /entrar`.

**Testes.** Três do que o comando lê e aponta, um em `target/secrets.rs`, casos novos em `target/field_values.rs` e dez
linhas na leitura gravada. De 5.850 linhas inventadas de log com um campo de senha, 2.397 perdiam uma rota que a mesma
linha dá com outro nome de campo, e agora nenhuma. Em 1,4 milhão de linhas de código público e inventadas, nenhum nome
some. De 360 mil senhas sorteadas, nenhuma deixa um pedaço que não deixava antes. De 777 linhas com a senha vazia ou
`null`, em 37 formas de log, 122 eram apontadas, e agora 108.

**Para quem usa:** o `wlbr target` lê a rota de um log que vem depois de uma senha vazia, também entre colchetes ou
separada por uma tabulação. Se você montou uma lista com a `0.1.0-rc.3` ou a `0.1.0-rc.4` a partir de um log de login,
gere-a de novo: ela pode ter perdido rotas.

### O `wlbr target` lia mal uma saída com cor

Da saída do `grep -rn --color=always`, um nome ia para a lista, e da mesma saída sem cor vão 15. A senha de uma URL
colorida não era apontada, e de um CSV em que o `grep` coloria o usuário, um pedaço da senha ia para a lista sem aviso.
O mesmo valia para um log em JSON com o código escrito, como em `\u001b[32m`.

**Por quê.** Quem guarda a saída de uma ferramenta com as cores perdia quase todas as rotas dela, e uma senha podia ir
para o `ffuf`, que a pediria ao alvo.

**Como funciona.** Antes da leitura, o comando tira do texto os códigos de cor do terminal, os de apagar e o título da
aba, também os escritos, como `\u001b[32m`, `\x1b[32m`, `\033[32m`, `\e[32m`, `#033[32m`, no `syslog`, e `^[[32m`, na
saída do `cat -v`. O que está em volta fica junto, como na tela. O código que move o cursor vira um espaço, menos no
começo da linha e logo depois de uma aspa.

**Onde está.** `without_terminal_codes`, em `crates/wlbr/src/target/terminal_codes.rs`, chamada por `count_names`, em
`target.rs`.

**Limites.** O código que perdeu o caractere ESC, como `[32m`, continua no texto: a URL colada a ele não é lida, e a
senha perto dele ainda pode ir para a lista. Uma senha que passa numa saída sem cor passa também numa com cor, e a
`0.1.0-rc.4`, que pulava muitas dessas linhas, podia não a pôr na lista. O texto de um link clicável do terminal só dá
nome se tem um caminho ou, às vezes, uma URL, e a senha dele pode não ser apontada. A URL do link é lida, às vezes sem o
último nome. Uma linha que o progresso reescreve no meio continua com o que estava antes. A saída com cor do `ffuf`, do
`feroxbuster`, do `nuclei` e do `rsyslog` não foi gravada: só foram conferidas linhas escritas à mão, a partir do
formato conhecido.

**Testes.** Sete em `target/terminal_codes.rs`, três em `target.rs`, um deles com pedaços de linha sorteados, um que
compara a saída gravada do `grep` com e sem cor, e cinco linhas na leitura gravada. Os 573 casos gravados foram postos
em cinco formatos de log, com os códigos em até dez lugares: de 74.490 leituras, 32.649 eram diferentes da linha sem
código e 12.772 perdiam o aviso, e agora quatro são diferentes, e nenhuma perde o aviso. Em 1 milhão de linhas sem cor,
nada muda.

**Para quem usa:** o `wlbr target` lê uma saída com cor, como a do `grep --color=always`, do mesmo jeito que a sem cor,
com os mesmos avisos. Se você montou uma lista a partir de uma saída assim, gere-a de novo: ela pode ter um pedaço de
senha e ter perdido rotas. Leia os avisos e a lista nova.

### O `wlbr target` perdia as rotas da tela do `gobuster`, do `nmap` e do `nikto`

Da tela do `gobuster` a partir da 3.8.1, que não escreve mais a `/` na frente do caminho, nada ia para a lista. Também
não iam os caminhos do `http-enum` do `nmap` e do `nikto`, do `http-robots.txt` ia só o último de cada linha, e da linha
`[DATA] attacking` do `hydra` num formulário, só a primeira parte do caminho.

**Por quê.** Quem passa a pasta do teste perdia as rotas que essas ferramentas já tinham achado, e nada avisava.

**Como funciona.** O comando conhece a forma da linha de cada ferramenta: o que vem antes do caminho, como o `|` do
`nmap` e o `+` do `nikto`, e o que vem depois, como o `(Status: 200)` do `gobuster`, com o alinhamento dele. Só assim
uma palavra sem a `/` vira nome, e uma wordlist numa pasta continua sem ser lida.

**Onde está.** `addresses_on_the_screen_of_a_tool`, em `crates/wlbr/src/target/screens_of_tools.rs`, chamada por
`find_urls`, em `target/urls.rs`.

**Limites.** A tela do `ffuf` sem o `-v` continua de fora: ela não diz se a palavra é um caminho ou uma senha testada, e
a senha iria para a lista. Foram rodados o `gobuster` 3.8.2, o `nmap` 7.98, o `nikto` 2.1.5 e o `hydra` 9.6: as linhas
das outras versões saíram do código delas.

**Testes.** Quatro em `target/screens_of_tools.rs`, um em `target/grep.rs`, dois em `target.rs`, onze linhas na leitura
gravada e as saídas gravadas do `gobuster`, do `nmap`, do `nikto` e do `hydra`. De 37 formas de linha dessas
ferramentas, 8 davam todas as rotas, e agora 36. Em 1 milhão de linhas de código público e inventadas, a lista não muda.

**Para quem usa:** o `wlbr target` lê as rotas da tela do `gobuster`, do `nikto` e dos scripts `http-enum` e
`http-robots.txt` do `nmap`. Do `ffuf`, passe o arquivo do `-of csv`. Se você montou uma lista a partir dessas saídas,
gere-a de novo: ela pode ter perdido rotas.

### O `wlbr target` perdia a rota de um log em colunas ao lado de uma senha

De `10.0.0.5|usuario=ana&senha=Abc123|POST|/entrar/cliente|200`, nada ia para a lista, também com `;`, com `,`, com a
senha vazia e com o corpo entre aspas numa tabela. De `'POST /entrar/cliente' 200`, com aspas simples, ia só `entrar`.

**Por quê.** Num log de login em colunas que grava o corpo da requisição, todas as rotas sumiam.

**Como funciona.** O valor de um campo de senha acaba também antes de um método e um caminho em colunas separadas, como
`POST|/entrar`, com ou sem aspas e espaços. A senha preenchida e colada à coluna do método continua apontada, e a linha
com a senha vazia deixa de ser. A requisição entre aspas simples é lida como a entre aspas duplas.

**Onde está.** `REQUEST` e `is_glued_to_a_request`, em `crates/wlbr/src/target/field_values.rs`, e `text_to_read`, em
`target/urls.rs`.

**Limites.** Uma linha que começa por um `nome=`, como `req='POST /entrar/cliente'`, ainda é lida como uma configuração
e não dá a rota. A senha que começa pelo mesmo separador do log, como em
`10.0.0.5;usuario=ana&senha=;Abc123;POST;/entrar`, deixa de ser apontada, porque é igual a um campo vazio. Numa linha em
colunas com a requisição entre aspas simples e sem a versão do HTTP, a senha, o token, o CPF, o CNPJ, o telefone e o
e-mail de uma coluna depois dela também podem deixar de ser, como já acontecia com as aspas duplas.

**Testes.** Um novo em `target.rs`, casos novos em `target.rs`, `target/field_values.rs` e `target/secrets.rs` e oito
linhas na leitura gravada. De 8.640 leituras de log em colunas, 2.294 perdiam uma rota que a mesma linha dá com outro
nome de campo, e agora nenhuma. Em 120 mil linhas com senhas sorteadas, nenhuma deixa um pedaço que não deixava antes.
Em 900 mil linhas de código público e inventadas, a lista não muda.

**Para quem usa:** o `wlbr target` lê a rota de um log em colunas que tem um campo de senha ao lado, e o caminho inteiro
de uma requisição entre aspas simples. Se você montou uma lista a partir de um log assim, gere-a de novo: ela pode ter
perdido rotas. Com a requisição entre aspas simples e sem a versão do HTTP, como `'POST /entrar'`, a senha, o token, o
CPF, o CNPJ, o telefone e o e-mail de uma coluna depois dela podem deixar de ser apontados: confira o log.

### O `wlbr target` não lia o XML do `nmap` e apontava à toa a linha do `hydra`

Do arquivo do `-oX`, nenhuma rota ia para a lista, e um CPF, uma chave privada ou a senha de um endereço dele podia não
ser apontado. Do `http-robots.txt` uma palavra comum no meio da linha fazia perder as outras. A linha em que o `hydra`
diz o formulário que vai atacar era apontada como senha por causa do `senha=^PASS^`, que só marca onde a senha entra.

**Por quê.** Quem guarda só o XML do `nmap` perdia tudo o que ele achou, e um aviso de senha à toa em cada teste do
`hydra` esconde os de verdade.

**Como funciona.** Antes de toda a leitura, a linha do XML é desfeita nas da saída normal, com o número da original,
para a busca de senhas e a de chaves lerem o mesmo. Depois de `http-robots.txt: 3 disallowed entries`, cada palavra é
uma regra, até a linha que começa por `|_`, se o número delas é esse. Um formulário simples do `hydra` é lido como uma
query, sem as marcas: os campos entram na lista de parâmetros, e uma senha ou um token de verdade nele é apontado. O
relato diz também em que arquivos há palavras da tela do `ffuf`, que ficam de fora, e o que passar no lugar.

**Onde está.** `with_the_scripts_of_nmap_in_lines`, em `crates/wlbr/src/target/nmap_scripts.rs`,
`with_the_form_of_hydra_as_a_query` e `is_a_word_in_ffuf`, em `target/screens_of_tools.rs`, e
`describe_screens_of_ffuf`, em `bin/wlbr/target.rs`.

**Limites.** A linha do `hydra` com o corpo em JSON ou em XML, com um `:` nele, com outra opção além da condição, como
`H=Cookie` ou `C=/login`, ou com um `=`, um `@` ou uma `/` na condição, como `F=Usuário/senha inválidos`, ainda pode ser
apontada à toa, porque pode ter um segredo, e só o caminho dela entra, sem os campos. Das regras do `http-robots.txt`,
uma com um espaço no meio pode derrubar a linha dela e as que têm uma regra que é só um nome, como `admin`. Elas ainda
se perdem se nenhuma tem `/`, `*` ou `?` ou se uma é só um nome e faltam linhas do bloco, como na saída de um `grep`. A
linha do `nikto` com um número entre colchetes, como `+ [001436] /admin/:`, foi confirmada no código da `main` dele de
2026-12-31, e não numa saída.

**Testes.** Sete em `target/nmap_scripts.rs`, três em `target/screens_of_tools.rs`, quatro em `target.rs`, um que
compara o XML e o `-oN` gravados do mesmo teste, um do programa, com a tela do `ffuf`, e 19 linhas gravadas. Em um
milhão de linhas de código público e inventadas, a lista não muda.

**Para quem usa:** o `wlbr target` lê também o XML do `nmap`, do `-oX`, e o relato diz o que fazer com a tela do `ffuf`.

### O `wlbr target` não lia uma coleção do Postman e punha `:id` e `FUZZ` na lista

De uma coleção do Postman, em que o endereço costuma ser `{{baseUrl}}/api/v2/pedidos`, nenhuma rota saía: a lista ficava
com pedaços do endereço do próprio Postman, e o comando terminava como se tivesse dado certo. Restos de formato também
entravam nela: `:idPedido`, `$id`, `FUZZ`, do JSON do `ffuf`, e tipos de conteúdo menos comuns, como `event-stream`.

**Por quê.** A coleção é a lista de rotas mais completa que um teste costuma ter, e cada resto gasta uma requisição e um
lugar no `--max`.

**Como funciona.** Uma variável entre `{{` e `}}` no lugar do site é trocada por um site inventado antes da leitura, e o
resto da linha é lido como o de qualquer URL, com as mesmas travas de senha. As rotas contam como caminhos sem o site.
Se a variável é só um pedaço dele, como em `https://{{sub}}.loja.exemplo`, `https://{sub}.loja.exemplo` ou
`https://${sub}.loja.exemplo`, o resto do site continua valendo para o `--host`, e a senha de `/entrar/maria:Abc123`,
que entrava na lista sem aviso, passa a ser apontada. O parâmetro escrito na rota, em sete formas, vai para a lista de
parâmetros. `FUZZ` em maiúsculas e os nomes dos endereços do Postman ficam de fora, e uma chave neles continua apontada.

**Onde está.** `with_a_site_in_place_of_a_variable`, `segment_of_a_route` e `is_a_word_of_a_fuzzer`, em
`crates/wlbr/src/target/templates.rs`, `is_of_postman`, em `target/urls.rs`, e `clean_names_in`, em `target.rs`.

**Limites.** Os campos do corpo de uma requisição da coleção não são lidos. Um parâmetro de rota com um número no nome,
como `{endereco1}`, não vai para a lista de parâmetros, porque pode ser uma senha, e de um caminho que começa sem site
nem variável não saem os da primeira pasta que começam por `$`, `[` ou `{{`, nem os de uma rota sem nenhum nome fixo.
Numa pasta, uma variável com outro nome, como `{{loja}}/pedidos`, só é lida depois de `http://`, `raw`, `url`, `uri`,
`endpoint` ou um método. Um nome com `$` que não está na lista de nomes conhecidos vira parâmetro. `/voos/:de-:ate` é
apontado como senha, como antes. A coleção gravada nos testes foi escrita à mão, no formato 2.1, e não exportada do
programa.

**Testes.** Sete em `target/templates.rs`, cinco em `target.rs`, um caso em `target/urls.rs`, uma coleção inteira e 28
linhas gravadas. Em 20 mil pares de linhas inventadas, a com a variável e a com um site dão os mesmos nomes e avisos, e
em 40 mil linhas com uma senha nenhum aviso se perdeu.

**Para quem usa:** o `wlbr target` lê as rotas e os parâmetros de uma coleção do Postman, e `:id`, `{id}` e parecidos
vão para a lista de parâmetros. Uma senha como a de `https://{{sub}}.loja.exemplo/entrar/maria:Abc123`, em que a
variável é só um pedaço do domínio, não vai mais para a lista: se você montou uma a partir de endereços assim, gere-a de
novo. A só de letras, a que é um número curto e a que tem um sinal como `/` ou `;` ainda podem entrar: leia a lista
antes de usá-la.

### O XML do Burp em base64 perdia os campos dos formulários e as senhas

Com o "Base64-encode requests and responses" marcado, o Burp grava a requisição e a resposta em base64, e o
`wlbr target` só aproveitava as URLs: os campos de um POST não iam para a lista de parâmetros, e a senha dele não era
apontada. Sem o base64, um arquivo com uma imagem no começo era pulado numa pasta, por não parecer texto.

**Por quê.** O histórico do proxy é o que um teste mais tem, e a forma de salvá-lo mudava a lista e escondia uma senha.

**Como funciona.** Antes de toda a leitura, a requisição e a resposta em base64 são trocadas pelo texto delas, com o
número da linha do arquivo, e passam pela mesma leitura das outras. O corpo que não é texto, como uma imagem, é pulado
nas duas formas, e num formulário, só o arquivo enviado que não é texto. Uma palavra sozinha na linha de uma mensagem é
lida como numa pasta, também num arquivo passado direto, e não vira nome. O XML do Burp é lido numa pasta mesmo com
bytes que não são texto.

**Onde está.** `with_the_messages_of_burp`, em `crates/wlbr/src/target/burp.rs`, `decode_base64`, em `target/base64.rs`,
`TextInLines`, em `target/text_in_lines.rs`, e `looks_like_text`, em `text_decoding.rs`.

**Limites.** O aviso de uma mensagem em base64 aponta a linha em que ela começa, porque no arquivo ela é uma linha só.
Os campos de um corpo em JSON não são lidos em nenhuma das duas formas. Um corpo com mais de um caractere de controle em
cada 50, nos primeiros 8 mil, conta como binário, e o relato não diz que ele foi pulado. Uma credencial, um e-mail ou um
token sozinho na linha de uma mensagem não é apontado, como já era numa pasta. O XML dos testes foi escrito por um
script, na forma do "Save items", e não saiu do Burp.

**Testes.** Sete em `target/burp.rs`, dois em `target/base64.rs`, um em `target.rs`, um caso em `text_decoding.rs`, um
do programa, com uma imagem no meio, e um que compara o mesmo histórico gravado com e sem o base64. Em 8 mil históricos
sorteados, com formulários, JSON, arquivos enviados, imagens e senhas, as duas formas dão os mesmos nomes, parâmetros e
avisos, num arquivo e numa pasta.

**Para quem usa:** o XML do Burp dá a mesma lista e os mesmos avisos com ou sem o base64, e não é mais pulado por ter
uma imagem.

### A rota com acento na saída do `nmap` virava um nome cortado

O `nmap` escreve um acento como os bytes dele, na saída normal e no XML: `/usuários/` sai como `/usu\xC3\xA1rios/`. O
`wlbr target` tomava a barra invertida pelo fim do nome, e a lista ficava com `usu`. A senha de um endereço assim também
deixava de ser apontada.

**Por quê.** Um nome cortado não existe no alvo, gasta uma requisição e esconde a rota de verdade.

**Como funciona.** Antes da leitura, os bytes escritos viram a letra, em UTF-8 ou, se eles não formam uma, em Latin-1.
Isso vale nas linhas que começam por `|`, que são as dos scripts do `nmap`, e nas dos elementos do XML dele. Uma tabela
que começa por `|` também é desfeita.

**Onde está.** `with_the_letters`, em `crates/wlbr/src/target/nmap_scripts.rs`.

**Limites.** A mesma forma no log do nginx e do Apache não é desfeita, nem a linha do `grep` num arquivo `.nmap`, que o
comando ainda não reconhece como o começo de uma saída do `grep`. A forma foi conferida no código da `main` dele de
2026-12-31, e não numa saída.

**Testes.** Dois em `target/nmap_scripts.rs`, um em `target.rs` e três linhas gravadas. Em 8 mil saídas sorteadas, com
rotas, credenciais e senhas, a com os bytes e a com o acento dão os mesmos nomes, parâmetros e avisos, na saída normal e
no XML.

**Para quem usa:** uma rota com acento achada pelo `nmap` entra inteira na lista.

### Os pacotes do `wlbr` não traziam a licença de duas partes do Rust

O programa de Linux leva a `libunwind`, do LLVM, e o de Windows, o `compiler-builtins`. Os dois vêm com a biblioteca
padrão do Rust, e a licença deles pede que o aviso acompanhe a cópia. Nenhum pacote trazia esses avisos. Agora os dois
trazem o do `compiler-builtins`, e o de Linux, também o da `libunwind`.

**Por quê.** A página de aspectos legais dizia que o texto de tudo o que o programa leva ia no pacote, e o aviso geral do
Rust, que já ia, não cita essas partes.

**Como funciona.** Os textos saem do componente `rust-src`, o código do mesmo Rust que compilou o programa, e vão em
`licenses/`. O da `libm`, que é parte do `compiler-builtins`, vai num arquivo próprio: o aviso geral do Rust só a cita
em algumas versões, como a que compilou a `0.1.0-rc.4`. O workflow instala o componente só depois de compilar, e assim o
programa não muda. Se um texto faltar, a montagem para.

**Onde está.** `RUST_NOTICES`, `LIBUNWIND_NOTICE` e `find_notices`, em `scripts/release/package.py`, e o job `build`, em
`.github/workflows/release.yml`.

**Limites.** No programa de Windows da `0.1.0-rc.4`, só uma função do `compiler-builtins` foi reconhecida, e no de
Linux, nenhuma. O aviso vai nos dois pacotes, porque o que o linker aproveita muda com o programa e com o Rust. Nada
compara a lista de avisos com o que o programa leva.

**Testes.** Dois em `scripts/release/test_package.py`. O pacote de verdade só é montado no CI.

**Para quem usa:** os pacotes trazem a licença do `compiler-builtins` e, no Linux, a da `libunwind`, duas partes que vêm
com a biblioteca padrão do Rust. Quem redistribui o programa de um pré-lançamento anterior precisa juntar essas licenças
ou trocá-lo por este.

## Build e publicação

### O texto da versão final é escrito para ela, e não juntado dos pré-lançamentos

O texto da GitHub Release de uma versão final começava pelas linhas de todos os pré-lançamentos dela. Agora ele sai só da
página da versão, e o `just release` recusa fechar a final sem nenhuma linha para quem usa.

**Por quê.** O da `0.1.0` abriria com o resumo da última correção, traria 35 consertos de defeitos que nenhuma versão
final teve e diria que o `wlbr` tem quatro comandos que já saíram dele. Uma página fechada não pode ser editada, e uma
tag não se refaz.

**Como funciona.** `build_notes` lê só a página da versão. `release` recusa a versão final de um pré-lançamento se o
`unreleased.md` não tem nenhuma linha `**Para quem usa:**` que apareça na release e, na primeira versão final, se alguma
aparece em Alterado, Corrigido ou Removido: não há outra final com que comparar. Um pré-lançamento continua como era.

**Onde está.** `scripts/changelog/release_notes.py`, `release`, em `scripts/changelog/changelog.py`, e "O texto da versão
final", em `docs/releases/README.md`.

**Limites.** Nada confere se o resumo apresenta o projeto ou ainda é o da última mudança, nem se cada limite vale: é de
quem fecha a versão.

**Testes.** `test_the_final_version_repeats_nothing_of_its_prereleases`, `test_the_final_version_needs_a_text_of_its_own` e
`test_the_first_final_version_does_not_tell_what_changed_since_a_prerelease` falham sem a mudança.

### Fechar e publicar uma versão confere o que era trocado à mão

O número da versão nas páginas e o "ainda não lançada" do registro de bugs eram trocados à mão, e nada conferia. Agora o
`just release` escreve o número no registro, e o `just changelog-check`, no CI, recusa enquanto o `README.md` e a página de
usar as listas não citarem a versão nova. O `just tag` repete a conferência e recusa também um bug sem número.

**Por quê.** Enviar a tag publica, e ela não se refaz: uma versão sairia com o `README.md` mandando baixar a anterior. E o
guia parava no envio da tag, sem dizer o que conferir depois.

**Como funciona.** Uma página está em dia se cita a versão com o `v` na frente, como em `v0.1.0`, e não cita outra assim. A
`v0.1.0-rc.4` não vale pela `v0.1.0`, e um número sem o `v`, como em "até a `0.1.0-rc.3`", não conta. O texto de um link
que é só um número tem de ser o da versão. O `just release` só troca a linha `- **Versão:** ainda não lançada`, e o
`just tag` recusa qualquer outra forma que não seja um número nem "não há". O workflow da publicação faz a conferência da
tag.

**Onde está.** `names_only_the_version` e `write_the_version_of_the_bugs`, em `scripts/changelog/changelog.py`,
`find_bugs_without_a_version`, em `scripts/changelog/release_tag.py`, e "Depois de publicar", em
`docs/releases/README.md`.

**Limites.** Nada confere a data no `README.md` nem as frases que dizem que algo só está na `main`. O `check` recusa uma
tag de antes da `0.1.0-rc.5`, que não tem a página de usar as listas. Os comandos de "Depois de publicar" foram rodados com
a `0.1.0-rc.4`, no Windows e num contêiner de Linux.

**Testes.** Os de `test_changelog.py` cobrem a página que ficou para trás, a trocada pela metade e o número nos bugs, e os
de `test_release_tag.py`, as recusas da tag.

## Documentação

### Uma página diz como usar as listas num teste

`docs/guide/using-the-lists.md` traz, na ordem de um teste, que lista rodar, quantos pedidos e quanto tempo ela leva, o
que tirar antes, o teste com login, o site que responde igual a tudo, uma API, as rotas do JavaScript e os parâmetros. O
`README.md` fica com o essencial e aponta para ela.

**Por quê.** Os comandos estavam no `README.md`, sem ordem, e só um deles limitava a velocidade. Os de caminhos não
tratavam o site que responde a qualquer nome e só rodavam na raiz, e o aviso do terminal ficava no meio de um parágrafo
longo.

**Como funciona.** Os comandos de caminhos e de parâmetros ganham o `-rate 3`, o `-ac`, que esconde a resposta igual à de
um nome inventado, o `-mc all -fc 404`, que mostra também o 400, o 422 e o 429, e o `-sa`, que para quando o alvo recusa
os pedidos. O do `katana` fica no endereço do alvo e não abre
os links de ação. A pasta `lists/api/` sai do planejado: as listas de caminhos já servem para uma API, e a página diz
como.

**Onde está.** `docs/guide/using-the-lists.md`, o `README.md` e os comandos de `docs/guide/target-list.md` e de
`lists/frameworks/README.md`.

**Limites.** Os comandos foram rodados no Linux, com o `ffuf` 2.3.0, o `katana` 1.9.0 e o `feroxbuster` 2.14.0, contra
sites inventados e os três sistemas do ensaio. No Windows, só o
`grep`, o `awk`, o `sed` e o `curl`, no Git Bash. Os números de linhas e de minutos são os das listas de hoje, e nada os
confere.

**Testes.** `no_example_sends_parameters_from_a_list_with_actions` confere também a página nova: um exemplo de parâmetros
com a lista sem filtro o faz falhar.

### O README diz o que as listas acham num sistema instalado

O `README.md` só trazia a comparação com as rotas de projetos públicos e avisava que nenhum teste contra um alvo tinha
sido feito. Agora ele traz também o ensaio com o MapOS 6.0.0, o SAPL 3.1.165 e o i-Educar 2.11.0, instalados na própria
máquina.

**Por quê.** Quem usa as listas num teste precisa saber quanto elas acham, e a decisão da lista do alvo mandava rever o
caso se ela não achasse mais que a geral.

**O que foi medido.** A primeira passada, a `-top1k` sem as ações, a lista de cada produto, a do alvo e o começo do
`raft`, na raiz e nas pastas que a navegação mostrou, com e sem login. Na raiz, a `-top1k` achou 1, 11 e 5 rotas; com as
pastas, 38, 26 e 25. Com o mesmo número de linhas da geral, a lista do alvo achou mais rotas novas no SAPL, quase o mesmo
no MapOS e menos no i-Educar.

**Onde está.** `README.md`, em "Em sistemas instalados", `docs/guide/using-the-lists.md`, em "Quanto as listas acham", e
`docs/guide/target-list.md`, em "Quanto ela acha". O
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) e o
[ADR-0023](../adr/0023-the-first-pass-list-is-a-separate-selection-without-actions.md) foram revistos com esses números e
continuam valendo.

**Limites.** São três instalações novas, com dados inventados. Os scripts do ensaio não estão no repositório, e nada
confere os números. O ensaio foi feito com a `main`, e não com um pré-lançamento.

### A documentação foi revista contra o código

Antes de fechar esta versão, a documentação foi lida contra o código, e 21 frases foram corrigidas.

**O que quem usa precisa saber.** A página da lista do alvo diz agora que o usuário sem senha de um `redis://` só sai
como senha numa linha de configuração, e que a senha de um usuário com ponto, como `joao.silva`, passa também em
`mysql://joao.silva:3306/Abc/x@10.0.0.5/loja`. Diz ainda em que formulários do `hydra` os campos se perdem, o que
derruba uma linha do `http-robots.txt` e o que acontece com `:id2`, com o texto de um link do terminal e com uma
credencial que tem um CPF no lugar do usuário.

**O que quem contribui precisa saber.** A lista do que procurar ao mexer em `TermKind` ganhou três lugares que o
compilador não aponta, e a exceção do `unwrap` vale para qualquer valor fixo num `LazyLock`, e não só para uma regex.

**Onde está.** `docs/guide/target-list.md`, `docs/bugs/target.md`, `design-patterns.md`, `design-principles.md` e
`code-style.md`, em `docs/contributing`, e esta página.

**Limites.** Cada exemplo corrigido foi rodado com o `wlbr`, num arquivo passado direto e numa pasta. Nada confere isso
de novo quando o código muda. Do registro de bugs, só o índice foi lido, e dos ADRs, o índice, o status e as
consequências. Mais um erro achado ficou numa issue: cinco páginas dizem que os hooks recusam as marcas do Claude, e o
link de uma sessão dele passa.
