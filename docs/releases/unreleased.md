# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` lê mais linhas de um log, de um HTML e de um `robots.txt`, e aponta um CPF ou CNPJ sozinho
  na linha. Ele também deixa fora da lista o pedaço de senha que ainda passava em vários formatos e o texto de uma chave
  privada, e aponta a linha em que ela começa. A senha com parêntese ou aspas antes do `@` volta a ser apontada, e a com
  `+` num `.env` passa a ser. O texto do projeto no perfil do mantenedor no GitHub passa a ser mantido neste
  repositório, em inglês, e muda junto com o projeto.

## Corrigido

### O `wlbr target` perdia uma URL, um CPF ou um caminho sem dizer

De `level=info http.url=https://loja.exemplo/painel?senha=Abc123 status=200`, nenhum nome saía e a senha não era apontada.
`529.982.247-25` sozinho na linha era tomado pelo nome de um site. `Disallow:/painel`, sem o espaço, se perdia com o
`--host` ou numa pasta, e `Disallow: /painel # privado`, sempre.

**Por quê.** São linhas comuns num reconhecimento, e a mensagem do comando não deixava ver a perda.

**Como funciona.** Uma URL depois de um `=` é lida com qualquer nome antes, como em `http.url=`, `--url=`,
`content="0;url=https://..."` e `--data "volta=https://..."`, a não ser que esteja dentro do caminho ou de um parâmetro
de outro endereço. O caminho dela acaba no primeiro sinal que não seja letra, número, `/`, `-`, `_`, `.` ou `~`, como em
`,token=...`: o que vem depois pode ser outro campo e não dá nome, nem um nome cortado no meio, como o de um e-mail. O
texto inteiro, com os campos colados à URL, passa pela mesma busca de senha, credencial, documento e e-mail das outras
URLs. É uma segunda leitura, separada da que já existia: ela só acrescenta nomes e avisos.

Um CPF ou CNPJ sozinho na linha, só com números ou com a pontuação dele, entre aspas ou parênteses ou com um `;` no fim,
é apontado, num arquivo, numa pasta e na saída do `grep`, e não dá nome. Um IP ou uma faixa de IPs não tem a forma de um
CPF.

