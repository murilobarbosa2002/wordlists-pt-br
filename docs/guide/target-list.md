# A lista do alvo

O `wlbr target` monta uma lista com o vocabulário do próprio alvo, a partir das URLs que você já tem do teste, e aponta as linhas em que reconhece senha, chave, token, CPF, CNPJ, e-mail ou telefone ([o que ele não aponta](#o-que-ele-não-aponta)). Ele não usa a rede e aceita qualquer domínio. As variações que ele acrescenta são as do português: num site em inglês, de `vendor` sai também `vendores`. Veja [como instalar](install.md) e [um exemplo do que entra e do que sai](../../README.md#o-wlbr).

**A lista pode ter uma senha, o nome de uma pessoa ou uma ação do alvo, como `excluir`.** Siga os passos na ordem: montar, conferir e só então rodar.

**Esta página descreve o código da `main`.** A `0.1.0-rc.6` ainda corta o nome num acento que o log escreve como `\xC3\xA7`: a senha e o CPF depois dele não são apontados, e um pedaço da senha pode ir para a lista ([o que muda](../releases/unreleased.md)). As versões anteriores a ela deixam passar mais senhas, sem aviso, como a de `https://loja.exemplo/entrar?sair:Abc123` ([o que mudou](../releases/0.1.0-rc.6.md)), e as de antes da `0.1.0-rc.5` perdem também rotas, como as de um log em colunas e as de uma coleção do Postman. Use a [última](install.md#baixar), e refaça a lista que você montou com uma anterior.

## Montar a lista

Na pasta do teste, fora deste repositório, crie uma pasta para o que você juntou e ponha nela os arquivos. O nome é livre, e aqui é `recon`:

```bash
mkdir recon
gau alvo.exemplo > recon/gau.txt
```

O `gau` é só um exemplo, e consulta arquivos da internet. No Burp, use "Copy URLs" e cole em `recon/burp.txt`. Depois:

```bash
# Lê tudo o que está em recon/ e só aproveita o site do alvo
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt
```

As URLs podem vir do Burp, com "Copy URLs", do `gau`, do `katana` ou do `httpx`: uma por linha, no JSON dessas ferramentas (`katana -jsonl` e `httpx -json`), num CSV, no XML do Burp, do "Save items", com ou sem o base64, num `robots.txt`, num `sitemap.xml`, num log ou no meio de uma nota. O Burp, o `gau` e o Postman não foram rodados nos testes, e a leitura deles segue o formato conhecido: confira se as rotas que você viu neles entraram na lista.

Se elas não têm senhas, podem vir também de um arquivo só ou direto de outro comando. O `katana` acessa o alvo e segue os links das páginas, inclusive os de sair e de excluir: veja antes [como barrá-los](using-the-lists.md#as-rotas-do-javascript):

```bash
wlbr target --urls urls.txt --output alvo-2.txt
gau alvo.exemplo | wlbr target --output alvo-3.txt
katana -u https://alvo.exemplo -rl 3 -fs fqdn -jsonl -omit-raw -omit-body | wlbr target --output alvo-4.txt
```

## Antes de usar a lista

- **Leia a lista** antes de rodá-la e antes de entregá-la a alguém. Ela pode ter [o que não devia](#o-que-pode-passar).
- **Passe a pasta no `--urls`, e não os arquivos dela nem a saída de outro comando por `|`,** se o que você juntou pode ter senhas: [passam bem menos](#quanto-ainda-passa).
- **Confira as linhas que o comando [aponta](#o-que-ele-aponta),** porque isso pode ser um achado do teste.
- **Guarde a lista com os dados do teste.** Ela tem nomes do alvo.
- **Páginas que não existem:** o código de resposta não é lido. Se a ferramenta grava também o que deu 404, esses nomes entram na lista.
- **Um site novo do mesmo cliente:** sem URLs dele ainda, a lista pode sair das URLs dos outros sites do cliente. Use-as só se o contrato permitir levar dados de um teste para outro.

### Tirar os nomes de ação

Num sistema mal feito, uma simples visita a `excluir`, `delete` ou `logout` executa a ação ou encerra a sua sessão. O cuidado vale ainda mais aqui, porque são ações que existem no alvo:

```bash
grep -viEf ../wordlists-pt-br/lists/actions.grep alvo.txt > alvo-sem-acoes.txt
grep -viEf ../wordlists-pt-br/lists/actions.grep alvo-parameters.txt > alvo-parametros-sem-acoes.txt
```

- **De onde vem o filtro:** ele é um arquivo deste repositório, e não vem no pacote do `wlbr`. O comando supõe o [clone](using-the-lists.md#baixar) ao lado da pasta do teste. As versões até a `0.1.0-rc.3` não têm o arquivo: use o da última.
- **Se o `grep` der erro,** o arquivo de saída fica vazio. Acerte o caminho antes de seguir. Se o que falta é o `alvo-parameters.txt`, as URLs não tinham nenhum parâmetro: pule essa lista.
- **No Windows,** o PowerShell não tem o `grep`: rode no Git Bash ou no WSL.
- **Leia o que ficou.** O filtro não conhece toda ação de um sistema: `sangria` e `clone`, por exemplo, passam.

## Rodar a lista

Só num sistema seu ou com [autorização por escrito](../legal.md#uso-permitido).

```bash
# A 3 por segundo: sem o -rate, o ffuf não limita a velocidade
ffuf -w alvo-sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ

# O valor não é um número, para um nome de ação que escapou do filtro não achar o registro 1
ffuf -w alvo-parametros-sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u "https://alvo.exemplo/pagina?FUZZ=zz9"
```

O que cada opção faz, como rodar com login e em cada pasta já vista está em [usar as listas num teste](using-the-lists.md#rodar).

Para continuar com a lista geral, junte as duas, com a do alvo na frente. A geral também tem nomes de ação, e por isso passa pelo filtro. Ela pede ainda arquivos com segredo, como `.env` e `dump.sql`: leia antes [o que fazer se um deles responder](using-the-lists.md#arquivos-com-segredo).

```bash
awk '!visto[$0]++' alvo-sem-acoes.txt ../wordlists-pt-br/lists/content/directories.txt | grep -viEf ../wordlists-pt-br/lists/actions.grep > alvo-e-geral.txt
```

### Quanto ela acha

No [ensaio com três sistemas abertos](using-the-lists.md#quanto-as-listas-acham), metade das rotas da navegação, sorteada, montou a lista do alvo. Só contaram as rotas que essa metade não tinha, nem com um número no fim: `os/visualizar` não conta se ela tinha `os/visualizar/5`. As duas listas rodaram com login, com o mesmo número de linhas e sem os nomes de ação, na raiz e nas pastas que a metade mostrava. Os números são a mediana de 200 sorteios:

| Sistema | Linhas de cada lista | Rotas novas com a do alvo | Rotas novas com a geral | Sorteios em que a do alvo achou mais |
| --- | --- | --- | --- | --- |
| SAPL 3.1.165 | 166 | 25 | 8 | 200 |
| MapOS 6.0.0 | 23 | 6 | 5 | 83, com 48 empates |
| i-Educar 2.11.0 | 285 | 4 | 10 | 0 |

- **O comando acima roda só na raiz,** e ali as duas acham menos: na mediana, 7 rotas novas contra 6 da geral no SAPL, nenhuma no MapOS e 1 contra 4 no i-Educar. Rode a lista também [em cada pasta já vista](using-the-lists.md#em-cada-pasta-já-vista).
- **Ela rende onde os nomes se repetem entre as pastas.** No SAPL, a maior parte das rotas novas é da API, que usa os mesmos nomes dos cadastros.
- **Ela não troca o final de um nome.** No i-Educar, 188 das 394 rotas acabam em `_lst`, `_det` ou `_cad`, como `educar_aluno_lst.php`. As [variações](#o-tamanho-e-a-ordem) mudam o plural, o hífen e a extensão, e não levam de um final a outro.
- **Continue com a geral, como acima.** Com a navegação inteira, só a do alvo achou 29 rotas novas no SAPL, 1 no i-Educar e nenhuma no MapOS. Só as 875 linhas da `-top1k` sem ações acharam 11, 10 e 15.
- **Sorteando módulos inteiros,** e não rotas, a metade deixa de mostrar as pastas do resto, e a geral achou mais: na mediana, 7 contra 6 no SAPL, 2 contra 1 no MapOS e 7 contra 1 no i-Educar.
- **Contando também a tela já vista com um número,** seriam 38 rotas contra 8 no SAPL e 11 contra 5 no MapOS. As regras publicadas antes da medição não diziam o que fazer com esse caso.

## O que ele lê

### Os arquivos e as pastas

O `--urls` pode se repetir, com arquivos e pastas. Numa pasta, ele lê também as subpastas, menos as que começam com ponto, como a `.git`, e pula o que não é texto, como uma imagem, menos o XML do Burp, que pode ter uma no meio. Ele não segue atalhos. No fim, diz quantos arquivos leu, quantos não tinham nenhuma URL, com o nome dos 10 primeiros, e o que não conseguiu abrir.

### De que site

Com `--host alvo.exemplo`, só entram os nomes desse site e dos subdomínios dele. A opção pode se repetir. Um caminho sem o site, como `/painel` num log, e os campos de um formulário entram sempre, e o comando diz quantos foram. Num log em colunas, o site de outra coluna não é olhado: de `outro.exemplo|GET|/conta|200`, `conta` entra mesmo com `--host alvo.exemplo`. Se o log é de vários sites, separe antes as linhas do alvo. Uma wordlist com `/` na frente de cada linha entra do mesmo jeito: deixe-a fora da pasta. Sem o `--host`, entram também os nomes dos sites de terceiros que o histórico do Burp e os logs trazem. O relato diz [de que sites](#de-que-sites-vieram-os-nomes) eles vieram.

### O que ele aproveita de uma linha

- Aproveita toda URL `http`, `https`, `ws` ou `wss` que esteja sozinha, entre aspas ou parênteses, ou depois de um espaço, de uma vírgula, de um `;`, de um `|`, de um `:`, como no log do Python, ou de um nome e um `=`, como em `http.url=` e `--url=`.
- A URL acaba num espaço, numa aspa dupla, em `<`, `>`, `\` ou crase, e num `)`, `]` ou `}` que não foi aberto nela: de `https://loja.exemplo/a)b/conta`, `conta` não vira nome.
- Um endereço de outro tipo, como `ftp://10.0.0.5/pasta`, também dá nomes, sozinho ou depois de um espaço, se a linha não tem outra URL nem um caminho. De `mysql://ana:Abc123@10.0.0.5/loja`, `loja` vira nome.
- Aproveita também um caminho que esteja sozinho, no começo, no fim depois de colunas separadas por espaços, depois de um método, como em `GET /painel`, na coluna depois de um método, num log separado por `|`, `;` ou `,`, como `10.0.0.5|GET|/painel|200`, ou numa regra de um `robots.txt`, como `Disallow: /painel`.
- O corpo de um formulário sozinho na linha, com dois campos ou mais, como `usuario=ana&senha=...`, dá o nome deles à lista de parâmetros.
- Uma linha de configuração, como `LOGIN_URL=/conta/entrar`, só dá nomes se o valor for um endereço, e numa pasta, só se ele começar por `http://`, `https://`, `ws://` ou `wss://`.
- Aproveita os caminhos da tela do `gobuster`, no modo `dir`, dos scripts `http-enum`, `http-robots.txt` e `http-config-backup` do `nmap`, na saída normal e no XML, também com um acento escrito como `\xC3\xA1`, que é como ele o grava, e do `nikto`, e o do formulário que o `hydra` diz que vai atacar, mesmo sem a `/` na frente ou com um texto depois. Os campos desse formulário também entram, menos nos [casos em que o comando não os lê](#o-que-ele-não-lê).
- Aproveita os endereços de uma coleção do Postman, como `{{baseUrl}}/api/pedidos`, `http://{{host}}:{{port}}/api/pedidos` e, no campo `raw`, `localhost:3000/api/pedidos`. Uma variável entre `{{` e `}}` no lugar do site é lida depois de `http://`, de `raw`, `url`, `uri` ou `endpoint` e de um método. Em outro lugar, só se o nome dela falar de um endereço, como `{{base_url}}` ou `{{apiHost}}`, no começo da linha com o domínio escrito depois, como `{{sub}}.loja.exemplo/api`, ou sozinha na linha de um arquivo passado direto, sem espaço entre as chaves. As rotas com uma variável no lugar do site contam como caminhos sem o site, e entram também com o `--host`. As de `localhost:3000` e de `https://{{sub}}.loja.exemplo` contam como as desse site.
- O parâmetro escrito na rota, como `:id`, `$id`, `{id}`, `{{id}}`, `${id}` ou `[id]`, vai para a lista de parâmetros, e não para a de caminhos, e `<int:id>` também, se a rota está sozinha na linha. `@maria` e os nomes conhecidos com `$`, como o `$metadata` do OData e o `$expand` do FHIR, continuam caminhos. Um parâmetro com um número no nome não vai para a lista de parâmetros, porque pode ser uma senha: `{id2}` some, e `:id2` e `$id2` ficam na de caminhos, como estão escritos. Uma senha com a mesma forma, como `$Abc123` e `:flamengo10`, também fica, sem aviso. Com uma maiúscula logo depois do `:`, como em `:Abc123`, ela sai e é apontada. E de um caminho que começa sem site nem variável não saem os da primeira pasta que começam por `$`, `[` ou `{{`, nem os de uma rota sem nenhum nome fixo, como `/{empresa}/{id}`.
- O acento que o nginx e o Apache escrevem no log como `\xC3\xA7` é lido como a letra: de `GET /servi\xC3\xA7os/lista`, entra o mesmo que de `GET /serviços/lista`, e a senha e o CPF que vêm depois são apontados. O acento de um site antigo, como `\xE7`, só é lido na requisição, como em `GET /caminho` e `10.0.0.5|GET|/caminho|200`, e sem o `HTTP/1.1` no fim, só até o primeiro `;`, `,` ou `|`. Em outro lugar, como na página de origem, ele corta o endereço, porque pode ser o começo de um usuário do Windows, como em `LOJA\xe7ana`.
- Um caminho no meio de uma frase não vira nome.
- Uma saída com cor, como a do `grep --color=always`, é lida como a sem cor, também quando o código de cor aparece escrito, como em `\u001b[32m`, num log em JSON, em `#033[32m`, no `syslog`, e em `^[[32m`, na saída do `cat -v`.
- Da saída do `grep -rn`, o `arquivo:linha:` do começo é ignorado, se o arquivo tem uma extensão conhecida, como `.txt`, e o resto é lido como se estivesse no próprio arquivo.

Na saída do `grep -rn`, uma palavra solta depois do número da linha pode ser a senha de um CPF ou de uma matrícula. Ela sai da lista, e a linha é apontada:

- também numa pasta, tudo o que vem depois de um número de nove dígitos ou mais, como um CPF ou um telefone, em `recon/vazamento.txt:52998224725:flamengo`. Se há uma URL depois do número, só o que vem depois de um `:` no fim dela e o nome colado a ele: de `https://loja.exemplo/painel/conta:flamengo`, fica `painel`. Se essa URL tem parâmetros, `conta` também fica, e falta o aviso. O nome do arquivo tem de ter uma extensão, e com o número da coluna, como na saída do `rg --vimgrep`, falta o aviso;
- num arquivo de código, a que tem um número, acima da linha 9.999;
- quando a primeira pasta tem a forma de um domínio, como em `loja.exemplo/index.html:12:` e `Loja.Web/app.js:12:`, a que tem um número, em qualquer linha, e qualquer uma acima da 9.999;
- com o número da coluna, como na saída do `rg --vimgrep`, a que tem um número, a partir da coluna 100, e qualquer uma a partir da 10.000, como `api/pedidos` num JavaScript minificado.

Numa pasta, uma palavra solta não é lida. Depois de um número de até oito dígitos, só é apontada a que tem um número, depois de um endereço como o de um site e de um número de cinco dígitos ou mais, como em `loja.exemplo/login.php:123456:Abc123`. Um caminho com a `/` do começo não sai, a não ser depois de um número de nove dígitos ou mais. Na mesma saída, sai o fim de uma URL com um `:` no caminho e um número depois dele, como `pedidos:120` e `wiki/Especial:Pagina2`, com o texto que vem depois. O que sai nas outras linhas está em [o que tem cara de credencial](#o-que-tem-cara-de-credencial).

### A resposta do servidor

Sem o `-omit-raw` e o `-omit-body`, o `katana` grava a resposta inteira, e os links dela com `http://` ou `https://` também entram na lista. Os relativos, como `/conta`, não, e a senha ou o CPF de um deles, como em `<a href="/entrar?senha=Abc123">`, não é apontado. Vale também para uma página gravada pelo `curl` e para o XML do Burp. Dele, o corpo que não é texto, como uma imagem, é pulado, e, num formulário, só o arquivo enviado que não é texto. Conta como texto o que tem no máximo um caractere de controle em cada 50. Uma palavra sozinha na linha de uma mensagem é lida como numa pasta, também num arquivo passado direto: ela não vira nome, e uma credencial, um e-mail ou um token sozinho ali não é apontado. O relato conta os [caminhos entre aspas que não deram nome](#os-caminhos-que-não-deram-nome), com a linha.

### OpenAPI e JavaScript

Uma especificação OpenAPI ou Swagger e um arquivo `.js` são lidos como um texto qualquer. Da especificação em JSON, as rotas não entram. De uma em YAML, entram as escritas sem aspas, e a que acaba num nome leva um `:` no fim, como `boletos:`, que não existe no alvo. De um `.js`, quase só entra a que tem o endereço do site. O relato conta as rotas entre aspas que ficaram de fora, em [os caminhos que não deram nome](#os-caminhos-que-não-deram-nome).

Por enquanto, tire as rotas antes de montar a lista. De uma especificação em JSON:

```bash
sed 's#\\/#/#g' openapi.json | grep -oE '"/[^"]*" *:' | sed -E 's/^"//; s/" *:$//' > recon/rotas-json.txt
```

De uma em YAML:

```bash
grep -oE "^ +['\"]?/[^:'\"]+" openapi.yaml | tr -d " '\"" > recon/rotas-yaml.txt
```

- **Guarde a especificação fora da pasta `recon`,** para os nomes errados dela não entrarem na lista.
- **De uma em YAML, a rota com um `:` perde o que vem depois dele:** de `/pedidos:cancelar`, entra só `pedidos`.
- **A base da API não entra,** como o `/api/v1` que está em `servers` ou em `basePath`: rode a lista nesse endereço.
- **O que entra:** os nomes da rota e o parâmetro escrito nela, como o `id` de `/clientes/{id}`. Os outros parâmetros ficam de fora.
- **Do JavaScript,** use a saída do [`katana` com o `-jc`](using-the-lists.md#as-rotas-do-javascript).

Ler os dois sem esse passo está previsto, sem data: [#198](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/198) e [#130](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/130).

### O que ele não lê

- Uma linha sem URL **não passa pela busca de dado pessoal nem de senha**, a não ser o corpo de um formulário, uma linha de configuração, o campo de senha de um `multipart/form-data`, o começo ou o fim de uma chave privada, um CPF ou CNPJ sozinho na linha e uma linha só de base64 que daria um nome. O comando diz quantas foram.
- Numa linha que tem outra URL, a que está colada a um símbolo como `-`, `+`, `#`, `]` ou `)`. A senha num parâmetro dela não é apontada, e nada avisa.
- O que vem depois do `#` não vira nome, e com ele as rotas de muitas SPAs. Uma URL dentro do parâmetro de outra também não dá nomes, mas a senha dela é apontada.
- A tela do `ffuf` sem o `-v`, porque ela não diz se a palavra é um caminho ou uma senha: com `-d "senha=FUZZ"`, a linha é `Abc123  [Status: 302, ...]`, igual à de um caminho. O relato diz em que arquivos isso aconteceu. Passe o do `-of csv`.
- As regras do `http-robots.txt` do `nmap`, em três casos: uma tem um espaço no meio, como `/minha conta`, e podem se perder a linha em que ela está e as que têm uma regra que é só um nome, como `admin` ou `login.php`; nenhuma tem `/`, `*` ou `?`; ou uma é só um nome e faltam linhas entre a `http-robots.txt: 3 disallowed entries` e a que começa por `|_`, como na saída de um `grep`.
- Os campos do formulário do `hydra`, se o corpo é JSON ou XML ou tem um `:`, se há outra opção além da condição, como `H=Cookie` ou `C=/login`, ou se a condição tem `/`, `=` ou `@`, como em `F=Usuário/senha inválidos`. Só o caminho entra, e a linha pode ser apontada como senha à toa.
- Os campos do corpo de uma requisição numa coleção do Postman, como o `usuario` de um formulário ou de um JSON: só entram os da URL e os da rota.
- O destino de um redirecionamento sem o site, no CSV, no JSON e no Markdown do `ffuf`, no CSV e no JSON do `httpx`, no JSON do `feroxbuster` e entre colchetes no texto do `httpx`: de `/conta/entrar?proximo=/painel`, nada entra. No JSON, em que ele está entre aspas, o relato o conta entre os [caminhos que não deram nome](#os-caminhos-que-não-deram-nome).
- A URL colada a um código de cor que perdeu o caractere ESC, como `[32m`, porque um `[5m]` pode ser o intervalo de uma consulta: ela não dá nome, e a senha dela não é apontada. O texto de um link clicável do terminal só dá nome se tem um caminho, como `/conta`, ou, num link que fecha com o caractere BEL, uma URL, e aí o nome do site pode ir junto. Num link que fecha com `ESC \`, a senha, o e-mail e o CPF do texto podem não ser apontados, como em `senha=Abc123`. A URL do link é lida, às vezes sem o último nome.
- `login.php` sozinho é tomado pelo nome de um site: ponha uma `/` na frente de um caminho que comece por um nome com ponto.
- O corpo de um formulário entre aspas, dentro de um JSON ou de um comando, não é lido como formulário, e a senha pode não ser apontada. De um `multipart/form-data`, só o campo de senha ou de chave é reconhecido: o valor de outro campo é lido como uma linha qualquer.
- Numa pasta, uma palavra sozinha na linha só é lida com a `/` na frente, com parâmetros, como `entrar?id=1`, ou com uma credencial depois de um domínio, porque pode vir de uma wordlist ou de uma lista de usuários. Para ler esse arquivo inteiro, passe-o direto no `--urls`.
- Um log em colunas em que o caminho não é a primeira nem vem logo depois de um método, e nada avisa. De `10.0.0.5|2026-12-30|/painel|200`, sem o método, e de `10.0.0.5|GET|loja.exemplo|/painel|200`, com o site entre os dois, nada entra: a coluna podia ser uma senha ou um arquivo do servidor. Nada entra também se a coluna depois do caminho começa por `/` e não tem espaço. Ficam de fora ainda um método em minúsculas, um par como `uri=/painel` e uma query em outra coluna, a não ser a que vem logo depois do caminho, começa por `?` e tem um `=`, e uma linha sem espaços que começa por um par, como `level=info|GET|/painel|200`. De um caminho com `,`, `;` ou `|`, só entra o que vem antes do primeiro: de `10.0.0.5|GET|/mapa/1,2/ver|200`, `ver` se perde. Numa query, um separador igual ao do log também corta o resto, e a senha que vier depois dele não é apontada. Se o seu log é assim, deixe só a coluna do caminho antes de montar a lista. Num arquivo passado direto, uma linha com `;`, sem espaços, sem aspas e sem um `:` antes do caminho é lida inteira, como um endereço só: a rota de `10.0.0.5;2026-12-30;/painel;200` entra, e a senha de `10.0.0.5;ssh;maria;/Abc123` também. Com uma hora, como em `10:20:30;10.0.0.5;/painel;200`, nada entra.
- Um caminho sem o método no fim da linha, depois de uma senha vazia: de `"usuario=ana&senha=" /entrar/cliente`, nada entra, porque ele pode ser uma senha que começa por `/`. A linha é apontada como senha. Com o método, como em `[POST /entrar/cliente]`, ele entra.
- O último nome antes de um `|` sem espaço, quando ele pode ser uma senha: sem o `https://` e sem a `/` do começo, como o `entrar` de `loja.exemplo/painel/entrar|200`, e num caminho que tem um `:`, como o `itens` de `/api/:clienteId/itens|200`.

## O que vai para a lista

### O tamanho e a ordem

O `--max 500` grava só os 500 primeiros nomes de cada lista, e as variações são as primeiras a sair. O comando diz quantos ficaram de fora.

Primeiro vêm os nomes que aparecem em mais páginas do alvo, como estão lá. Depois as variações: plural em português, hífen e sublinhado, minúsculas, sem acento e, nas páginas como `login.php`, sem a extensão. Um parâmetro como `id_cliente` ganha `idCliente` e `idcliente`, sem plural.

### O que fica de fora

Não entram na lista números de identificação, datas, hashes, nomes com espaço, com símbolos como `!` ou com mais de cinco palavras separadas por hífen ou sublinhado, e imagens, áudio, vídeo, fontes e folhas de estilo nos formatos mais comuns, como `.png`, `.mp3`, `.mp4`, `.wav`, `.woff2` e `.css`. Outros, como `.tif`, `.mov` e `.ogg`, ainda entram. Um CPF, um e-mail ou um token longo no meio da URL sai sozinho, e o resto dela é aproveitado. No meio de um log, numa URL colada a um nome com ponto ou hífen, como em `level=info http.url=https://loja.exemplo/painel/Ana%20Lima/fotos`, um trecho com um e-mail ou um espaço codificado leva junto o que vem depois dele.

Um tipo de conteúdo comum depois de uma vírgula, de um `;` ou de um `|`, como `text/html` e o de `/a,200,application/json`, não vira nome. Outros, como `text/richtext`, ainda viram. Um nome com vírgula é cortado nela, e um acento escrito como `%F3`, da codificação antiga, vai para a lista em UTF-8, como `%C3%B3`.

O valor de um parâmetro não vai para a lista, a não ser que tenha um `&` sem codificar, porque o que vem depois dele é lido como outro nome, ou um espaço antes de uma `/`.

### Onde a lista é gravada

Os caminhos vão para o arquivo do `--output`, e os parâmetros, para outro, com `-parameters` no nome, como `alvo-parameters.txt`. Um arquivo que ficaria vazio não é criado. Os dois têm de ser novos, e nunca ficam dentro deste repositório, que é público.

## O que ele aponta

### O relato

No fim, o comando diz o que leu e, para cada tipo de dado, em que linhas do seu arquivo ele está. Dos dados que aponta, ele mostra só o número da linha:

```text
35 URLs lidas, 47 linhas sem URL
6 arquivos lidos, 1 sem nenhuma URL: recon/id_teste.pem

3 linhas com senha:
  recon/.env.producao: 1
  recon/burp.txt: 3
  recon/vazamento.txt: 1
1 linhas com chave privada:
  recon/id_teste.pem: 1
1 linhas com cara de credencial, com um pedaço fora da lista:
  recon/vazamento.txt: 2
2 linhas com cara de token ou chave de API:
  recon/.env.producao: 2
  recon/burp.txt: 6
1 linhas com CPF ou CNPJ:
  recon/burp.txt: 4
1 linhas com e-mail ou conta:
  recon/burp.txt: 5

2 caminhos entre aspas não deram nome:
  recon/openapi.json: 2, na linha 1
sem o --host, entraram nomes de 3 sites:
  loja.exemplo: 33 URLs
  cdn.exemplo: 1 URLs
  pagamento.exemplo: 1 URLs
```

- **As palavras da tela do `ffuf`** sem o `-v` ficam de fora, e uma linha diz em que arquivos elas estão e o que passar no lugar.
- **Os tipos** aparecem nessa ordem, e o último é cara de telefone.
- **Uma linha com mais de um tipo aparece uma vez só,** no primeiro que achar nesta ordem: senha, chave privada, CPF ou CNPJ, e-mail ou conta, cara de credencial, token e telefone. Por isso uma linha com um e-mail pode ter também algo com cara de credencial: abra a linha. Numa coluna, uma senha com `@` e uma letra depois, como a de `https://loja.exemplo/entrar;maria;P@ssw0rd`, sai como e-mail ou conta.
- **Quantas linhas:** de cada arquivo e de cada tipo, as 100 primeiras com senha, chave privada, CPF ou CNPJ e e-mail ou conta, e as 10 primeiras dos outros tipos. O total conta todas.
- **De que URLs:** de todas, inclusive as que o `--host` deixa fora da lista. O `@` da densidade de uma imagem, como em `logo@2x.png`, e o de `swiper@latest` não contam como e-mail nem como conta.
- **O nome de um arquivo aparece,** mesmo com um CPF ou um e-mail nele. Se ele tem um `=` depois de um `?` ou de um `@`, como o de uma página salva com o `wget`, o que vem depois do sinal é cortado.

### Os caminhos que não deram nome

Um caminho entre aspas que não deu nome pode ser uma rota perdida, como as de uma especificação de API, de um JavaScript ou de uma página HTML. O relato diz quantos foram ao todo e mostra os 10 arquivos com mais deles, com as 10 primeiras linhas de cada um. Abra a linha e ponha na lista o que servir. O caminho não aparece, porque pode ter uma senha, como em `"/entrar?senha=Abc123"`.

- **Cada nome perdido conta uma vez,** no primeiro arquivo em que aparece: o menu repetido em todas as páginas de um site não enche o relato.
- **Não conta** o caminho com todos os nomes já na lista ou numa URL da mesma linha, o que acaba num arquivo de imagem, som, vídeo, fonte ou estilo, como `"/img/logo.png"`, nem o de uma pasta do sistema: `/etc`, `/mnt`, `/opt`, `/proc`, `/root`, `/sys`, `/tmp`, `/usr` e `/var`. Uma rota que comece por uma delas, como `"/opt/out"`, se perde sem aviso.
- **O que ele não vê:** um caminho sem aspas, um que não começa por `/`, como `"api/pedidos"`, `"./pedidos"` e `path:"pedidos/:id"`, um com espaço, e o parâmetro de um caminho já conhecido, como o `situacao` de `"/pedidos?situacao=aberto"`. Uma variável na frente, como em `` `${api}/pedidos` ``, não atrapalha.

### De que sites vieram os nomes

Sem o `--host`, se os nomes vieram de mais de um site, o relato diz de quantos e mostra os cinco com mais URLs.

O nome de um site só aparece se ele está numa linha sem nenhum aviso e sem `@`, com o `https://` ou outro começo assim na frente, e se não tem cara de documento, telefone ou token. O motivo é que um pedaço de senha pode ser lido como site, e um site pode ter um CPF no nome. Os outros aparecem só como número, em "sites com o nome escondido". O nome de uma pessoa num domínio, como `maria-silva.exemplo`, aparece. Para deixar fora da lista os nomes de todo site que não é o do alvo, use o `--host`.

### O que conta como senha

- o que vem entre o usuário e o `@` de um endereço, como em `https://usuario:senha@loja.exemplo` e `mysql://root:Abc/xyz@10.0.0.5`, também com um sinal como `)`, `}`, `>` ou aspas na senha. Com um desses sinais, o endereço pode não dar nomes;
- o usuário sem senha de um endereço, se tem um trecho de 20 sinais ou mais com letras e números, como o token de `https://<token>@git.exemplo/loja.git`. Se o caminho é só um número, ele sai como token. Numa linha de configuração com um `redis://`, como `REDIS_URL=redis://Abc123@cache.exemplo`, o usuário sem senha é a senha. Nos outros casos, também com um `redis://` sozinho na linha, ele sai como e-mail ou conta, ou como CPF ou CNPJ. Num endereço que não é `http` nem `ws`, como `redis://` e `ssh://`, falta o aviso dele, também o de um token, se o endereço está entre aspas num JSON, num YAML ou num comando, depois de um `NOME=` no meio da linha, como em `docker run -e REDIS_URL=redis://Abc123@cache.exemplo app`, ou numa linha de configuração que acaba em `;` ou tem `==`;
- um parâmetro com `senha`, `password`, `passwd` ou `pwd` no nome, como `?newpassword=`, ou com `pass` como palavra inteira, como `?user_pass=`;
- uma linha de configuração, como `DB_PASSWORD=...`, também com `;` no fim, com `==` ou na saída do `grep -rn` de qualquer arquivo;
- na saída do `grep` ou do `rg` de um arquivo de configuração, como `my.cnf`, `settings.toml`, `prod.tfvars`, `.env.local` e `app.conf.bak`, a mesma linha com espaços em volta do `=`, sem o número da linha ou nas linhas em volta que o `grep -nC` mostra. O nome de uma variável no lugar da senha, como `var.senha` e `${SENHA}`, e um valor que não é senha, como `yes`, `16` e `"7.3"`, não acrescentam aviso. Eles ainda são apontados à toa num `.env` e, com o número da linha, num `.conf`, um `.ini`, um `.yml`, um `.yaml` ou um `.properties`. Nos outros arquivos, também, com o número da linha e sem espaços em volta do `=`, como em `my.cnf:3:password=yes`, menos, numa pasta, um valor com cara de variável ou de modelo, como `$SENHA`, `{{senha}}`, `<senha>` e `getenv("SENHA")`. `env(SENHA)`, sem aspas, e `{senha}` são apontados à toa, com ou sem os espaços;
- um campo de senha de um `multipart/form-data`;
- um campo com um desses nomes colado a uma URL que vem depois de um `=`, como em `http.url=https://loja.exemplo,senha=...`;
- um campo com um desses nomes e o valor colado a uma requisição por um sinal como `]`, `:` ou `=`, como em `[senha=Abc123][POST /entrar]`, ou à coluna do método, quando o caminho está na coluna seguinte, como em `10.0.0.5|senha=Abc123|POST|/entrar`;
- o formato das listas de credenciais vazadas, `loja.exemplo/entrar:usuario:senha` ou `usuario:senha:https://loja.exemplo`, em que só o endereço vira nome. O último nome do endereço também pode sair, com um usuário que tem uma `/`, com um que é um número, sem o `https://`, e, na ordem `usuario:https://loja.exemplo/entrar:senha`, com uma senha que tem uma `/`.

### O que tem cara de credencial

- `endereço;maria;Abc/xyz`, com `;`, `|` ou `,`, e `endereço:LOJA/maria:senha`, com o domínio do Windows.
- Uma conta do Windows com a senha depois de um `:`, como `LOJA\maria:Abc123`, `.\maria:Abc123` e `10.0.0.5\maria:Abc123`, sozinha na linha ou numa coluna separada por `;`, `|` ou `,`. A conta sai junto com a senha. Numa coluna depois de outra, uma classe e um arquivo ficam, como em `/entrar;App\Controller\Painel:index` e `/entrar;src\painel.php:12`, mas o que tem a mesma forma de uma conta sai, como `App\Kernel:boot` e `src\Painel.cs:pedidos`, de um arquivo com uma extensão que o comando não conhece. Sozinha na linha de um arquivo passado direto, a classe também sai.
- O que vem depois de um `:` no caminho e não tem a forma de uma rota, como em `https://loja.exemplo/entrar::Abc123`, `https://loja.exemplo/entrar/maria:Abc123`, `maria: https://loja.exemplo/entrar:Abc123` e `/p:Abc123`. Uma palavra, um número e uma versão têm: `pedidos:cancelar`, `wiki/Usuario:Maria`, `/api/:clienteId/itens` e `app:1.2.3` ficam na lista. Uma rota que junta letras e números, como `wiki/Especial:Pagina2` e `project/c-abc12:p-def34`, sai, com o que vem depois dela no caminho. O nome colado ao `:` sai junto: de `https://loja.exemplo/entrar::Abc123`, `entrar` também não entra.
- Um hash com o começo conhecido, como `$2y$`, `$P$`, `$apr1$`, `$6$` e `{SSHA}`, e a senha que vem depois dele, como no `hashcat.potfile` e no `john.pot`. Também o que vem depois de `?:`, na saída do `john --show`.
- A senha com um `&` depois de um endereço com uma query e do usuário, como em `https://loja.exemplo/entrar?id=10:maria:Abc&Xyz12`, também com `;`, `|` ou `,` no lugar do `:`, e com o usuário antes do endereço. E a que vem depois de um parâmetro sem valor, como em `https://loja.exemplo/entrar?sair:Abc123`: aqui, o `sair` também não entra.
    - Um endereço comum pode ter a mesma forma, e um parâmetro sem valor que junta letras e números sai, com aviso. Acontece depois de um valor com dois destes sinais: `:`, `;`, `|` ou `,`. De `?ordem=nome:cidade:asc&utf8`, `utf8` sai, e os outros sem valor ao lado dele também. Com uma palavra antes do endereço, como em `web01;/pedidos?ordem=nome:asc&utf8`, basta um sinal.
    - Ficam uma palavra, um número e uma versão, se não há um desses ao lado, como em `?ordem=nome:cidade:asc&resumo`. Uma hora como a de `?hora=10:30:00&utf8` não conta, a não ser logo depois de um `%20`.
    - Sai também um nome com um `:` e sem valor que junta letras e números, como em `?form:j_idt45`, e, com valor, um com dois `:` em que uma letra vem logo depois de um número, como em `?form:abas:item3d=1`. Ficam o que só acaba em número, como `?form:abas:j_idt45=1`, e o que tem uma palavra com maiúscula depois dele, como `?form:abas:endereco2Cidade=1`.
- Num arquivo passado direto, `maria;Abc1/xyz` sem o endereço, com `;` ou `|`, se a senha não tem a forma de um caminho.
- A senha depois de um usuário e uma `/`, como em `maria.silva/Abc123`. Vale quando o login está sozinho na linha de um arquivo passado direto e, também numa pasta, quando ele está numa coluna separada por `;`, `|` ou `,`, como em `https://loja.exemplo/entrar;maria.silva/Abc123`, ou depois do `:` que vem depois de um caminho. Depois do `:`, o usuário fica na lista, junto com o último nome do endereço: de `https://loja.exemplo/entrar:maria.silva/Abc123`, entra `entrar:maria.silva`.
    - O usuário tem de ser um que quase nunca é um pedaço de um caminho: um `nome.sobrenome` em minúsculas, com um sobrenome de quatro letras ou mais, um e-mail, um domínio do Windows com `\`, como `LOJA\maria`, um CPF, um CNPJ, um telefone ou outro número com cinco dígitos ou mais.
    - Com um e-mail, um CPF ou um CNPJ, a linha aparece no aviso desse dado, a não ser um CPF ou CNPJ com pontos numa linha sem endereço.
- A credencial pode vir depois de outras colunas, como em `endereço;200;maria;Abc/xyz`.
- O que parece senha fica fora da lista, e a linha aparece à parte, se a senha dava um nome.
- Com o domínio do Windows depois de um `:`, como em `endereço:LOJA/maria:senha`, o último nome do endereço também não entra. Com `|` e um endereço sem o `https://` e sem a `/` do começo, também não. Num caminho sem site, ele entra com o domínio junto: de `/entrar:LOJA/maria:Abc123`, `entrar:LOJA`.
- Um texto comum pode ter a mesma forma: de `https://loja.exemplo/pedidos;Vendas;Pedidos/Emitir`, `pedidos` fica e `Emitir` sai, de `https://loja.exemplo/imoveis,venda,Centro/apartamento`, `apartamento` sai, e de `https://loja.exemplo/wiki/Usuario:Maria/Testes:Rascunho/editar`, saem os dois nomes com `:` e o que vem depois deles no caminho.
- Num arquivo passado direto, `base=loja/pedidos;` também perde o nome, e um CSV de rotas sem o site e sem a `/` do começo pode perder alguns: de `rota;Pedidos/V2x`, `V2x` sai, e de `rota;Pedidos/Lote2`, `Lote2` fica.
- Depois de uma pasta que é um número comprido, como `98765`, ou que tem a forma de `nome.sobrenome`, como um pacote Java ou um site sem o `https://` e de final incomum, sai tudo o que vem depois da `/`, se o primeiro nome tem um número ou um sinal: de `loja.agency/oauth2/token`, saem `oauth2` e `token`, e de `loja.com/oauth2/token`, ficam. Acontece com a linha sozinha num arquivo passado direto e, também numa pasta, numa coluna, como em `https://loja.exemplo/painel;98765/Lote2`, depois de um parâmetro no caminho, como em `/api/users;id=12345/V2x9`, ou depois de uma porta de cinco dígitos no meio do caminho, se o site não tem um ponto, como em `/proxy/interno:10443/oauth2`. Uma pasta com a data a partir do ano, como `20241231/lote2`, não perde, e com o dia primeiro e sem sinais, como `31122024/lote2`, perde.
- Um nome que aparece também em outra linha continua na lista.

### Chave privada

- O que está entre o `-----BEGIN` e o `-----END` de uma chave privada não dá nome, também na saída do `grep`, num `diff` ou num log, a não ser uma linha com uma URL.
- A linha do `-----BEGIN` é apontada, também quando a chave inteira está numa linha, como num JSON. Num `.ppk`, a chave do PuTTY, é a do `Private-Lines`, e numa chave sem o começo, como a de um `tail id_rsa`, a do `-----END`.
- De um certificado, de uma chave pública ou de uma chave cortada, saem as linhas que parecem base64 e a última, mais curta.
- Sem marca nenhuma, sai a linha só de base64 com 60 sinais ou mais, apontada com os tokens se dava um nome. Numa pasta, sai quase sempre. Num arquivo passado direto, 2 em cada 100 linhas de 60 a 100 sinais ainda dão um nome, às vezes sem aviso, e quanto maior a linha, mais passam: com 1.000 sinais, 12 em cada 100.
- Logo depois de uma chave cortada, um caminho com número e sem nenhuma palavra, como `/V2/CLIENTES`, pode ser tomado pela última linha da chave, e num `.ppk` a que só falta a última linha, a rota seguinte também.
- Uma rota com um ID comprido e sem uma palavra inteira nem um nome composto comprido, como `/NFE/<ID>` ou `/GetConta/<ID>`, também sai, porque tem a forma de uma linha de base64.

### Chave e token

- Numa linha `NOME=valor`, o valor de um nome que acaba em `API_KEY`, `ACCESS_KEY`, `SECRET_KEY`, `PRIVATE_KEY`, `SECRET`, `AUTH_TOKEN` ou `ACCESS_TOKEN` não vai para a lista. Se ele dava um nome, como em `API_KEY=/abc/xyz`, ou se está colado a uma requisição por um sinal como `]`, como em `[api_key=Abc123][POST /entrar]`, ou à coluna do método, como em `10.0.0.5|api_key=Abc123|POST|/entrar`, a linha é apontada com os tokens.
- `CLIENT_SECRET=/conta/chave` perde os nomes pelo mesmo motivo.
- Outro nome, como `GITHUB_TOKEN`, não conta.
- Um valor que é uma URL inteira, como `https://loja.exemplo/conta`, dá os nomes dele.
- Com `:`, como em `API_KEY: /abc/xyz`, os nomes ficam, sem aviso.
- O código que um anúncio põe na URL não conta como token nem como telefone: o valor de `gclid`, `gbraid`, `wbraid`, `srsltid`, `_gl` e `gad_campaignid`, do Google, de `fbclid`, da Meta, de `msclkid`, da Microsoft, de `ttclid`, do TikTok, e de `li_fat_id`, do LinkedIn. Um e-mail ou um CPF nele é apontado.

### O que é apontado à toa

- Um nome que só cita a senha, como `PASSWORD_MIN_LENGTH=8` e `tem_senha=sim /conta/entrar`, em que o caminho também sai da lista.
- O que está colado a uma requisição num campo de senha e não é uma senha, como o `request` de `senha= request=[POST /entrar]` e o `null` de `[senha=null][POST /entrar]`. A rota entra na lista. Com aspas, como em `usuario=ana senha= request="POST /entrar"`, não é apontado.
- A chave pública de um rastreador de erros, como a de `https://<chave>@erros.exemplo/34`, do Sentry, que sai como token.
- Um `@` que não é de uma conta:
    - a versão de um pacote que começa por uma letra, como `vue@next`, `loja@main` e `loja@v1.2`, porque tem a forma de `ana@intranet`;
    - um arquivo com a versão no nome, como `jquery@3.7.1.min.js` e `swiper@latest.js`;
    - a densidade num formato que o comando não conhece como imagem, como `sprite@2x.json` e `logo@2x.tif`, ou uma palavra no lugar dela, como `hero@mobile.jpg`;
    - uma imagem com um ponto e uma palavra sem número depois da densidade, como `logo@2x.min.png`, ou com um `:` depois do nome, como `logo@2x.png:200`.
- O código de outro serviço de campanha, como o `_hsenc`, do HubSpot, e um número de campanha em outro parâmetro, que com 10 dígitos quase sempre parece um telefone. O de `gad_campaignid`, com 11 dígitos, passa por acaso na conta do CPF em cerca de um caso em cem.
- Um texto que só cita o `-----BEGIN` de uma chave privada ou o `Private-Lines` de um `.ppk`.
- Um número de 11 ou 14 dígitos sozinho na linha que passe por acaso na conta do CPF ou do CNPJ, um em cada cem.
- Um texto que só tem a forma de uma credencial, como em `loja.exemplo/a:b:c` ou `app:worker:https://loja.exemplo`. O que vem depois dele não vira nome, a não ser a URL. O mesmo acontece com uma URL que tem um `:` no caminho e está colada depois de uma palavra, como em `maria:https://loja.exemplo/wiki/Especial:Busca/abc`: `Especial:Busca` e `abc` saem da lista.

### O que ele não aponta

O comando não é um buscador de segredos. Entre o que passa sem aviso estão:

- um token ou um telefone no valor de um parâmetro de anúncio, como `gclid`;
- uma conta num servidor chamado `latest`, como `ana@latest`, que tem a forma da versão de um pacote;
- um parâmetro com outro nome, como `?pin=` ou `?userpass=`, e uma chave que não dava nome, como `API_KEY=Abc123`;
- a senha que não dava nome numa coluna de um log, a não ser colada à do método: `usuario=ana&senha=Abc123|POST /entrar|200`, `usuario=ana&senha=Abc123 | POST | /entrar` e `"POST /entrar","usuario=ana&senha=Abc123"` passam;
- a senha que é um campo de um JSON, de um YAML ou de um XML, que está no meio de um código ou que tem um espaço num formulário;
- numa linha de configuração que acaba em `;`, que tem `==` ou que vem do `grep` de um arquivo de extensão que o comando não conhece, como `main.go` e `web.config`, pode faltar o aviso da senha que tem um espaço entre aspas, da só de letras e da que tem `$`, parênteses ou chaves. Com espaços em volta do `=`, falta para quase toda senha numa linha que acaba em `;` ou que tem `==`, como `DB_PASSWORD = Abc123;`, e para a sem aspas de um desses arquivos, como em `main.go:3:password = Abc123`. Num desses arquivos e num de código, como `settings.py` e `app.js`, falta sem o número da linha, como em `main.go:password="Abc123"`. Num arquivo passado direto, o aviso só aparece se o nome do arquivo tem uma `/`, como em `src/main.go:password="Abc123"`, e não com `\`, como em `src\main.go`. Num `.txt`, um `.log` ou um `.md`, não falta;
- na saída do `grep` de um arquivo de configuração, a senha com um espaço, a que parece o nome de uma variável, porque começa por `$`, como `$enha123`, ou tem um ponto entre dois nomes, como `maria.silva`, a palavra `senha` ou `password`, um número de até três dígitos, a escrita com `:`, como `password: Abc123`, e a que vem junto com outros campos, como em `hosts:3:web1 ansible_user=ana ansible_password=Abc123`;
- as linhas em volta que o `grep -C` mostra sem o `-n`, como `etc/my.cnf-password = Abc123`;
- a saída do `grep` de um arquivo com espaço no nome;
- um login sem o `://` no valor de um parâmetro, com um sinal antes do `@` ou um IP depois, como em `?u=ana:Abc123!@outra.exemplo` e `&proxy=ana:Abc123@10.0.0.5:3128`. A senha não vai para a lista;
- a senha antes do `@` que começa por aspas ou tem uma aspa junto de `,`, `:`, `;`, `=`, `>` ou de um sinal de abrir ou de fechar, como num JSON ou numa tag; às vezes, a que começa por um número que pode ser a porta e tem um sinal como `)`, como em `https://ana:12;abc)x@loja.exemplo`, ou um `+`, num parâmetro, como em `?u=mysql://ana:996+Abc@10.0.0.5`; a que começa por um número desses e tem `&nome=` logo depois, num parâmetro, como em `?u=mysql://ana:8080&b=1@10.0.0.5`; a que tem um desses sinais, ou um `+` num `.env` ou num parâmetro, e algo como `&nome=`, que é a forma de uma query; a de um usuário com um desses sinais, ou com um `+` num parâmetro, ou que é um e-mail e tem uma senha com um deles; a que começa como um modelo, como `<senha>`; e a que está codificada num parâmetro e só tem `/`, `?` ou `#`;
- a credencial com `;` ou `,` no meio de um log, como em `level=info http.url=https://loja.exemplo/entrar;maria;Abc/xyz`, a que está no valor de um parâmetro e não dava um nome, como em `?id=1:usuario:Abc123`, a separada por `;`, `|` ou `,` numa senha sem `/` nem `?`, como `entrar;maria;Abc123`, a que está entre aspas num CSV, a que não tem nome de senha e vem colada depois da aspa simples que fecha uma URL, como em `['--url=https://loja.exemplo/a','--proxy=ana:Abc123@10.0.0.5:3128']`, a que tem o domínio do Windows depois de um endereço sem caminho, como `https://loja.exemplo:LOJA/maria:Abc123`, a que está na ordem `usuario:senha:endereço` sem o `https://`, e a que tem um sinal como `;` ou `?` na senha que vem antes de uma URL.

## O que pode passar

Podem ir para a lista o nome de uma pessoa, como `/maria-silva`, um nome com um número de até três dígitos ou com cara de ano, como `pedido-104`, alguns tokens com menos de 32 caracteres seguidos e uma senha, inteira ou em pedaço, nos [casos conhecidos](#as-senhas-que-ainda-podem-ir-para-a-lista).

### Quanto ainda passa

Medimos em 30/12/2026, com 4.000 senhas inventadas em cada forma de linha. Como a conta é feita, e quando uma forma vira um conserto, está no [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue).

- **Numa pasta, pouco,** fora um login numa coluna depois de um endereço, em dois casos. Um é a primeira forma da lista de baixo. O outro é o login com uma `\` e sem um `:` antes da senha, depois de um caminho sem o site, como em `/entrar;maria.silva\Abc123` e `/entrar;.\maria/Abc123`: passam 40 de cada 100 senhas. Fora também a senha que começa por `/` na coluna depois de um método, como em `10.0.0.5|POST|/Abc123|401`: passam 47 de cada 100, porque a linha é igual à de um log. E fora três formas raras depois de um parâmetro sem valor, que passam de 27 a 45 e estão [na lista de baixo](#as-senhas-que-ainda-podem-ir-para-a-lista), com a conta das chaves privadas cortadas. Escrevemos à mão 394 linhas como as de ferramentas e arquivos comuns, da saída do `hydra` e do `netexec` a um `.env` e às senhas exportadas do Chrome. Em 382, passa menos de uma senha em cada 100, e nas outras, até 3. Depois rodamos 13 ferramentas, entre elas o `katana`, o `ffuf`, o `hydra` e o `grep`, contra um site, uma pasta e hashes inventados. Elas gravaram 71 formas de linha com senha: em todas, passa menos de uma em cada 100.
- **Estas ficam como limite, também numa pasta.** Medidas em 01/01/2027, passam de 1 a 3 de cada 100 senhas. A linha é igual a uma comum, e uma regra contra elas tiraria nomes bons:
    - num formulário ou numa URL, a senha com um `&` escrito como ele é, como em `usuario=ana&senha=Abc&Xyz12`: `Xyz12` pode ser um parâmetro sem valor. O formato pede `%26` no lugar do `&`, e assim não passou nenhuma;
    - numa coluna, a que vem antes do usuário, como em `https://loja.exemplo/entrar;Abc/xyz;maria`: `Abc/xyz` pode ser outra rota;
    - numa coluna, a de um usuário de até quatro números ou com um domínio em minúsculas, como em `https://loja.exemplo/entrar;1234;Abc/xyz` e `https://loja.exemplo/entrar;loja/maria;Abc/xyz`: `1234` pode ser o tamanho de uma resposta, e `loja/maria`, outra rota.
- **Passe a pasta, e não o arquivo.** Num arquivo passado direto, um texto solto é lido como um nome de wordlist ou um caminho. O que vem por `|` conta como arquivo: se pode ter senhas, grave-o numa pasta. De cada 100 senhas, num arquivo passado direto, vão para a lista:
    - 47 em `10.0.0.5|POST|/Abc123|401`, em que a senha está na coluna depois de um método. Aqui também, passar a pasta no lugar do arquivo não ajuda;
    - 46 em `https://loja.exemplo/entrar;maria/Abc123`, também com outro usuário que parece um pedaço de um caminho, como `rui.luz` ou `1234`. Aqui, passar a pasta no lugar do arquivo não ajuda;
    - 40 em `maria/Abc123`, `rui.luz/Abc123` e nas outras formas em que a linha pode ser um caminho;
    - 33 quando a senha está sozinha na linha, também depois de um arquivo e números, como em `recon/vazamento.txt:12:98:Abc123`;
    - 6 em `loja.exemplo/login.php:1234:Abc123`, com um usuário de até quatro números, e nas outras formas que medimos, até 3.

### As senhas que ainda podem ir para a lista

A senha vai inteira ou em pedaço, quase sempre sem aviso. Estes são os casos conhecidos:

- a que vem depois de uma `/`, quando a linha tanto pode ser um login como um caminho: `maria/Abc123` tem a mesma forma de `rest/MATA410`. Numa coluna depois de um endereço, como em `https://loja.exemplo/entrar;maria/Abc123` e `https://loja.exemplo/entrar;rui.luz/Abc123`, ela passa também numa pasta. São estes os casos:
    - um usuário de um nome só, como em `maria/Abc123`;
    - um `nome.sobrenome` com maiúsculas no sobrenome, como em `Maria.Silva/Abc123`, ou com um sobrenome de até três letras, como em `rui.luz/Abc123`, que parece um site;
    - um domínio do Windows antes de uma `/`, como em `LOJA/maria/Abc123`;
    - um número de até quatro dígitos, como em `1234/Abc123`, ou com a forma de uma data, como em `202405/Abc123`;
    - qualquer usuário depois de um endereço e outra `/`, como em `10.0.0.5/maria.silva/Abc123`;
    - um ponto no lugar do domínio do Windows, como em `.\maria/Abc123`, e uma `\` no lugar da `/`, como em `maria.silva\Abc123`, que tem a forma de uma conta do Windows. Estes passam num arquivo passado direto e, também numa pasta, depois de um caminho sem o site, como em `/entrar;maria.silva\Abc123`;
- a de uma conta do Windows numa coluna depois de um caminho sem o site, também numa pasta, se é um número de até três dígitos ou com cara de ano, como em `/entrar;LOJA\maria:2024`, ou se tem a forma de uma rota e o usuário parece um arquivo ou vem depois de duas `\`, como em `/entrar;LOJA\svc.sql:flamengo` e `/entrar;SRV01\SQL\sa:flamengo`;
- a que começa por `/` e está na coluna depois de um método, também numa pasta, como em `10.0.0.5|POST|/Abc123|401`: a linha é igual à de um log;
- a que tem um método em maiúsculas, um espaço e uma `/`, nessa ordem, também numa pasta, como em `DB_PASSWORD=POST /Abc123`, `senha=!POST /Abc123` e `password="POST /Abc123" status=200`: a linha é igual à de um log com a senha vazia. Passam 67 de cada 100 senhas feitas com essa forma;
- também com um usuário que o comando reconhece, como `maria.silva`, um e-mail ou um CPF, a senha que tem a forma de uma rota ou de um arquivo, como em `maria.silva/flamengo`, `maria.silva/abc/xyz1` e `maria.silva/Abc123.xyz`, e a que tem algo como `?d=`;
- a que só tem letras e vem depois de um hash sem um começo próprio, como o DES crypt, em `Ab.dEf9Gh/Iz1:flamengo`, com um pedaço do hash;
- depois de um `:` no caminho, a que tem a forma de uma rota: só letras, como em `https://loja.exemplo/entrar::flamengo` e `/p:flamengo`, um número de até três dígitos ou com cara de ano, uma versão, como `2024-abc`, e a que começa por uma palavra ou um número antes de uma `/`, de uma `,`, de um `;`, de um `#` ou de algo como `?d=`, como em `https://loja.exemplo/entrar/maria:Flamengo/abc` e `https://loja.exemplo/entrar/maria:Senha;2024`. Num log, também a que tem uma dessas formas antes de uma aspa ou de uma barra invertida, que o nginx escreve como `\x22` e `\x5C`, e o Apache, como `\"` e `\\`, como em `GET /login/maria.silva:flamengo\x22x9`: entra o pedaço antes dela, em cerca de 22 de cada 100 senhas com um desses dois sinais. O mesmo vale para o acento de um site antigo fora da requisição, como em `https://loja.exemplo/login/maria.silva:flamengo\xe7x9`;
- com `;`, `|` ou `,`, a que começa por `/`, como em `https://loja.exemplo/entrar;maria;/Abc/xyz`, e, com `,`, a que começa por uma palavra em minúsculas e uma `/` ou um `?`, como em `https://loja.exemplo/entrar,maria,abc/xyz`, ou por um número e uma `/`;
- com `;`, `|` ou `,`, a que vem antes do usuário, a de um usuário com até quatro números e a que tem no meio o próprio separador, um espaço antes de uma `/` ou algo como `?d=`;
- a que vem depois de um `:` e começa por `/`, como em `senha: /Abc/xyz`, e a que tem um espaço antes de uma `/` num formulário, como em `usuario=ana&senha=Abc /xyz`, num parâmetro ou numa credencial. Em `https://loja.exemplo/a?senha=Abc /xyz` e em `/entrar:maria:Abc /xyz`, a linha é apontada. Sem o `https://` ou a `/` do começo, como em `loja.exemplo/entrar:maria:Abc /xyz`, não é;
- a de um usuário que é um número de até oito dígitos, como uma matrícula, num endereço sem o `https://`, na ordem `usuario:endereço:senha` ou sozinha com ele na saída do `grep`. Com um CPF ou um telefone, só as formas dos outros itens. O número tem a forma da linha do `grep`, e por isso passam:
    - se ele tem até quatro dígitos, a sem número ou com um sinal de código, como em `loja.exemplo/login.php:1234:flamengo` e `loja.exemplo/login.php:1234:Senha;2024`, e, se ele tem até dois e está sozinho com ela na saída do `grep -n`, qualquer uma, como em `recon/vazamento.txt:12:98:Abc123`;
    - num endereço sem domínio, como `intranet/login.php`, e na saída do `grep` sem o `-n` de um arquivo de código, como `web/dump.sql:1234:Abc123`, qualquer uma se ele tem até quatro, e essas duas se tem até oito;
    - na saída do `grep` sem o `-n` de um arquivo de dados, qualquer uma, como em `recon/vazamento.txt:123456:Abc123`;
    - na ordem `usuario:endereço:senha`, na saída do `grep`, também essas duas, como em `recon/vazamento.txt:12345678:https://loja.exemplo/login.php:flamengo`. Sem o `https://`, só num arquivo passado direto;
    - em todas, a que começa por `/` e a que tem a forma de um caminho, como `flamengo/10/1990`. Fora da ordem `usuario:endereço:senha`, também a que tem uma `/` e um dos sinais `:`, `=`, `<`, `>`, `{` ou `}`, como `Abc1/xyz=`, a que acaba numa versão, como `abc1/v2`, e a que vem depois de dois espaços ou mais;
- na ordem `usuario:https://loja.exemplo/entrar:senha`, a que começa como uma rota, com uma palavra em minúsculas antes de uma `/`, um `?` ou um `#`, como em `maria:https://loja.exemplo/entrar:flamengo/10`, a que tem um `@` e uma `/` depois de um endereço sem caminho, como em `maria:https://loja.exemplo:Abc@1/xyz`, e a que vem depois de um `,`, um `;` ou um `|` e de um número no endereço, como em `maria:https://loja.exemplo/entrar;12:Abc1/xyz`, em que passam de 1 a 2 de cada 100. Numa linha de log, também a que tem a forma de uma rota, como em `ERROR:maria:https://loja.exemplo/entrar:flamengo`;
- depois de um endereço com uma query:
    - menos de 1 de cada 100: a que só tem palavras depois do `&`, como em `https://loja.exemplo/entrar?id=10:maria:Abc&flamengo`, e a que tem algo como `&d=`;
    - de 1 a 2: a que vem sem o usuário, como em `https://loja.exemplo/entrar?id=10:Abc&Xyz12`, a que vem antes de `:nome=valor`, como em `https://loja.exemplo/entrar?id=10:maria:Abc&Xyz12:status=200`, e a de uma linha com os `:` escritos como `%3A`, depois de um parâmetro com valor;
    - de 1 a 3: depois de um parâmetro sem valor, a que é uma palavra, a que tem um `=` e a que tem um `&`, um `<` ou um `>` depois de uma palavra, como em `https://loja.exemplo/entrar?sair:flamengo` e `https://loja.exemplo/entrar?sair:Abc&Xyz12`. Em três formas raras, passam mais: 27 com `:nome=valor` depois dela, como em `https://loja.exemplo/entrar?sair:maria:Flamengo2024:status=200`, 45 com um `&` no lugar do `:` antes dela, como em `https://loja.exemplo/entrar?sair:maria&Flamengo2024`, e 44 com o `:` escrito como `%3A`, como em `https://loja.exemplo/entrar?sair%3AAbc123`;
- de 1 a 3 de cada 100, num endereço com um `;`: a que vem sem o usuário, como em `https://loja.exemplo/entrar;jsessionid=A1B2C3:Abc1/xyz`, a de uma coluna com `|` ou `,` depois de um `;` sem valor, como em `https://loja.exemplo/entrar;sair|maria|Abc1/xyz`, e a da ordem usuário, endereço e senha sem o `https://`, como em `maria;loja.exemplo/entrar;jsessionid=A1B2C3;Abc1/xyz`. Numa pasta, esta última só passa se a senha tem um `?`, como `Abc1?xyz`, ou um `&` antes de uma `/`, como `Abc&x/Xyz12`, e são de 1 a 2;
- a que vem antes do endereço e tem algo como `?d=`, como em `1234/56789-0:Abc?d=1:https://loja.exemplo/entrar`;
- sem o `https://`, a que tem uma `/` ou um `?` e vem numa coluna depois do usuário e do endereço, nessa ordem, como em `maria;loja.exemplo/entrar;Abc1/xyz`, e, com `,`, a de um endereço sem domínio, como em `intranet/entrar,maria,Abc1/xyz`. Num arquivo passado direto, passam até 3 de cada 100;
- a que está na linha de baixo de `Password:`;
- a que vem antes do `@` e começa por `/` ou `?`, ou por um número até 65535 e um desses sinais, se o usuário tem um ponto, como em `https://joao.silva:/Abc/x@loja.exemplo` e `mysql://joao.silva:3306/Abc/x@10.0.0.5/loja`, a que começa por um número seguido de `/` ou `?` e tem `{`, `}`, `<`, `>` ou aspas, como em `https://ana:12/xyz}1@loja.exemplo`, e, às vezes sem aviso, a que tem a forma de um site com porta ou de uma query: num endereço `http`, `https`, `ws` ou `wss`, a que começa por um número de 80 a 65535 seguido de `/`, `?` ou `&`, como em `https://ana:3306/Abc/x@loja.exemplo`; em outro, como `mysql://`, com um usuário sem ponto, só se ela também tem algo como `?nome=` ou `&nome=`; e a de um usuário com ponto que tem algo como `&nome=`;
- na saída do `grep`, a que tem um espaço antes do `@`, como em `app/.env.local:4:DATABASE_URL=mysql://ana:Abc xyz9@10.0.0.5/estoque`, e, com o `-C` e sem o `-n`, a que tem um espaço antes de uma `/`, como em `etc/app.conf-DB_PASSWORD=Abc /xyz`;
- a que está perto de um código de cor sem o caractere ESC, também numa pasta, como em `https://loja.exemplo/entrar;[31mmaria[0m;Abc/xyz`;
- uma linha de uma chave privada de um log em que as letras antes dela mudam a cada linha. Na saída do `grep` ou num log, também a que não tem marca nenhuma ou está separada das marcas por 10 linhas seguidas de outra coisa. De uma chave cortada, sem marcas ou de um arquivo ordenado, como o do `sort -u`, às vezes a última linha dela e, mais raro, uma do meio que começa por `/` e tem um trecho com cara de palavra. Se o corte cai no meio de uma linha, como o do `tail -c`, também o que sobra dela. Medimos com 300 chaves do `openssl` de cada tipo. De cada 100 chaves RSA de 2.048 bits, um pedaço vai para a lista em cerca de 16 num log em que as letras mudam e num log sem marcas, também numa pasta. Num arquivo passado direto, vai em até 8 no do `sort -u`, ou 30 com uma chave EC, e, no que sobra de um `tail -c 400`, em 88 no formato que o `openssl` grava hoje e em 2 no antigo. Numa pasta, em até 2 nesses dois. A chave é apontada, menos a do log sem marcas;
- com o domínio do Windows em minúsculas numa coluna, como em `https://loja.exemplo/entrar;loja/maria;Abc/xyz`;
- num arquivo passado direto, a que tem a forma de um caminho em `maria;Abc/xyz`, sem o endereço, e a de um `multipart/form-data` na saída do `grep` de um arquivo de extensão desconhecida.
