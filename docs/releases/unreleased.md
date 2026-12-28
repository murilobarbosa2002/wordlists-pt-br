# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** As listas ganham uma seleção de 150 linhas para a primeira passada em cada site. O `wlbr target` lê a
  pasta inteira de um teste, com a saída do `httpx`, do `katana` e de um CSV como ela vem, e, com o `--host`, deixa de
  fora as URLs de outros sites. Uma lista do alvo feita com uma versão anterior pode ter uma senha: gere-a de novo. A
  documentação ganha um site, com menu e busca. Ela foi revista contra o código, diz o que fazer com um dado pessoal
  numa versão publicada e resume a redação vigente da LGPD. A release da `0.1.0-rc.0` foi apagada do GitHub, porque o
  programa de Windows dela levava uma biblioteca da Microsoft sem autorização clara para isso: quem o baixou deve
  trocá-lo pelo desta versão.

## Adicionado

### Uma lista de 150 linhas para a primeira passada

`lists/content/directories-first-pass.txt` junta os nomes mais usados do núcleo e todos os que revelam a tecnologia do
alvo, como `.git/HEAD` e `wp-login.php`. Os nomes que costumam executar uma ação numa visita ficam de fora.

**Por quê.** Quem testa com cuidado faz de 1 a 5 requisições por segundo, e a `-top1k` leva de 3 a 17 minutos por site.
Nela, os nomes que revelam a tecnologia só começam na posição 795, e `logout` está na terceira linha.

**Como funciona.** Duas diretivas novas valem para o arquivo inteiro do vocabulário: `#! technology` põe os termos na
lista, e `#! action` os tira, mesmo que estejam em outro arquivo. O `01-actions.txt` ganhou 96 nomes que já estavam no
núcleo, como `logout`, `cancel` e `cron`. A lista só é gerada quando a de caminhos passa de 150 linhas. As outras listas
não mudam.

**Onde está.** `build_first_pass`, em `crates/wlbr/src/generate.rs`, e as diretivas em `directives.rs`.

**Limites.** A ordem dela não foi medida. Um nome de ação que faltar em `01-actions.txt` pode entrar nela, e nada
confere. `.env` e `actuator/env` podem devolver segredos do alvo, e `backup.zip`,
`dump.sql` e `storage/logs/laravel.log`, dados pessoais.

**Testes.** Unitários em `generate.rs` e `directives.rs`, o comando inteiro em `crates/wlbr/tests/cli.rs`, e a lista
gravada em `crates/wlbr/tests/first_pass.rs`.

**Referências.** [ADR-0023](../adr/0023-the-first-pass-list-is-a-separate-selection-without-actions.md).

**Para quem usa:** há uma lista nova, `directories-first-pass.txt`, com 150 linhas, para a primeira passada em cada
site. Ela deixa de fora os nomes que costumam executar uma ação, como `logout` e `excluir`. Está no código desta versão,
em "Source code", porque o pacote do `wlbr` não traz as listas.

### O `wlbr target` lê uma pasta, filtra pelo site e limita a lista

Três opções do `wlbr target`: `--urls` aceita vários arquivos e pastas, `--host` escolhe de que sites saem os nomes, e
`--max` limita o tamanho de cada lista. Antes, ele lia um arquivo só e aproveitava todos os sites.

**Por quê.** As URLs de um teste vêm de várias ferramentas, em vários arquivos, com sites de terceiros no meio. Era
preciso juntar e filtrar tudo com outro comando, e cortar a lista depois.

**Como funciona.** O `--host` aceita um domínio ou um IP e vale também para os subdomínios. Um caminho sem o site entra
sempre, e o comando diz quantos foram. O aviso de senha e de dado pessoal continua valendo para todas as URLs, e diz o
arquivo e a linha. Numa pasta, um arquivo binário, uma pasta que começa com ponto e uma cópia deste repositório são
pulados, e um atalho não é seguido. Um arquivo ou uma subpasta que não abre é citado, sem parar o comando. Numa pasta,
uma palavra sozinha na linha só é lida com a `/` na frente, com parâmetros ou com uma credencial depois de um domínio,
porque pode vir de uma wordlist ou de uma lista de usuários. Do nome de um arquivo, a mensagem corta o que vem depois de
`?` ou `@` quando há um `=`, porque uma cópia do site feita com o `wget` leva os parâmetros no nome.

