# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` deixa fora da lista a senha de uma credencial com um CPF, um telefone ou uma matrícula
  como usuário, a que vem depois de `usuario:https://endereço:` e a de um usuário escrito com sinais, como um CNPJ
  pontuado, que iam para ela quase sempre sem aviso. Fica fora também a que vem depois de um `:` no caminho, como a de
  um usuário em branco, se não tem a forma de uma rota, a de um hash quebrado, com o hash, e a de um login como
  `nome.sobrenome/senha`. Ele aponta também a senha de um arquivo de configuração na saída do `grep` e deixa de apontar
  como senha um site com porta, uma hora ou um link de fonte dentro de uma query. O `README.md` ganha um filtro que tira
  de qualquer lista os nomes que executam uma ação, e os exemplos deixam de mandar `excluir=1`. O `wlbr` publicado fica
  só com o `target`: os comandos de quem mantém as listas foram para uma ferramenta interna. A lista do alvo e a
  instalação ganham páginas próprias, e a ajuda do `wlbr target` diz o endereço da primeira.

## Alterado

### A ajuda do `wlbr target` diz onde estão os cuidados com a lista

O `wlbr target --help` termina com dois cuidados, ler a lista antes de usá-la e passar a pasta no lugar dos arquivos, e
com o endereço da página que traz o resto.

**Por quê.** O pacote publicado só traz o programa e as licenças. Quem o baixava sem abrir o repositório não via que uma
senha ainda pode ir para a lista.

**Como funciona.** O comando só mostra o endereço: ele continua sem usar a rede.

**Onde está.** `Command`, em `crates/wlbr/src/bin/wlbr/cli.rs`, e [a lista do alvo](../guide/target-list.md).

**Limites.** O endereço é o da página de hoje no site, e não o da versão instalada.

**Testes.** `help_ends_with_the_address_of_a_page_that_exists` falha se o endereço não for o de uma página de `docs`.

**Para quem usa:** o `wlbr target --help` lembra de ler a lista antes de usá-la e diz em que página estão os cuidados.

## Corrigido

### O `wlbr target` punha na lista a senha de uma credencial com CPF

De `loja.exemplo/login.php:52998224725:Abc123`, a senha inteira ia para a lista, sem aviso. O mesmo valia para um
telefone ou uma matrícula como usuário, num endereço sem o `https://` que acaba em `.php`, `.html`, `.js` ou outra
extensão que o programa conhece.

**Por quê.** É o formato comum de uma credencial vazada, e a lista vai para o `ffuf`, que pede cada nome ao alvo: a
senha iria parar nos logs dele.

**Como funciona.** O programa tira o `arquivo:linha:` que o `grep -rn` põe no começo, e tomava o CPF pelo número da
linha. A leitura não muda. A trava que roda depois dela, a mesma do pedaço de senha, passa a procurar a senha de um
usuário que é um número: a última palavra de `arquivo:número:palavra` ou de `arquivo:linha:número:palavra`, quando ela
está sozinha. Como a trava só tira nome e só acrescenta aviso, nenhuma linha deixa de ser apontada.

Um número de nove dígitos ou mais é sempre o usuário, e tudo o que vem depois dele, a senha. Com menos, numa página de
um site, como `loja.exemplo/login.php`, é o usuário se tem de cinco a oito dígitos, ou se tem até quatro e a palavra tem
um número, como `Abc123`. Em outro arquivo que não é de dados, se tem de cinco a oito e a palavra tem um número. No
lugar da coluna, a partir de três dígitos. A senha depois de um endereço, como em
`arquivo:número:https://loja.exemplo/entrar:Abc123`, também sai, se tem um número, com ou sem o `https://`. Um caminho,
como `/painel` ou `api/v1/pedidos`, não é tomado por senha. Com um CPF ou um telefone, ou com uma matrícula de cinco a
oito dígitos num site e uma senha que tem um número, a linha entra no aviso de senha. Nos outros casos, no de
credencial, e só se um nome saiu.

**Onde está.** `password_of_a_numeric_user`, em `crates/wlbr/src/target/numeric_users.rs`, e `count_names`, em
`target.rs`.

**Limites.** Com um usuário de até oito dígitos, algumas senhas ainda vão para a lista, porque a linha é igual a uma do
`grep`. Com até quatro dígitos, a senha sem número ou com um sinal de código, como `flamengo` e `Senha;2024`, e, com até
dois, qualquer uma na saída do `grep -n` de um arquivo de `usuário:senha`. Num endereço sem domínio, como
`intranet/login.php`, e na saída do `grep` sem o `-n` de um arquivo de código, qualquer senha de um usuário desses, e
essas duas de um com até oito. Na saída do `grep` sem o `-n` de um arquivo de dados, como em
`recon/vazamento.txt:123456:Abc123`, qualquer uma. Na ordem `usuario:endereço:senha`, essas duas. Em todas, a que começa
por `/` e a que tem a forma de um caminho, como `flamengo/10/1990`. Fora dessa ordem, também a que tem uma `/` e um
sinal como `=` ou `:`, como `Abc1/xyz=`, e a que vem depois de dois espaços ou mais.