Numa regra `Allow` ou `Disallow`, o espaço depois do `:` é opcional, o `*` do começo do caminho sai, e o comentário
também, como na [norma do `robots.txt`](https://www.rfc-editor.org/rfc/rfc9309.html).

**Onde está.** `urls_in_values`, em `crates/wlbr/src/target/values.rs`, `has_a_secret_in_a_value`, em `target/urls.rs`,
`path_of_a_rule`, em `target/robots.rs`, e `is_only_a_document`, em `pii.rs`.

**Limites.** Numa linha com outra URL, a que está colada a um símbolo como `-`, `+`, `#`, `]` ou `)` continua sem ser
lida. Também não dá nomes a que está dentro do valor de uma linha que é só `nome=valor`, como em
`level=info,http.url=https://...`, sem espaço. Um documento no meio de um texto sem URL, como em `cpf: 529.982.247-25`,
não é apontado. Um número de 11 ou 14 dígitos sozinho na linha que passe na conta do CPF ou do CNPJ por acaso, um em
cada cem, é apontado à toa, e um texto em maiúsculas com a forma de um CNPJ com letras também. Uma regra do `robots.txt`
que não tem um caminho com `/`, como `Disallow: *.php`, não é lida.

**Testes.** Unitários em `target/urls.rs`, `target.rs` e `pii.rs`, e o comando inteiro, com uma pasta, em
`crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` lê a URL depois de um nome como `http.url=` ou `--url=`, lê também a regra de um
`robots.txt` sem o espaço ou com um comentário no fim, e aponta um CPF ou CNPJ sozinho na linha.

### O `wlbr target` ainda punha um pedaço de senha na lista

De `DB_PASSWORD=Abc/xyz;`, `xyz` ia para a lista, e de `https://loja.exemplo/entrar:LOJA/maria:Abc123`, a senha inteira. O
mesmo valia para uma credencial separada por `;` ou `|`, para a saída do `grep` num `.env.production`, para o campo de senha
de um `multipart/form-data` e para `API_KEY=/abc/xyz`. Muitas dessas linhas não tinham aviso.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele.

**Como funciona.** A leitura da linha não muda. Depois dela, uma trava procura o trecho com cara de segredo, troca as
letras e os números dele por zeros e lê a linha de novo. Só fica na lista o nome que aparece nas duas leituras. Assim ela
só tira nome e só acrescenta aviso, e toda linha que perde um nome é apontada.

A senha acaba antes da próxima URL ou de uma requisição, como `POST /area`, e, sem aspas, antes do próximo `&nome=`. A
aspa de uma sonda de injeção, como em `?senha='&perfil=2`, não abre uma senha. O que tem nome de senha entra no aviso de
sempre, e o que tem nome de chave, no de token. O que só tem a forma de uma credencial, como `endereço;maria;Abc/xyz`,
sai num aviso próprio, para não esconder uma senha entre as linhas de um CSV.

**Onde está.** `secrets_in` e `without_secrets`, em `crates/wlbr/src/target/secrets.rs`, `value_of_a_field`, em
`target/field_values.rs`, `FormPart`, em `target/multipart.rs`, e `count_names`, em `target.rs`.

**Limites.** Um texto comum pode ter a forma de uma credencial, e a trava tira o nome: de
`https://loja.exemplo/pedidos;Vendas;Pedidos/Emitir`, sai `Emitir`, de
`https://loja.exemplo/wiki/Usuario:Maria/Testes:Rascunho/editar`, os dois nomes com `:` e o que vem depois deles no
caminho, e de `tem_senha=sim /conta/entrar`, o caminho. O nome fica se aparecer em outra linha.
`CLIENT_SECRET=/conta/chave` também perde os nomes, e num arquivo passado direto, `base=loja/pedidos;`. Entre as que
ainda vazam estão a credencial separada por vírgula, a senha que começa por `/` depois de `;` ou de `:`, a que tem um
espaço num formulário, a que está no próprio caminho, a de uma opção de comando, como `/p:Abc123`, a que está na linha
de baixo de `Password:`, a de um usuário em branco e a que começa por um número que pode ser a porta, como em
`https://ana:3306/Abc/x@loja.exemplo`: um site interno, como `http://intranet:8080/busca?email=ana@loja.exemplo`, tem a
mesma forma e dá os nomes. O `README.md` tem os casos conhecidos. Em um milhão de linhas de código público, das
bibliotecas do Rust e do Python, a lista não mudou, e um aviso apareceu à toa. Em 60 mil linhas de reconhecimento
inventadas, com portas, e-mails, sites internos e endereços dentro de uma query, nenhum nome que a `0.1.0-rc.2` dava se
perdeu. Em 21.600 com a senha vazia, uma aspa ou uma sonda, em 45 formas, 14 perderam um: `?senha='abc&perfil=1'` tem a
forma de uma senha entre aspas. Depois de uma senha vazia, ainda se perdem o caminho sozinho numa coluna, como em
`"usuario=ana&senha=" /entrar`, e a requisição entre colchetes ou com tabulação antes do caminho. Num CSV de verdade, o
aviso à toa deve ser mais comum, e isso não foi medido.

**Testes.** Unitários em `target.rs`, `target/secrets.rs`, `target/field_values.rs` e `target/multipart.rs`, com uma
propriedade que sorteia a senha, e o comando inteiro, com uma pasta e com uma linha longa, em
`crates/wlbr/tests/target.rs`.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de mais formatos, como `DB_PASSWORD=...;`, uma credencial
separada por `;` ou `|`, a que tem o domínio do Windows e a de um `multipart/form-data`. Um aviso novo diz que linhas
têm cara de credencial: confira-as, porque um CSV comum pode ter a mesma forma e perder um nome. Uma lista feita com uma
versão anterior a partir desses formatos pode ter a senha: gere-a de novo. Em alguns formatos, como uma credencial
separada por vírgula, um pedaço da senha ainda pode entrar: leia a lista antes de usá-la.

### O `wlbr target` punha pedaços de uma chave privada na lista

De um `id_rsa` passado direto, os pedaços da chave entre uma `/` e outra iam para a lista. Numa pasta, podia bastar uma
linha que começasse por `/`, e em um terço dessas chaves não havia nenhum aviso.

**Por quê.** O texto de uma chave é base64, que usa a `/`. Um `id_rsa` ou um `.pem` é comum entre os arquivos de um
teste, e o `ffuf` pediria os pedaços ao alvo.

**Como funciona.** Uma linha é de chave quando tem um trecho de 24 sinais ou mais em que maiúsculas, minúsculas e
números se alternam, como em base64, sem uma palavra entre as barras. Um nome composto de 8 letras ou mais também conta,
se começa por uma palavra, como `ConsultarCPF`, ou tem uma de 6 letras ou mais dentro, como `GetPedidos`. A partir de 60
sinais, a palavra é aceita, se o trecho começa como uma chave começa, por `M` e uma letra de `A` a `I`, ou por
`b3BlbnNzaC1rZXk`: uma chave Ed25519 inteira cabe numa linha só. As letras em volta do trecho têm de ser as mesmas da
linha do `-----BEGIN`, como o arquivo do `grep` ou a data de um log, ou nenhuma. Por isso `GET /convite/<ID>/aceitar`
não passa por chave.

Entre o `-----BEGIN` e o `-----END` de uma chave privada, se ao menos um terço das linhas é assim, nada dá nome, a não
ser uma linha com uma URL. Num `.ppk`, a chave do PuTTY, saem as linhas que o `Public-Lines` e o `Private-Lines` contam,
se a primeira tem a forma de base64 e todas, menos a última, têm os 64 sinais que o PuTTY põe em cada uma. Num
certificado, numa chave pública ou numa chave sem o `-----END`, como na saída de `grep -A5`, só saem as linhas de chave
e a mais curta que as fecha. Numa chave cortada ou num `.ppk`, a busca para depois de 10 linhas seguidas que não são
dela, para a frente ou para trás. Assim uma marca só citada num código ou numa anotação quase nunca esconde um nome.

Sem o `-----BEGIN`, como num `tail id_rsa`, as linhas são procuradas de trás para a frente, a partir do `-----END`. Sem
marca nenhuma, como num arquivo ordenado, sai a linha só de base64 com 60 sinais ou mais, com as vizinhas da mesma
largura, e ela é apontada com os tokens se dava um nome.

A linha do `-----BEGIN` de uma chave privada é apontada, também quando a chave inteira está numa linha, num JSON ou no
parâmetro de uma URL. Num `.ppk`, é a do `Private-Lines`, e num trecho sem o começo, a do `-----END`. O aviso passa a se
chamar "documento, e-mail, conta, senha ou chave privada". A linha que sai da lista continua a passar pela busca de
senha. Numa linha achada pelas marcas, só deixa de sair o aviso de token longo ou telefone, porque toda linha de uma
chave tem cara de token. Numa linha sem marca, ele sai.

**Onde está.** `lines_of_keys` e `private_keys_in`, em `crates/wlbr/src/target/pem.rs`.

**Limites.** Ainda vão para a lista a linha de uma chave numa saída com cor, como a do `grep --color=always`, e a de um
log em que as letras antes dela mudam a cada linha. De uma chave cortada, sem marcas ou de um arquivo ordenado, como o
do `sort -u`, às vezes a última linha dela e, mais raro, uma do meio que começa por `/` e tem um trecho com cara de
palavra. Se o corte cai no meio de uma linha, como o do `tail -c`, também o que sobra dela. Na saída do `grep` ou num
log, também a que não tem marca nenhuma ou está separada das marcas por 10 linhas seguidas de outra coisa. Num arquivo
ordenado, os nomes que caem entre as duas marcas podem se perder. Numa pasta, um trecho sem marca nenhuma sai da lista
sem ser apontado, se não dava nome. Logo depois de uma chave cortada, um caminho com número e sem nenhuma palavra, como
`/V2/CLIENTES`, pode ser tomado pela última linha dela, e num `.ppk` a que só falta a última, a rota seguinte também.
Uma rota com um ID comprido e sem uma palavra inteira nem um nome desses, como `/NFE/<ID>` ou `/GetConta/<ID>`, também é
tomada por linha de chave: perto de uma marca só citada, com 24 sinais ou mais, e em qualquer arquivo, com 60. Perto das
marcas citadas, ela pode levar as rotas vizinhas. Um texto que só cita o `-----BEGIN` de uma chave privada ou o
`Private-Lines` de um `.ppk` é apontado à toa.

**Testes.** Unitários em `target/pem.rs` e `target.rs`, e o comando inteiro, com uma pasta, em
`crates/wlbr/tests/target.rs`. Chaves descartáveis do `openssl` e do `ssh-keygen` foram postas em 59 formas, como a
saída do `grep`, um `diff` e um log. Das inteiras, nenhuma pôs um pedaço na lista, nem em outras 66 mil sorteadas. Das
cortadas num ponto qualquer e passadas direto, cerca de duas em cem deixaram um pedaço de 5 sinais ou mais da última
linha. De cerca de 40 mil nomes em volta de chaves e de marcas citadas, com tokens, IDs e rotas compridas no meio,
nenhum se perdeu. Com 300 `.ppk` inventados em cada uma de 11 formas, nenhum deixou um pedaço, contra até 212 antes. Dos
trechos sem o começo, em 7 formas, no máximo 9 de 300 deixaram, contra até 299. Com o corte no meio de uma linha, 88 de
250 deixaram o que sobrou dela, e a chave foi apontada em todos. De 177 mil nomes inventados, em 25 formas de lista com
marcas citadas, IDs, siglas e rotas compridas, perderam-se 359, todos em duas formas raras: a rota logo depois de um
`.ppk` a que só falta a última linha e a rota sem a barra ao lado de um token da mesma largura. De 6.489 arquivos
públicos, só saiu base64.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` tira da lista os pedaços de uma chave privada ou de um certificado, e aponta a linha
em que a chave privada começa. Vale também para a chave do PuTTY e para um trecho sem o começo. Ainda podem entrar os de
uma saída com cor, os de um trecho solto na saída do `grep` ou num log, a ponta de uma chave cortada no meio de uma
linha e, às vezes, a última linha de uma chave num arquivo ordenado: leia a lista antes de usá-la. Uma lista feita com
uma versão anterior a partir de um arquivo com uma chave pode ter pedaços dela: gere-a de novo.

### O `wlbr target` deixava passar a senha com parêntese, chave, `<`, `>` ou aspas

`https://ana:Abc)123@loja.exemplo/conta` não era apontado. A `0.1.0-rc.1` o apontava, e a `0.1.0-rc.2` deixou de apontar.

**Por quê.** A leitura encerra a URL num sinal desses, para achar a que está entre parênteses, numa tag ou entre aspas. O
que sobrava, `https://ana:Abc`, não tinha `@`: a linha só entrava na conta das linhas sem URL.

**Como funciona.** Uma busca a mais, na linha inteira, procura `://usuário:senha@` em que a senha tem um desses sinais.
Depois de `://nome:` só cabe uma porta, então um texto que não é número é senha. Um número também é, se não cabe numa
porta ou se o sinal logo depois dele não tem nada para fechar, como um `)` sem nenhum `(` antes na linha. Uma aspa junto
de um separador ou de um sinal de fechar é de um JSON ou de uma tag, `<senha>` ou `${SENHA}` é um modelo, e o que tem
`&nome=` é uma query: esta busca não os conta. A linha é lida também depois de decodificada, para achar o endereço
dentro de um parâmetro. Onde a URL acaba não muda.

**Onde está.** `passwords_with_a_sign` e `has_an_encoded_login`, em `crates/wlbr/src/target/logins.rs`.

**Limites.** O endereço com uma senha dessas é apontado, mas pode não dar nomes. Continuam sem aviso a senha que começa
por aspas ou tem uma aspa junto de um separador, a que começa por um número que pode ser a porta, a que tem `&nome=`, a
de um usuário com um desses sinais ou que é um e-mail, e a que está codificada num parâmetro e só tem `/`, `?` ou `#`. O
`README.md` tem os casos conhecidos.

**Testes.** Unitários em `target/logins.rs` e `target.rs`, com cada sinal. De 1.200 logins inventados, sozinhos na
linha, a `0.1.0-rc.1` apontava todos, a `0.1.0-rc.2`, 875, e agora são 1.188. De 12 mil com qualquer pontuação na senha,
em sete formas, como num parâmetro ou num `.env`, 680 ficam sem aviso, contra 2.878 antes. Em 36 mil linhas comuns, com
query, e-mail, tag, JSON, CSV, Markdown, uma sonda de injeção ou o endereço de um repositório Git, nenhum aviso e nenhum
nome mudou, e de 4 mil linhas de código público com `://` e `@`, só uma passou a ser apontada, e ela tem um login.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` volta a apontar a linha com um usuário e uma senha antes do `@` quando a senha tem um
parêntese, uma chave, `<`, `>` ou aspas, com poucas exceções. Se você conferiu um arquivo com a `0.1.0-rc.2`, rode de
novo.

### O `wlbr target` não apontava a senha com `+` num `.env` ou num parâmetro

`DATABASE_URL=postgres://ana:Abc+123@10.0.0.5:5432/loja` passava sem aviso. O mesmo valia para o endereço dentro de um
parâmetro ou de um formulário. Sozinho na linha, ele era apontado.

**Por quê.** Num parâmetro, o `+` vale um espaço, e a busca o trocava antes de procurar o usuário e a senha. Um login não
tem espaço, então nada era achado.

**Como funciona.** O login é procurado também no texto como ele está escrito. Se o que seria a senha começa por um
número que pode ser a porta, como em `?q=ver+http://loja:8080+com+a+@bia`, ou se tem `&nome=`, como em
`?url=http://loja:8080&text=Veja+isso+de+@bia`, o `+` é um espaço, e a linha não é apontada.

**Onde está.** `has_a_login_with_a_plus`, em `crates/wlbr/src/target/logins.rs`, e `find_sensitive_data`, em `target.rs`.

**Limites.** Continuam sem aviso, num `.env` ou num parâmetro, a senha que começa por um número de 80 a 65535 seguido de
um `+`, de um ponto ou de um separador, como `996+Abc` e `996.Abc+1`, a que tem `&nome=` e a de um usuário com um `+`.

**Testes.** Unitários em `target/logins.rs` e `target.rs`. De 14.900 logins inventados com um `+`, num `.env`, num YAML,
num formulário ou num parâmetro, 5.179 passavam sem aviso, e agora são 7. De 30 mil buscas e links comuns com `+`,
nenhum passou a ser apontado.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` passa a apontar a senha com um `+` num endereço de um `.env`, de um parâmetro ou de
um formulário, com poucas exceções, como a que começa por um número que pode ser uma porta. Se você conferiu um arquivo
desses com uma versão anterior, rode de novo.

## Documentação

### O card do perfil

O card do perfil, `.github/profile-card.md`, é o texto, em inglês, que o README do perfil do mantenedor no GitHub mostra
sobre o projeto. Um workflow do perfil o lê na `main` todo dia e troca os marcadores, como o da versão publicada e o do
número de listas por tecnologia.

**Por quê.** O texto ficava guardado no repositório do perfil e atrasava a cada mudança daqui.

**Como funciona.** O ADR-0025 abre a exceção ao ADR-0002 e pede que o card mude no mesmo pull request da mudança que ele
descreve. A tabela de documentação em dia diz quando conferi-lo, e o card entrou na leitura de antes de fechar uma
versão. As tags do card citam só o que o projeto já faz, e uma versão publicada não tira o aviso de que ele está em
desenvolvimento.

**Onde está.** `.github/profile-card.md`, o ADR-0025, a emenda no ADR-0002,
[`docs/contributing/documentation-upkeep.md`](../contributing/documentation-upkeep.md#o-card-do-perfil) e o que fazer se
um dado [vazar pelo card](../contributing/privacy.md#se-um-dado-vazar).

**Limites.** Nenhuma ferramenta daqui confere se o card diz o mesmo que o `README.md`. O perfil só muda depois que o
workflow de lá abre um pull request e ele é aceito. Um marcador desconhecido, ou um padrão que não acha nenhum arquivo,
faz o workflow falhar, e o perfil fica como estava. Se o arquivo some ou muda de nome, o perfil volta ao texto guardado
lá, se ainda houver um, ou mantém o que já mostra, sem aviso.

**Referências.** [ADR-0025](../adr/0025-the-profile-card-is-in-english-and-changes-with-the-project.md).

### O registro de bugs diz a versão de cada conserto

Cada entrada de `docs/bugs` ganha o campo **Versão:** a primeira que traz o conserto, ou "ainda não lançada". Os bugs do
`wlbr target` saem de `lists.md` para `target.md`, e cada página diz no começo o que ela cobre.

**Por quê.** Quem usa uma versão antiga não tinha como saber se ela tem o bug. O registro foi conferido contra as
issues, os pull requests e os commits, e faltavam cinco casos: a biblioteca de C da Microsoft no programa da
`0.1.0-rc.0`, o aviso escondido da lista de nomes, o login dentro de um parâmetro, a promessa de publicar todo relato
privado e a variável de teste que reprovou três pull requests. Uma data, uma categoria e três severidades estavam
erradas.

**Como funciona.** Uma senha ou chave que vai para a lista do alvo passa a ser de severidade alta, como as entradas mais
novas já diziam. Ao fechar uma versão, "ainda não lançada" vira o número dela. A leitura de antes inclui os aspectos
legais: um termo de licença que falta conferir trava a versão, também um pré-lançamento.

**Onde está.** `docs/bugs`, [fechar uma versão](README.md#fechar-uma-versão) e
[documentação em dia](../contributing/documentation-upkeep.md#antes-de-fechar-uma-versão).

**Limites.** Nada confere o campo, nem se "ainda não lançada" foi trocado pelo número ao fechar uma versão.

**Referências.** [ADR-0006](../adr/0006-every-fixed-bug-is-recorded-with-its-root-cause.md).

### Limites que faltavam e duas frases erradas do card

A leitura das páginas contra o programa, antes de fechar a versão, achou frases que prometiam mais do que ele faz.

- `README.md` e [privacidade](../contributing/privacy.md): a senha com um espaço antes de uma `/`, num parâmetro ou numa
  credencial, só é apontada se o endereço começa por algo como `https://` ou por `/`. Com um espaço em volta do `=`, a
  de `recon/my.cnf:3:password = Abc123` passa sem aviso. De uma chave cortada no meio de uma linha, o que sobra dela
  pode ir para a lista. Uma linha só de base64 que daria um nome é apontada, e as duas páginas não diziam.
- O card do perfil dizia que as listas comuns não têm `boleto` e `pix`, e o `raft-medium-directories` tem. Dizia também
  que as listas vêm só de fontes públicas, e há 41 caminhos de conhecimento geral.
- [Aspectos legais](../legal.md): a página diz o que a exceção da licença do GCC exige e que o `wlbr` cumpre. A licença da
  musl, que vai no programa de Linux, entra nas [fontes](../sources.md), com a data em que foi lida.
- [Arquitetura](../contributing/architecture.md): `find_outdated` acusa também um corte que a lista não alcança mais. O
  agente `architecture-reviewer` cita `describe_lines`, o nome atual da função.

**Por quê.** Quem confia num aviso que não sai deixa passar uma senha.

**Limites.** O programa não mudou.

**Referências.** [Antes de fechar uma versão](../contributing/documentation-upkeep.md#antes-de-fechar-uma-versão).