**Onde está.** `visit_sources`, em `crates/wlbr/src/bin/wlbr/target/sources.rs`, `Site`, em
`crates/wlbr/src/target/sites.rs`, e `count_names` e `build_target_lists`, em `crates/wlbr/src/target.rs`.

**Limites.** O código de resposta não é lido: um nome que deu 404 entra na lista se a ferramenta o gravou. Uma wordlist
com `/` na frente de cada linha entra na lista. Um arquivo é tido como binário por um byte zero nos primeiros 8.000, e
cada arquivo de texto é lido inteiro na memória. O nome de um arquivo não é lido como URL. A ordem dos nomes não foi
medida contra um alvo.

**Testes.** Unitários em `target.rs`, `target/sites.rs`, `target/urls.rs` e `text_decoding.rs`, e o comando inteiro, com
uma pasta de teste inventada, um arquivo e uma subpasta que não abrem e um atalho, em `crates/wlbr/tests/target.rs`.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` lê de uma vez a pasta inteira do reconhecimento. O `--host` tira da lista os nomes
das URLs de outros sites e deixa os do alvo e dos subdomínios, e o `--max` limita o tamanho dela. Um caminho sem o site,
como `/painel` num log, e os campos de um formulário entram sempre, e o comando diz quantos foram.

## Corrigido

### O `wlbr target` lê a URL em qualquer parte da linha

O comando só lia a URL que estava sozinha ou no começo da linha. Uma linha de JSON, uma URL entre aspas ou em outra
coluna de um CSV era ignorada, e a senha que estivesse nela não era apontada.

**Por quê.** O `httpx` e o `katana` gravam JSON, e quem os usa tinha de extrair as URLs antes. E o aviso de senha não
olhava o arquivo inteiro.

**Como funciona.** De cada linha saem as URLs `http`, `https`, `ws` e `wss` que estão sozinhas, entre aspas ou depois de
um espaço, de uma vírgula ou de outro separador, menos a que está dentro de um parâmetro de outra. Sai também um caminho
que esteja sozinho, no começo, no fim depois de colunas ou depois de um método HTTP. Um caminho no meio de uma frase,
que antes virava nome, não vira mais. A URL acaba no fechamento sem par, e por isso `filtro[nome]` e `Clientes(1)` ficam
inteiros. A mensagem diz quantas linhas não tinham URL, e o aviso de dado pessoal conta linhas, e não URLs.

**Onde está.** `find_urls`, em `crates/wlbr/src/target/urls.rs`, o primeiro arquivo da pasta que o
[ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md) prevê.

**Limites.** Uma linha sem URL não passa pela busca de senha, a não ser uma [linha de
configuração](#o-wlbr-target-aponta-a-senha-de-uma-linha-de-configuração). No meio de uma linha e sem aspas logo antes
dela, a URL depois de um nome com ponto ou hífen, como em `http.url=`, ou de um nome colado a `;`, `,` ou aspas, como em
`content="0;url=https://..."`, não é lida, e a senha num parâmetro dela não é apontada. Um CPF com pontos sozinho na
linha é tomado pelo nome de um site. Num `robots.txt`, `Disallow:/painel`, sem o espaço, se perde com o `--host` ou numa
pasta, e uma linha com um comentário no fim, sempre. Num log, a página de onde a visita veio também entra, mesmo de
outro site, a não ser com o `--host`. No JSON do `katana` com o corpo da resposta, os links da página com `http://` ou
`https://` também entram, e os relativos, não. Num CSV sem aspas com a URL na primeira coluna, uma coluna com barra,
como `text/html`, ainda pode virar nome. Uma vírgula seguida de outra URL separa as duas, mesmo dentro de um parâmetro.

**Testes.** Unitários em `target/urls.rs`, e o comando inteiro, com a forma da saída do `httpx`, do `katana` e de um
CSV, em `crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` agora lê direto o JSON do `httpx` e do `katana`, um CSV, o XML do Burp, um log, um
`sitemap.xml` ou uma nota, e aponta a senha em cada URL que lê. As mensagens dele mudaram.

### O `wlbr target` reconhece uma credencial vazada

Uma linha como `https://loja.exemplo/entrar:maria:Abc123`, com o endereço, o usuário e a senha, punha
`entrar:maria:Abc123` na lista do alvo e não era apontada.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele.