Na saída do `grep`, uma palavra solta pode sair da lista, e a linha é apontada: num arquivo de código, a que tem um
número, acima da linha 9.999; quando a primeira pasta tem a forma de um domínio, como `loja.exemplo/` ou `Loja.Web/`, a
que tem um número, em qualquer linha, e qualquer uma acima da 9.999; e, com a coluna, como na saída do `rg --vimgrep`, a
que tem um número, a partir da coluna 100, e qualquer uma a partir da 10.000. Sai também o fim de uma URL com um `:` no
caminho e um número depois dele, como `wiki/Especial:Pagina2`, em qualquer linha, com o texto que vem depois. Com um
número de nove dígitos, como o do `grep -b` num arquivo de mais de 100 MB, sai todo o texto que não é uma URL.

**Testes.** Unitários em `target/numeric_users.rs` e `target.rs`, num arquivo e numa pasta. De 12.600 credenciais
inventadas com um CPF, um telefone ou uma matrícula de seis dígitos, sozinhas na linha ou na saída do `grep`, 7.669
deixavam a senha ou um pedaço dela na lista, e agora nenhuma. Com um número de quatro dígitos, eram 2.529 de 4.200, e
agora são 542. Num endereço sem domínio, com os três primeiros, eram 2.224 de 3.600, e agora são 159. Em 72 mil
leituras, com 32 formas de linha do `grep` e do `rg` e 55 tipos de conteúdo, nenhum aviso deixou de sair e nenhum nome
saiu sem aviso. Cruzados nove usuários, nove endereços, dez tipos de senha, cinco finais e seis começos de linha, toda
forma que só um usuário numérico deixa passar está nos limites.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de uma credencial vazada com um CPF, um telefone ou uma
matrícula como usuário, num endereço sem o `https://`, e aponta a linha. Se o usuário tem até quatro números, ou se o
endereço não tem um domínio, como `intranet/login.php`, a senha ainda pode entrar: leia a lista antes de usá-la. Uma
lista feita com a `0.1.0-rc.2` ou a `0.1.0-rc.3` a partir de credenciais assim pode ter senhas: gere-a de novo.

### Três formas de credencial ainda deixavam a senha na lista

De `maria:https://loja.exemplo/entrar:Abc1/xyz`, `entrar:Abc1` e `xyz` iam para a lista, sem aviso. O mesmo valia para
`web/dump.sql:maria:https://loja.exemplo/entrar:Abc123`, a saída do `grep` sem o `-n` de um arquivo de código, e para um
usuário escrito com sinais, como um CNPJ pontuado, uma agência e conta ou um telefone com parênteses. Com um CNPJ
pontuado ou uma agência e conta antes do endereço, ia qualquer senha.

**Por quê.** São formatos comuns de uma credencial vazada, e a lista vai para o `ffuf`, que pede cada nome ao alvo: a
senha iria parar nos logs dele.

**Como funciona.** A leitura só tira a senha quando reconhece o usuário e a senha, e desistia diante de uma `/`, de um
`:` a mais ou de um sinal no usuário. Ela não muda. A trava que roda depois dela, e que só tira nome e só acrescenta
aviso, passa a perguntar o contrário: o que vem depois de `usuario:https://endereço:` sai da lista, a não ser que comece
como uma rota, como `cancelar/1a`. Depois de um número curto, que pode ser a linha do `grep`, ou de um nível de log,
como `ERROR:`, essa regra tira só a palavra que tem um número.

A senha de um usuário escrito com sinais sai antes ou depois de qualquer endereço, até de um que é só um caminho. Conta
como um usuário desses um número de cinco dígitos ou mais com `-`, `/`, parênteses ou `+`, ou um CNPJ com letras, que
não seja uma data nem os segundos de uma hora, como em `10:20:30.123-03:00`. Um número só com pontos não conta: é uma
versão ou um IP. A linha entra no aviso de senha. Com `;` ou `|` entre os campos, no de credencial, e só se um nome
saiu.

**Onde está.** `passwords_of_leading_users`, em `crates/wlbr/src/target/leading_users.rs`, `passwords_of_signed_users`,
em `target/signed_users.rs`, e `secret_of_a_user`, em `target/secrets.rs`.

**Limites.** Ainda vai para a lista a senha que começa como uma rota, como em
`maria:https://loja.exemplo/entrar:flamengo/10`: é igual a `pedidos:cancelar/1a`. Vai também a que vem antes do endereço
e tem algo como `?d=`, e, sem o `https://`, a que vem numa coluna depois do usuário e do endereço, nessa ordem, como em
`maria;loja.exemplo/entrar;Abc1/xyz`. Cada caso está em [a lista do alvo](../guide/target-list.md).

Uma URL com um `:` no caminho, colada depois de uma palavra, como em
`maria:https://loja.exemplo/wiki/Especial:Busca/abc`, perde o fim dela, e a linha é apontada. Numa coluna depois de um
número com sinais, como em `https://loja.exemplo/a|12345-6|v1/painel`, sai o caminho, também com aviso.

**Testes.** Unitários em `target/leading_users.rs`, `target/signed_users.rs` e `target.rs`, num arquivo e numa pasta. De
12 mil credenciais inventadas, em quatro formas, 6.069 deixavam a senha ou um pedaço dela na lista, 5.510 delas sem
aviso, e agora nenhuma. Em 265 mil linhas que cruzam 18 usuários, nove endereços, treze tipos de senha, sete ordens e
nove começos de linha, nenhum aviso deixou de sair, e o que ainda passa está nos limites de [a lista do
alvo](../guide/target-list.md), fora um caso raro. Em 300 mil linhas sorteadas, nenhum aviso deixou de sair e nenhum
nome saiu sem aviso. Em 41 formas de linha de log, de CSV e de saída de ferramenta, só mudam as que têm a forma de uma
credencial. Em 57 mil linhas de código público, nada mudou.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de uma credencial vazada em que o usuário vem antes do
endereço, e a de um usuário escrito com sinais, como um CNPJ pontuado ou uma agência e conta, e aponta a linha. Num
endereço sem o `https://`, algumas ainda podem entrar: leia a lista antes de usá-la. Uma lista feita com uma versão
anterior a partir de credenciais assim pode ter senhas: gere-a de novo.

### O `wlbr target` punha na lista a senha que vem depois de um `:` no caminho

De `https://loja.exemplo/entrar::Abc123`, com o usuário em branco, a senha ia inteira para a lista, sem aviso. O mesmo
valia para `https://loja.exemplo/entrar/maria:Abc123`, `maria: https://loja.exemplo/entrar:Abc123`,
`maria:/entrar:Abc123`, `loja.exemplo/maria:Abc123` e `/p:Abc123`. De um CSV que começa pelo endereço, como o do
LastPass, ia um pedaço.

**Por quê.** São formatos comuns de uma credencial vazada e de ferramentas, e a lista vai para o `ffuf`, que pede cada
nome ao alvo: a senha iria parar nos logs dele.

**Como funciona.** A trava que roda depois da leitura, e que só tira nome e só acrescenta aviso, passa a olhar o que vem
depois de um `:` num caminho, com ou sem o `https://`. Se tem a forma de uma rota, fica: uma palavra, como em
`pedidos:cancelar` e `wiki/Usuario:Maria`, um número, como em `app.js:120`, uma versão, como em `app:1.2.3`, ou o nome
de um parâmetro, como em `/api/:clienteId`. O `%3A` conta como um `:`. O resto sai, com o que vem depois, e a linha
entra no aviso do que tem cara de credencial. Uma hora, um endereço MAC, um ARN, um hash com o nome dele e o código que
vem depois do nome de um arquivo não contam. Numa query, o caminho acaba no parâmetro seguinte: `state` fica em
`?volta=/conta&scope=read:org+user:email&state=abc`. Numa linha com vírgulas, sai a senha que vem depois do endereço e
do usuário, se tem uma `/` ou um `?`. Um tipo de conteúdo numa coluna, como `application/json`, deixa de virar nome, se
é um dos comuns.

**Onde está.** `passwords_in_paths`, em `crates/wlbr/src/target/passwords_in_paths.rs`, `secrets_between_commas`, em
`target/secrets.rs`, e `text_to_read`, em `target/urls.rs`.

**Limites.** Ainda vai para a lista a senha que tem a forma de uma rota, como em `https://loja.exemplo/entrar::flamengo`
e `https://loja.exemplo/entrar/maria:Flamengo/abc`. Uma rota que junta letras e números depois do `:`, como
`wiki/Especial:Pagina2`, sai da lista, com aviso. O nome colado ao `:` sai junto com a senha. De um caminho com duas
vírgulas ou mais, como `/imoveis,venda,Centro/apartamento`, sai o que vem depois da `/`, também com aviso, a não ser que
a parte dela comece por uma palavra em minúsculas ou por um número. Cada caso está em [a lista do
alvo](../guide/target-list.md).

**Testes.** Unitários em `target/passwords_in_paths.rs`, as linhas guardadas de `tests/reading` e o teste que sorteia
senhas. Das 508 formas de linha medidas, com 4.000 senhas em cada uma, nenhuma piorou. Numa pasta, 381 das 394 formas de
ferramentas e arquivos comuns ficam abaixo de uma senha em cada 100, contra 355 antes, e a pior caiu de 46 para 3. Em 24
mil linhas inventadas de log, de CSV e de lista de URLs e em 580 mil linhas de código público, só somem `html` e `json`
e um nome de uma URL malformada. Uma linha de 200 mil caracteres com um nome de arquivo e números repetidos já levava
segundos, num arquivo passado direto, e a que tem algo com cara de senha leva até o dobro. As outras 25 formas de linha
enorme medidas continuam rápidas.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de uma credencial com o usuário em branco, com o usuário
no próprio caminho ou separada por vírgula, e aponta a linha, se a senha dava um nome. A que tem a forma de uma rota,
como uma só de letras, ainda pode entrar, sem aviso: leia a lista antes de usá-la. Uma rota que junta letras e números
depois de um `:` pode sair. Uma lista feita com uma versão anterior a partir de credenciais assim pode ter senhas:
gere-a de novo.

### O `wlbr target` punha na lista a senha de um hash quebrado

De `$P$B1234567/abcdefghijklmnopqrstu:Abc123`, uma linha do `hashcat.potfile` ou do `john.pot`, um pedaço do hash ia
para a lista com a senha, sem aviso. De `?:Abc123`, na saída do `john --show`, ia a senha, e de `maria;Abc1/xyz`, num
CSV sem o endereço, um pedaço dela. Acontecia quase só num arquivo passado direto. Numa pasta, iam 1 ou 2 senhas em cada
100, como a de `?:Abc123=x`.