**Como funciona.** O endereço é separado do usuário e da senha antes de a URL ser aberta: a linha é apontada, e só o
endereço dá nomes. Vale com a credencial colada ao site, como em `https://loja.exemplo:maria:Abc123`, que antes contava
como linha sem URL, e numa pasta, sem o `https://`. Ficam como estavam uma hora, uma porta, um endereço MAC, um URN, um
ARN, o `:w:` do SharePoint, um serviço do Kubernetes, como `http:grafana:80`, e um parâmetro com `:` no nome.

**Onde está.** `address_before_a_credential`, em `crates/wlbr/src/target/credentials.rs`.

**Limites.** A credencial não é apontada com outro separador, como `;` ou `|`, no valor de um parâmetro, como em
`?id=1:maria:Abc123`, na ordem `maria:Abc123:loja.exemplo` sem o `https://`, com o domínio do Windows separado por `/`,
como em `entrar:LOJA/maria:Abc123`, nem colada ao site com um usuário só de números que caiba numa porta. Nesses
formatos, um pedaço da senha ainda pode virar nome. Sem a senha, como em `entrar:maria:`, o usuário fica na lista. Um
nome que só tem a mesma forma, como `org.exemplo:biblioteca:1.0`, é apontado, e o que vem depois dele não vira nome.

**Testes.** Unitários em `target/credentials.rs` e `target.rs`, e o comando inteiro, com uma pasta, em
`crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` aponta a linha de uma lista de credenciais vazadas, com o endereço, o usuário e a
senha separados por dois-pontos, e deixa a senha fora da lista. Uma lista feita com a `0.1.0-rc.0` ou a `0.1.0-rc.1` a
partir de credenciais vazadas, de formulários ou de um `.env` pode ter a senha ou um pedaço dela: gere-a de novo e não
use a antiga.

### O `wlbr target` lê o corpo de um formulário

A senha de `usuario=ana.silva&senha=Abc123` não era apontada, por causa do ponto. E de `usuario=ana&senha=Abc/xyz`, o
pedaço `xyz` da senha ia para a lista.

**Por quê.** O corpo de um `POST` está no XML do Burp e em requisições salvas, e nada dizia que ele não tinha sido
conferido.

**Como funciona.** Um texto sozinho na linha com dois campos ou mais, como `nome=valor&nome=valor`, é lido como
parâmetros, e não como o endereço de um site. Os nomes dos campos vão para a lista de parâmetros, e nenhum valor vira
nome, a não ser depois de um `&` sem codificar. Vale para o corpo que o Burp grava, com `]]></request>` no fim da linha,
e para um campo com um endereço dentro. Um `usuario:senha@` num endereço dentro de um parâmetro é apontado também com um
IP ou um símbolo em volta do `@`.

**Onde está.** `form_in`, em `crates/wlbr/src/target/urls.rs`.