**Por quê.** São arquivos comuns num teste, e a lista vai para o `ffuf`, que pede cada nome ao alvo: a senha, ou um
pedaço do hash, iria parar nos logs dele.

**Como funciona.** A trava reconhece o começo de um hash: os do Linux, como `$1$`, `$2y$`, `$5$`, `$6$` e `$y$`, o do
WordPress, o do `.htpasswd`, o do Drupal, o do Django, o do LDAP e os que o `hashcat` e o `john` escrevem, como
`$krb5tgs$`. Sai tudo dali até um espaço ou outra URL, também depois de `{bcrypt}` e na saída do `grep -C`. Sai também o
que vem depois de `?:` e, num CSV sem endereço, separado por `;` ou `|`, a coluna depois de um usuário, se ela tem uma
`/` ou um `?` e não a forma de um caminho. Se saiu um nome, a linha entra no aviso do que tem cara de credencial, ou no
de token, se o hash é comprido.

**Onde está.** `cracked_hashes_in`, em `crates/wlbr/src/target/cracked_hashes.rs`, e `secrets_without_an_address`, em
`target/secrets.rs`.

**Limites.** Um hash sem começo próprio, como o DES crypt ou um SHA-1 em base64, não é reconhecido: um pedaço dele ainda
pode ir para a lista, com a senha que só tem letras. No CSV sem endereço, passa a senha que tem a forma de um caminho,
como `Abc/xyz`, e uma rota sem o site e sem a `/` do começo, como `Pedidos/V2x`, pode sair, com aviso. Uma senha com um
espaço antes de uma `/` também passa.

**Testes.** Unitários em `target/cracked_hashes.rs` e as linhas guardadas de `tests/reading`. Em 37 tipos de hash, com
2.000 senhas ou mais em cada um, nenhum dos que têm começo próprio deixa um pedaço na lista. Das 508 formas de linha
medidas, nenhuma piorou. Num arquivo passado direto, 368 das 394 formas de ferramentas e arquivos comuns ficam abaixo de
uma senha em cada 100, contra 351 antes.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista os hashes de começo conhecido, como `$2y$` e `$P$`, com as senhas
deles, e a senha da saída do `john --show`, e aponta a linha, se dela saía um nome. Um hash sem começo próprio, como o
DES crypt, ainda pode deixar um pedaço, e a senha que só tem letras. Uma lista feita com uma versão anterior a partir
desses arquivos pode ter senhas: gere-a de novo.

### O `wlbr target` punha na lista a senha de um login escrito com uma barra

De `maria.silva/Abc123`, sozinho numa linha de um arquivo passado direto, a senha ia para a lista, inteira ou em pedaço,
em 40 de cada 100. O mesmo valia para `LOJA\maria/Abc123` e para um e-mail, uma matrícula, um CPF, um CNPJ ou um
telefone no lugar do usuário. Só com um e-mail, um telefone ou um CPF ou CNPJ sem pontos a linha era apontada. Numa
coluna depois de um endereço, como em `https://loja.exemplo/entrar;maria.silva/Abc123`, iam 46, também numa pasta.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha de um login anotado assim iria parar nos
logs dele.

**Como funciona.** Se a linha, ou uma coluna dela, é só um login, e o usuário quase nunca é uma pasta, o que vem depois
da `/` sai da lista, a não ser que tenha a forma de uma rota, como `pedidos`, ou de um arquivo, como `X9k.php`. O login
pode vir depois de um `=`, de um sinal como `(` ou de aspas. A linha é apontada, se a senha dava um nome.

**Onde está.** `password_of_a_login`, em `crates/wlbr/src/target/logins_with_a_slash.rs`, e `logins_with_a_slash`, em
`target/secrets.rs`.

**Limites.** Continua passando a senha quando a linha também pode ser um caminho, como em `maria/Abc123`,
`rui.luz/Abc123` e `LOJA/maria/Abc123`: ela tem a mesma forma de `rest/MATA410`, e tirá-la tiraria nomes bons. Passa
também a que tem a forma de uma rota ou de um arquivo, como `maria.silva/flamengo`. Numa coluna depois do endereço, como
em `https://loja.exemplo/entrar;maria/Abc123`, a desses usuários passa também numa pasta, em 46 de cada 100. Depois de
uma pasta que é um número comprido, como em `98765/Nota2`, ou de um site sem o `https://` e com um final incomum, como
em `loja.agency/oauth2/token`, os nomes podem sair, com aviso.

**Testes.** Unitários em `target/logins_with_a_slash.rs` e `target/secrets.rs` e as linhas guardadas de `tests/reading`.
Com 4.000 senhas em cada forma, passa menos de uma em cada 100, e uma com um e-mail ou um telefone numa coluna. Nenhuma
das 508 formas de linha medidas antes mudou: a única com este login tem um sobrenome de uma letra, e continua passando.
Nenhum nome se perde nos 38 mil termos das listas deste projeto nem em 580 mil linhas de código público.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de um login anotado com uma barra, como
`nome.sobrenome/senha`, e aponta a linha, se ela dava um nome. Ainda entram, sem aviso, a senha só de letras e a de um
usuário de um nome só ou com um sobrenome de até três letras, como `usuario/senha` e `rui.luz/senha`. Passar a pasta no
lugar do arquivo evita quase todas, mas não a de uma coluna depois do endereço: leia a lista antes de usá-la. Uma lista
feita com uma versão anterior a partir de anotações assim pode ter senhas: gere-a de novo.

### O `wlbr target` não apontava a senha de um arquivo de configuração na saída do `grep`

`my.cnf:3:password = Abc123` e `settings.toml:3:password = "Abc123"` não eram apontadas, e, sem o número da linha, nem
`app.conf:password = Abc123`. De `app.conf:DB_PASSWORD=flamengo /panorama`, `panorama` ia para a lista, e de
`app/.env.local:4:DATABASE_URL=mysql://ana:Abc1,xyz9@10.0.0.5/loja`, um pedaço da senha e o nome da pasta.

**Por quê.** Quem procura senhas com o `grep -r` guarda a saída junto com o resto do teste. A linha sem aviso passa
despercebida, e o pedaço de senha seria pedido ao alvo pelo `ffuf`.

**Como funciona.** Depois do nome de um arquivo de configuração, com ou sem os números da linha e da coluna, o resto é
lido como uma linha de configuração. Valem `cnf`, `toml`, `cfg`, `tfvars`, `conf`, `env`, `ini`, `yml`, `yaml` e
`properties`, também com outro fim depois, como em `app.conf.bak` e `.env.local`. Com o número da linha, vale também um
arquivo sem extensão, e, sem ele, só os de nome conhecido, como `Makefile` e `Dockerfile`. O nome de uma variável, como
`var.senha` e `${SENHA}`, uma chamada, como `credentials('banco')`, e um valor como `yes` ou `"7.3"` não acrescentam
aviso. Num arquivo de código, só conta um valor entre aspas, e com o número da linha. De uma URL de banco com login,
como `mysql://`, a senha não vai para a lista, a não ser que tenha um espaço, e o nome do banco também não, a não ser
que ela tenha um espaço ou um sinal como `/` ou `)`.

**Onde está.** `password_of_a_setting_found_by_grep`, em `crates/wlbr/src/target/settings_found_by_grep.rs`, e
`file_and_text`, em `target/grep.rs`.

**Limites.** Continua sem aviso a senha com um espaço, a que parece o nome de uma variável, como `maria.silva` e
`$enha123`, a escrita com `:`, como `password: Abc123`, a que vem junto com outros campos, como num inventário do
Ansible, a do `grep -C` sem o `-n` e, num arquivo de código, a sem aspas e a só de letras. Ainda pode ir para a lista a
que tem um espaço antes do `@`, como em `app/.env.local:4:DATABASE_URL=mysql://ana:Abc xyz9@10.0.0.5/loja`, e, na saída
do `grep -C` sem o `-n`, a que tem um espaço antes de uma `/`. Uma opção como `password_encryption = scram-sha-256` pode
ser apontada à toa.