**Limites.** Não são lidos como formulário o que está dentro de um JSON ou no meio de um comando, como no `curl -d`, e o
XML do Burp gravado em base64. Entre aspas ou num `multipart/form-data`, a senha pode não ser apontada e ainda pode ir
para a lista. Um campo só, como `DB_PASSWORD=...`, é uma [linha de
configuração](#o-wlbr-target-aponta-a-senha-de-uma-linha-de-configuração). Um caminho no valor de um campo, como em
`volta=/painel`, não vira mais nome, porque ali também pode estar uma senha, e uma URL depois do formulário, na mesma
linha, não é lida. O formulário não diz de que site é: os campos entram mesmo com o `--host`. Cada campo conta uma vez
só, em quantos formulários estiver.

**Testes.** Unitários em `target.rs`, e o comando inteiro, com um XML do Burp, em `crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` aponta a senha no corpo de um formulário mesmo com ponto, barra ou endereço no texto,
e os campos dele entram na lista de parâmetros.

### O `wlbr target` aponta a senha que começa por um símbolo codificado

A senha de `https://loja.exemplo/entrar?senha=%23Abc123` não era apontada. O `%23` é o `#`, que o navegador codifica, e o
comando tomava o valor por vazio. O mesmo valia para `&` e `;`.

**Por quê.** Nada dizia que a linha tinha uma senha.

**Como funciona.** O nome do campo é decodificado, e o valor não: ele só conta como vazio se o símbolo estiver ali sem
codificar. Vale também num formulário e num endereço codificado dentro de outro parâmetro.

**Onde está.** `has_a_password`, em `crates/wlbr/src/target.rs`.

**Limites.** Sem codificar, um valor que começa por `#`, `&` ou `;` continua contando como vazio. Num endereço
codificado dentro de um parâmetro, um campo de senha vazio seguido de outro campo ou de um `#`, como em
`volta=%2Fentrar%3Fsenha%3D%26x%3D1`, é apontado sem ter senha.

**Testes.** Unitários em `target.rs`.

**Para quem usa:** o `wlbr target` aponta também a senha que começa por um símbolo codificado, como o `%23`, que é o
`#`.

### O `wlbr target` aponta a senha de uma linha de configuração

De um `.env` achado num teste, `DB_PASSWORD=Abc.123`, `DB_PASSWORD="Abc123"` e
`DATABASE_URL=mysql://root:Abc123@127.0.0.1:3306/loja` não eram apontadas. De `DB_PASSWORD=Abc/xyz` e de
`AWS_SECRET_ACCESS_KEY=Abc/xyz`, o `xyz` ia para a lista.

**Por quê.** Um arquivo de configuração com senha é um achado comum, e nada dizia que ele não tinha sido conferido.

**Como funciona.** Numa linha que é só `NOME=valor`, só o valor é lido. Ela é apontada quando o nome é de senha ou
quando o valor tem um login, como em `redis://:Abc123@10.0.0.5`, uma credencial, um documento, um e-mail ou um token
longo. Vale com ou sem aspas, com `export`, `declare -x`, `ENV`, `ARG`, `set`, `$env:` ou `-` antes, com espaço em volta
do `=`, comentada e para uma cadeia de conexão com `Pwd=...;`.

O valor só dá nomes se for um endereço: com `http://`, `https://`, `ws://` ou `wss://`, num arquivo e numa pasta, e um
caminho como `LOGIN_URL=/conta/entrar` só num arquivo passado direto, porque um `.env` também tem pastas do sistema.

**Onde está.** `setting_in`, em `crates/wlbr/src/target/settings.rs`, e `value_of_a_setting`, em `target/urls.rs`.

**Limites.** Não é um buscador de segredos. A senha não é apontada num JSON, num YAML, como `password: ...`, num XML,
como no `web.config`, com espaço e sem aspas, nem quando a linha tem duas variáveis. Uma linha que acaba em `;`, como
num código, é lida como antes: um pedaço do valor com `/` ainda pode virar nome. Uma chave curta, como em `API_KEY=...`,
também não é, e se o valor começa por `/`, vira nome num arquivo. São apontados à toa um valor de exemplo, como
`DB_PASSWORD=${SENHA}`, e um nome que só cita a senha, como `PASSWORD_MIN_LENGTH=8`. Um caminho que não começa por `/`,
como em `categoria=livros/autores`, não vira mais nome.

**Testes.** Unitários em `target/settings.rs` e `target.rs`, e o comando inteiro, com um `.env` numa pasta, em
`crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` diz em que linha de um `.env`, ou de outro arquivo com linhas `NOME=valor`, há uma
senha, e deixa o valor dela fora da lista. Numa linha com outra forma, como a que acaba em `;` ou a que tem um espaço no
meio da senha, um pedaço dela ainda pode entrar, às vezes sem aviso: leia a lista antes de usá-la.

### O `wlbr target` lê a URL depois de um `:`

Uma linha como `INFO:root:https://loja.exemplo/painel`, do log do Python, contava como URL lida e não dava nenhum nome.
De `recon/urls.txt:https://loja.exemplo/painel`, a saída do `grep -r`, entravam também `recon`, `urls.txt:https:` e
`loja.exemplo`. A senha de `maria:Abc123:https://loja.exemplo/entrar` não era apontada.

**Por quê.** São formatos comuns num reconhecimento, e a mensagem dizia que a URL tinha sido lida.

**Como funciona.** Um `:` colado antes de `http`, `https`, `ws` ou `wss` não impede mais a leitura, a não ser depois de
um `?`, e o que vem antes não dá nomes. Se for `usuário:senha`, a linha é apontada. Vale também com o endereço no meio,
como em `maria:https://loja.exemplo/entrar:Abc123`. Não contam como credencial um nível de log em maiúsculas, uma hora,
um arquivo, um disco do Windows, um IP com porta, um URN nem o `scm:git` do Maven.

Da saída do `grep`, o `arquivo:linha:` do começo sai antes de a linha ser lida. O resto passa por todas as regras: um
caminho, um formulário e uma linha de configuração também são lidos. O login de um endereço, como em
`mysql://root:Abc123@10.0.0.5`, passa a ser apontado também quando a linha tem outra URL.

**Onde está.** `addresses_in`, em `crates/wlbr/src/target/urls.rs`, `ends_with_a_credential` e `ends_with_a_user`, em
`target/credentials.rs`, e `line_found_by_grep`, em `target/grep.rs`.

**Limites.** Dois textos quaisquer antes da URL, como em `app:worker:https://loja.exemplo`, são tomados por credencial e
apontados à toa. Uma senha com `?`, `;`, `,`, `|`, aspas ou parênteses antes da URL não é apontada, e sem o `https://`,
a ordem `maria:Abc123:loja.exemplo` também não. Do `grep`, só sai o arquivo com uma extensão conhecida, como `.txt`,
`.log` ou `.env`. Um de código, como `.php` ou `.js`, precisa do número da linha, e um caminho com espaço ou a saída do
`git grep` numa revisão continuam como estavam.

**Testes.** Unitários em `target.rs`, `target/grep.rs` e `target/urls.rs`.

**Para quem usa:** o `wlbr target` lê a saída do `grep -rn` como se fosse o próprio arquivo, se ele tem uma extensão
conhecida, como `.txt`, `.log` ou `.env`. De um `.env.production`, de um `.sh` ou de um `.bak`, um pedaço da senha ainda
pode ir para a lista. Ele também lê a URL no log do Python e aponta uma credencial vazada quando o usuário e a senha vêm
antes do endereço.

## Build e publicação

### A release da `0.1.0-rc.0` foi apagada do GitHub

A release e os três arquivos dela saíram do GitHub em 2026-12-27. A tag `v0.1.0-rc.0`, o código e a [página do
changelog](0.1.0-rc.0.md) ficam.

**Por quê.** O programa de Windows dela levava dentro a biblioteca de C da Microsoft
([aspectos legais](../legal.md#código-de-terceiros-no-programa)). A `0.1.0-rc.1` não leva.

**Limites.** O zip do código da `0.1.0-rc.0` continua disponível pela tag. Ele não traz o programa.

## Documentação

### Toda mudança passa a trazer a documentação em dia

Um pull request agora conserta toda página que ele deixou errada, e diz na seção "Documentação" que páginas mudaram ou
por que nenhuma precisou mudar. Antes, a regra estava em partes, e só a skill `add-command` dizia que páginas abrir.

**Por quê.** As páginas citam o código pelo nome, e nenhum teste quebra quando uma delas fica para trás.

**Como funciona.** A página nova diz como procurar quem cita o que mudou e que páginas abrir para cada tipo de mudança.
Antes de fechar uma versão, as páginas são lidas contra o código.

**Onde está.** `docs/contributing/documentation-upkeep.md`, com ponteiros no `CONTRIBUTING.md`, no `CLAUDE.md`, no
modelo de pull request e na skill `pr-self-review`.

**Limites.** Nenhuma ferramenta confere se um texto ainda é verdade.

**Referências.** [ADR-0024](../adr/0024-every-change-ships-with-its-documentation-up-to-date.md).

### A documentação tem um site

A documentação fica em <https://murilobarbosa2002.github.io/wordlists-pt-br/>, com menu, busca, tema claro e escuro e a
interface em português, menos a caixa de busca.

**Por quê.** Ela só existia como arquivos no repositório, e quem queria usar as listas abria um `README.md` de cerca de
2.000 palavras.

**Como funciona.** `scripts/site/build_site.py` copia as páginas do repositório, acerta os links que mudam de lugar e
chama o Zensical. O workflow `site.yml` faz isso em todo pull request, com erro em link quebrado, e publica no GitHub
Pages quando a `main` muda. O check `site` passou a ser obrigatório para o merge, e agora são nove
([ADR-0011](../adr/0011-main-is-protected-and-only-accepts-merge-commits.md)). Nenhum texto é escrito só para o site.

**Onde está.** `mkdocs.yml`, `scripts/site/`, `.github/workflows/site.yml` e a página
[o site da documentação](../contributing/documentation-site.md).

**Limites.** A publicação não foi testada antes do merge, porque só roda num push para a `main`. O Zensical é beta. A
busca ignora acentos porque a montagem troca uma linha do código dele. O site mostra a `main`, e não a última versão.

**Testes.** `scripts/site/test_prepare_pages.py` e `scripts/site/test_build_site.py`.

**Referências.** [ADR-0022](../adr/0022-the-documentation-site-is-built-from-docs-with-zensical.md).

### O que fazer com um dado pessoal numa versão publicada

`docs/contributing/privacy.md` traz os passos de quem mantém, e o `SECURITY.md`, o que esperar de um relato.

**Por quê.** O zip do código de cada versão leva as listas, e uma versão publicada não se troca. Até aqui, o
`SECURITY.md` dizia que uma versão publicada continuava com o termo, e nenhuma página trazia os passos. Ele também
prometia publicar todo relato privado, o que republicaria o dado.

**Como funciona.** As versões com um dado que identifica uma pessoa ou um cliente, ou com uma credencial, são apagadas
com a tag. Um nome próprio que já estava na lista de terceiros sai na próxima versão. Limpar o histórico é decidido caso
a caso, antes do pull request que tira o dado. Um relato sobre um dado desses é fechado sem ser publicado.

**Onde está.** `docs/contributing/privacy.md` e `SECURITY.md`.

**Limites.** Os passos não foram ensaiados inteiros: o `--cleanup-tag` não foi testado numa versão imutável, nem a
limpeza do histórico neste repositório, de hashes SHA-256.

**Referências.** [ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

### A página legal cita a redação vigente da LGPD

Os trechos da lei citados em `docs/legal.md` foram conferidos na versão compilada do Planalto e no texto atualizado da
Câmara. Os dois trazem o mesmo texto, e nenhum trecho citado mudou. O resumo do artigo 12 ficou mais exato, e entraram o
§7º do artigo 7º, sobre outra finalidade para um dado público, e o artigo 48, sobre avisar a pessoa e a autoridade.

**Por quê.** O resumo vinha de um texto com versões empilhadas, e a própria página pedia para conferir a redação vigente
antes da `0.1.0`.

**Onde está.** `docs/legal.md`, `docs/sources.md`, `SECURITY.md` e a seção "Avisar a pessoa, a autoridade ou o
cliente", em `docs/contributing/privacy.md`.

**Limites.** É uma leitura do projeto, não um parecer jurídico. O texto da Resolução CD/ANPD nº 15/2024 não foi lido: o
prazo de três dias úteis vem da página da ANPD.

### A documentação foi revista contra o código

Duas leituras das páginas contra o código, as listas e os workflows, a segunda antes de fechar esta versão, corrigiram
textos desatualizados e contradições.

**O que quem usa precisa saber.** O `README.md` diz qual é a versão atual e como fixar a versão das listas. O aviso
sobre os termos que executam uma ação vem antes dos comandos. A seção do `wlbr target` ganhou três limites que o
programa sempre teve: uma linha que ele ignora não passa pela busca de senha e de dado pessoal, o que vem depois do `#`
não vira nome, e `login.php` sozinho é tomado pelo nome de um site. Ela diz também que nomes contam como senha, que
senha passa sem aviso e que o comando grava dois arquivos. O exemplo do `feroxbuster` não visita mais os links das
páginas, o da primeira passada limita a velocidade, e há um comando para tirar os nomes de ação de uma lista.

**O que quem contribui precisa saber.** O `just check` é só o que o job `quality` roda: o `just hooks` entra no caminho
de toda mudança. A página de montar a máquina ensina o caminho do fork, pede um linker de C e traz os comandos do Python
no Ubuntu, que recusava o de antes. O merge também espera as conversas da revisão resolvidas.

**O que mudou nos ADRs.** Uma versão publicada pode ser apagada também por um problema de licença
([ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). Os ADRs 0002, 0007,
0009, 0015, 0018 e 0019 foram emendados, sem mudar a decisão.

**Onde está.** `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/`, `.github`, `.claude` e o cabeçalho do índice em
`scripts/changelog/changelog.py`.

**Limites.** O caminho do fork não foi testado neste repositório, de hashes SHA-256. Os comandos do `ffuf` 2.1.0 e do
`feroxbuster` 2.14.0 foram rodados no Windows contra um servidor local de teste, e não contra um sistema real. O caminho
no Burp não foi testado.

### O modelo de sugerir termos recusa termo de teste ou de cliente

O modelo de issue pede a fonte do termo e tem uma caixa obrigatória contra termo de cliente ou de sistema real. Esta
mudança já saiu na `0.1.0-rc.0`, no pull request #109, depois de a página dela ser fechada: a entrada fica aqui para não
faltar no histórico.