**Testes.** Unitários em `target/settings_found_by_grep.rs`, as linhas guardadas de `tests/reading` e a saída real do
`grep` e do `rg`. Em 185 mil linhas de arquivos públicos, são 12 avisos a mais, e nenhum nome se perde.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` aponta a senha de um arquivo de configuração também na saída do `grep`, com espaços
em volta do `=` e sem o número da linha. A senha que tem um espaço ainda pode ir para a lista, sem aviso: leia a lista
antes de usá-la.

### Os comandos do `README.md` pediam nomes que executam uma ação

O exemplo de parâmetros rodava a lista inteira com `?FUZZ=1`, e ela tem `excluir`, `editar` e `enviar`. O comando que
tira os nomes de ação só tirava a grafia exata de `01-actions.txt`: `gerar-boleto`, `estornar`, `finalizar-compra`,
`sign-out` e `logout_all` ficavam. Ele só servia às listas de `lists/content/`, e nenhum exemplo usava a lista filtrada.

**Por quê.** Quem segue o `README.md` num sistema em produção podia apagar um registro, emitir uma cobrança ou encerrar
a própria sessão.

**Como funciona.** O arquivo `lists/actions.grep` tem uma expressão por linha, e um comando só, `grep -viEf`, serve a
qualquer lista, inclusive a do alvo. Ele procura a raiz do verbo e, nos verbos que também começam uma palavra comum, o
verbo seguido do objeto. Por isso tira `gerar-boleto`, `gera_boleto.php`, `cancelaPedido` e `restoreBackup`. Os exemplos
com a `-top1k`, com os parâmetros e com a lista do alvo usam a lista já filtrada. O valor dos parâmetros passa a ser
`zz9`, que não é o número de um registro.

Da `-top1k` saem 125 linhas, da completa, 179, dos parâmetros, 25, da combinada, 564, e das listas por tecnologia, 358
linhas diferentes. Os nomes que só mostram algo, como `listar` e `detalhes`, agora ficam. Nenhuma lista muda.

**Onde está.** `lists/actions.grep`, o `README.md`, os cuidados de `lists/frameworks/README.md` e a regra em
`docs/contributing/lists.md`.

**Limites.** O filtro só conhece os verbos e os objetos escritos nele. De 750 nomes de ação montados para conferi-lo, 92
passam, como `copiar_pedido.php`, `sangria.php` e `clone.php`. Ele foi ajustado com esses mesmos nomes, então num
sistema de verdade a sobra pode ser maior. Ele tira alguns nomes que não agem, como `pagar-me`, `estornos`,
`refresh_token`, a tela `setup/` do phpMyAdmin e tudo de uma pasta `install/`. Um parâmetro que só reage ao `1`, como
`debug`, não aparece com `zz9`. O `grep` não existe no PowerShell: é preciso o Git Bash ou o WSL. O arquivo foi lido
pelo `grep` do GNU, 3.0 e 3.12, e não pelo do BSD nem pelo do BusyBox. Nada foi testado contra um sistema de verdade.

**Testes.** `crates/wlbr-lists/tests/actions.rs` confere os nomes que têm de sair, cada verbo com um objeto em seis
grafias, e os que têm de ficar, que a lista da primeira passada não tem nenhum, e que o `README.md` só manda parâmetros
de uma lista filtrada. Sem qualquer uma das expressões, um teste falha.

**Referências.** [ADR-0020](../adr/0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md) e
[ADR-0023](../adr/0023-the-first-pass-list-is-a-separate-selection-without-actions.md).

**Para quem usa:** o comando que tira os nomes de ação antes de um teste em produção agora serve a todas as listas e
tira também nomes como `gerar-boleto`, `estornar` e `sign-out`. Os exemplos de parâmetros deixam de mandar `excluir=1`.
Se você salvou os comandos antigos, troque-os.

### O `wlbr target` apontava uma query comum como senha

`https://loja.exemplo/ir?volta=http://intranet:8080&q=@bia` era apontado como senha, e não tem nenhuma. O mesmo valia para
`&hora=10:30&autor=@bia`, para `&family=Inter:wght@400`, de um link de fonte, para `&scope=read:org+user:email`, de um login
com OAuth, e para um JavaScript como `axios.post('https://loja.exemplo/a?volta=http://loja',{a:'ana@loja.exemplo'})`.

**Por quê.** Um aviso à toa em linhas comuns esconde os que importam.

**Como funciona.** A busca de `://usuário:senha@` aceitava o resto de uma query no lugar do usuário ou da senha. Agora,
num endereço que já está dentro de uma query, o que tem `&nome=` antes do `:`, ou depois de um número que pode ser a
porta, é o resto dela. Numa URL depois de um `=`, a credencial é procurada só até o primeiro `&nome=`. Depois da aspa
simples que a fecha, só um campo com nome de senha é procurado, e não mais a credencial, o documento e o e-mail. Nenhum
nome entra ou sai da lista.

**Onde está.** `has_a_login_before_a_host`, em `crates/wlbr/src/target/logins.rs`, `has_a_secret_in_a_value`, em
`target/urls.rs`, e `whole_values`, em `target/values.rs`.

**Limites.** Algumas formas de senha deixam de ser apontadas, porque são iguais a uma linha comum. Num parâmetro, a que
começa por um número de 80 a 65535 seguido de `&nome=`, como em `?u=mysql://ana:8080&b=1@10.0.0.5`: num `.env` ou num
texto, ela continua apontada. E, depois de um parâmetro com uma URL, a credencial no fim da linha, como em
`?service=https://loja.exemplo/cb&renew=true:ana:Abc123`, e a que não tem o `://`, como em
`?url=http://loja.exemplo&proxy=ana:Abc123@10.0.0.5:3128`. E, colado depois da aspa simples que fecha uma URL, o que não
tem nome de senha: a credencial, como em `['--url=https://loja.exemplo/a','--proxy=ana:Abc123@10.0.0.5:3128']`, a senha
ao lado de um e-mail num código e um CPF. Com um espaço depois da vírgula, ou sem a URL depois de um `=`, essas linhas
já não eram apontadas. Continua a ser apontado à toa o site com porta seguido de uma vírgula e de um `@`, como em
`?volta=http://intranet:8080,@bia`, e o que é o primeiro campo de um formulário.

**Testes.** Unitários em `target.rs`, `target/logins.rs` e `target/values.rs`. De 8 mil linhas inventadas sem senha, em
oito formas, 5.742 eram apontadas, e agora nenhuma. De 120 mil logins inventados com `://`, em 15 formas, 284 deixam de
ser apontados, todos com o número e o `&nome=` acima. De 32 mil senhas num campo com nome, em quatro formas com aspas,
nenhuma deixa. Em 57 mil linhas de código público, nenhum nome e nenhum aviso mudou.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa de apontar como senha um link comum, como o de um login com OAuth, o de uma fonte
ou o de um site com porta dentro de um parâmetro. A lista não muda.

## Removido

### O `wlbr` publicado deixa de ter os comandos de quem mantém as listas

O `generate`, o `verify`, o `combine` e o `diff` saíram do `wlbr`, com a opção `--root`, que o `target` não usava. O
programa fica com o `target`.

**Por quê.** O `generate`, o `verify` e o `combine` leem as pastas deste repositório, e fora dele não têm o que ler. O
`diff` compara qualquer lista com o SecLists, mas é uma métrica de quem mantém as listas. Os quatro apareciam na ajuda
ao lado do `target`, e confundiam quem baixou o programa para um teste.

**Como funciona.** Eles são agora do `wlbr-lists`, um pacote interno em `crates/wlbr-lists`, que não se publica e
importa do `wlbr` as regras que os dois usam. O `just lists`, os hooks e o CI chamam o `wlbr-lists`, com as mesmas
conferências. A mensagem de uma lista fora de sincronia passa a dar o comando inteiro,
`cargo run -p wlbr-lists -- generate`.

**Onde está.** `crates/wlbr-lists`, `crates/wlbr/src/bin/wlbr`, `deny.toml`, `justfile`, `.pre-commit-config.yaml` e
`scripts/refactoring/cli_snapshot.py`, que passa a comparar os dois programas.

**Limites.** Quem chamava um dos quatro pelo programa publicado recebe um erro de argumento, com o código `2`, e precisa
do repositório e do Rust.

**Testes.** A saída dos cinco comandos nos 31 casos de antes é a mesma, menos a ajuda do `wlbr`, o nome do programa e as
mensagens que citam o comando. Dois casos novos gravam a ajuda do `wlbr-lists`. Nenhuma lista mudou.
`the_published_program_only_has_what_a_test_uses` falha se o `wlbr` ganhar outro comando ou voltar a ter o `--root`,
`the_binary_never_embeds_list_files` lê agora os dois pacotes, e
`target_refuses_a_broken_link_in_the_place_of_a_list` guarda um caso do `target` que nenhum teste via.

**Referências.**
[ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md#o-pacote-das-listas) e
[ADR-0008](../adr/0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md).

**Para quem usa:** o `wlbr` só tem o comando `target`, o que se usa num teste. Os que geravam e conferiam as listas do
projeto, e o que comparava uma lista com o SecLists, não vêm mais no programa: rodam a partir do código. As listas
prontas não mudam.

## Build e publicação

### O job de dependências deixa de usar uma action abandonada

O job `dependencies`, obrigatório para o merge, instala o `cargo-audit` pela `taiki-e/install-action` e roda `cargo
audit`. Antes, ele usava a `rustsec/audit-check@v2`.

**Por quê.** O repositório da `audit-check` foi arquivado em 14/12/2026, sem suporte, e a `v2` pede o Node 20, que o
GitHub retirou e hoje força para o 24. Se ela parasse de rodar, nenhum pull request entraria na `main`. Ela também
compilava o `cargo-audit` em cada rodada, o que levava de dois minutos e meio a três.

**Como funciona.** A `install-action`, que os jobs `quality` e `coverage` já usam, baixa o programa pronto da release do
`cargo-audit` e confere o hash. O comando é o mesmo do `just audit`. O nome do job não muda, e por isso a proteção da
`main` também não.

**Onde está.** `.github/workflows/ci.yml`, e a tabela dos jobs em `docs/contributing/ci.md`.

**Limites.** Como antes, só um aviso de vulnerabilidade reprova: um de pacote sem manutenção aparece no log e não
bloqueia. O resultado continua só no log.

**Testes.** O job só roda no GitHub, e quem o prova é o próprio pull request.

## Testes

### O que o `wlbr target` lê passa a ser conferido contra a saída real das ferramentas

Um teste passa ao `target` mais de 300 linhas soltas e a saída de 13 ferramentas, e falha se um nome, um parâmetro ou um
aviso é outro. Antes, só se via o que mudou comparando à mão com a última versão publicada, com linhas de fora do
repositório. Por isso, dois defeitos que tiravam nomes chegaram à `main`.

**Como funciona.** O resultado de cada linha e de cada saída fica guardado, lido como um arquivo passado direto e como
um arquivo numa pasta. Quando a leitura muda, o teste mostra cada caso como era e como ficou e diz que arquivo copiar, e
a mudança aparece no diff do pull request. Outro teste recusa um nome ou um parâmetro com um pedaço das senhas
inventadas, fora dos limites conhecidos. Um terceiro sorteia linhas e confere que a trava contra segredo não põe nome
novo, não cala um aviso e não tira um nome sem avisar.

As saídas são do `curl`, do `feroxbuster`, do `ffuf`, do `gobuster`, do `grep`, do `httpx`, do `hydra`, do `john`, do
`katana`, do `nikto`, do `nmap`, do Python e do `ripgrep`, com a versão no nome. Elas foram gravadas contra uma loja,
uma pasta e hashes inventados, na própria máquina e sem rede. Nenhuma senha delas vai para a lista. Medida como o
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) manda, quatro das 71
formas de linha com senha passavam do limite, todas do mesmo caso: a de um `mysql://` na saída do `grep` ou do `rg` num
arquivo como `.env.local`, com 2 senhas em cada 100. O conserto está em Corrigido, nesta versão.

**Onde está.** `crates/wlbr/tests/reading.rs`, que o hook de commit roda também quando só as linhas mudam, a pasta
`crates/wlbr/tests/reading`, com um `README.md` que diz como gravar outra saída, e
`the_lock_never_adds_a_name_nor_hides_what_it_takes`, em `target.rs`. A página de [testes](../contributing/testing.md)
manda acrescentar os casos de cada mudança na leitura.

**Limites.** O resultado guardado é o de hoje, com o que o `target` ainda não lê: a tela do `ffuf`, do `gobuster` e do
`nikto`, o XML do `nmap` e o destino de um redirecionamento, por exemplo. [A lista do alvo](../guide/target-list.md)
passa a contar esses limites. O Burp, o `gau`, o `nginx` e o Apache não foram rodados, e as linhas deles seguem o
formato conhecido. O servidor usado na gravação não está no repositório.

**Testes.** Foram feitas 288 quebras de propósito, cada uma com uma função da leitura trocada por uma resposta fixa. Em
285, um destes testes falha. As outras três são da opção `--host`, que eles não usam, e os testes antigos as percebem.
Cada conserto da leitura no [registro de bugs](../bugs/target.md) também foi comparado com o programa de antes dele, e
em todos pelo menos uma linha muda. O script das quebras não está no repositório.

## Documentação

### A lista do alvo e a instalação do `wlbr` ganham páginas próprias

O `README.md` tinha 38 KB, e 60% dele era sobre o `wlbr target`, quase metade disso sobre as senhas que ainda podem
passar. Ele é também a capa do site, e cada conserto do comando mudava o mesmo trecho.

**Como funciona.** O texto foi para `docs/guide/target-list.md`, com títulos para o menu e a busca, e segue a ordem do
trabalho: montar, conferir, tirar os nomes de ação e só então rodar, agora com limite de velocidade. A instalação foi
para `docs/guide/install.md`, com os comandos para descompactar e pôr no `PATH` no Linux e no Windows. No `README.md`
ficam o comando, três cuidados e os links.

**Onde está.** `docs/guide`, `README.md`, `mkdocs.yml`, o mapa em `docs/README.md` e as páginas que citavam o trecho.

**Limites.** Os comandos de instalação foram rodados com os pacotes da `0.1.0-rc.3`, num Windows 11, com o PowerShell
5.1, e num Ubuntu 26.04, pelo WSL. O atestado do pacote de Linux foi conferido no Windows, e nada foi testado em outra
versão do PowerShell.

**Testes.** Os 212 trechos de código que o texto antigo citava estão na página nova, conferidos por um script que não
está no repositório. `no_example_sends_parameters_from_a_list_with_actions` lê agora as duas páginas.

### Uma regra diz quando uma senha que passa vira issue, e o que falta para a versão final

O registro de bugs trata a senha na lista do alvo como um defeito alto, e o `README.md` listava várias formas em que ela
ainda passa, sem dizer quais seriam consertadas.

**Como funciona.** O ADR-0017 passa a decidir pela medida, com 4.000 senhas inventadas em cada forma de linha. Vira
issue a forma que uma ferramenta ou um arquivo comum escreve, se passa uma senha em cada 100, e qualquer outra, se passa
uma em cada 10. Três casos nunca viram: só falta o aviso, só sobra uma palavra na linha, como numa wordlist, e a linha
tanto pode ser um login como um caminho ou uma conta do Windows, como `maria/Abc123` e `maria.silva\Abc123`. O resto é
um limite, escrito em [a lista do alvo](../guide/target-list.md) com a proporção. O ADR-0021 e a página de versões dizem
o que conferir antes da `0.1.0`: nenhum defeito alto em aberto, nenhuma forma de senha que a tabela manda consertar, o
ensaio feito, tudo o que está planejado com uma issue, e o código do último pré-lançamento.

A medição está em [a lista do alvo](../guide/target-list.md). Passar a pasta, e não o arquivo, resolve boa parte das
formas que passam mais. A entrada da senha com parêntese, no registro de bugs, passa de média a alta, como a tabela de
severidade manda.

**Onde está.** `docs/adr/0006`, `docs/adr/0017`, `docs/adr/0021`, `docs/releases/README.md`, `docs/bugs`,
`docs/guide/target-list.md` e o `CLAUDE.md`.

**Limites.** As senhas são inventadas, e a proporção numa lista vazada de verdade pode ser outra. Das linhas, 394 foram
escritas à mão, a partir do formato conhecido de cada ferramenta ou arquivo, e 71 saíram de 13 ferramentas rodadas
contra dados inventados. Nada confere a conta nem a lista da versão final.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) e
[ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

### As páginas foram lidas contra o programa antes da `0.1.0-rc.4`

Frases da lista do alvo, das convenções e destas notas prometiam demais ou não valiam mais.

**Como funciona.** Cada exemplo da lista do alvo foi rodado no programa, nos dois modos. A página passa a dizer que, na
saída do `grep`, o que vem depois de um número de nove dígitos ou mais é tomado por senha, que a senha de uma conta do
Windows depois de um caminho sem o site passa também numa pasta, como em `/entrar;LOJA\maria:Abc123`, e que algumas
linhas soltas de base64 ainda dão um nome num arquivo passado direto.

**Onde está.** `docs/guide/target-list.md`, `docs/contributing/design-principles.md`, `docs/contributing/lists.md`,
`docs/contributing/privacy.md`, esta página e a skill `review-lists`.

**Limites.** Nada confere estas frases sozinho: a próxima mudança do programa pode deixar uma delas velha.
