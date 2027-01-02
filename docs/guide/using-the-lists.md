# Usar as listas num teste

Que lista rodar, em que ordem, quanto tempo leva e o que conferir antes. Só num sistema seu ou com [autorização por escrito](../legal.md#uso-permitido).

Nos exemplos, `alvo.exemplo` é o endereço do seu alvo. Os comandos usam o `grep` e o `awk`: rode no Linux, no WSL ou no Git Bash, porque o PowerShell não tem os dois. Eles foram rodados no Linux, com o `ffuf` 2.3.0, o `katana` 1.9.0 e o `feroxbuster` 2.14.0.

## Baixar

As listas são arquivos de texto deste repositório, e não vêm no pacote do `wlbr`. Baixe tudo com o `git`, copie a pasta `lists` para uma pasta do teste e rode os comandos desta página nela:

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git
mkdir teste
cp -r wordlists-pt-br/lists teste/
cd teste
```

- **Não guarde nada do teste no clone.** O repositório é público, e o `wlbr` recusa ler e gravar ali.
- **Com um Git anterior ao 2.29,** baixe o [zip da `main`](https://github.com/murilobarbosa2002/wordlists-pt-br/archive/refs/heads/main.zip). O repositório usa o formato SHA-256, que ele não lê. O zip abre numa pasta com a versão no nome, como `wordlists-pt-br-main`: mude o nome dela para `wordlists-pt-br`.
- **Para citar num relatório a lista que você usou,** fixe a versão antes de copiar: no clone, rode `git switch --detach v0.1.0`. O [zip do código dela](https://github.com/murilobarbosa2002/wordlists-pt-br/archive/refs/tags/v0.1.0.zip) traz as mesmas listas.

## Escolher a lista

| Quando | Lista | Pedidos | A 3 por segundo |
| --- | --- | --- | --- |
| No primeiro contato com um site | `lists/content/directories-first-pass.txt` | 150 | 50 segundos |
| Depois, os nomes mais prováveis | `lists/content/directories-top1k.txt`, sem as ações | 875 | 5 minutos |
| Quando você sabe a tecnologia | Um arquivo de [`lists/frameworks/`](../../lists/frameworks/README.md) | De 1 a 141 | Menos de 1 minuto |
| Quando você já tem URLs do alvo | [A lista do alvo](target-list.md) | Até 500 | Até 3 minutos |
| Com mais tempo | `lists/content/directories.txt`, sem as ações | 1.864 | 10 minutos |
| Para cobertura máxima | `lists/combined/directories.txt`, sem as ações | 32.367 | 3 horas |
| Numa página que recebe parâmetros | `lists/parameters/parameters.txt`, sem as ações | 1.247 | 7 minutos |

O tempo é por pasta, ou por página, no caso dos parâmetros. Com pouco tempo, rode as quatro primeiras, na raiz e [nas pastas já vistas](#em-cada-pasta-já-vista). A combinada começa pela lista deste projeto e continua com o `raft` e com a do SecLists, e não inclui `lists/frameworks/`.

## Antes de rodar em produção

### Tirar os nomes de ação

As listas têm nomes de ação, como `excluir`, `delete`, `reset` e `logout-all`, e eles já aparecem entre as primeiras linhas. Num sistema mal feito, uma simples visita pode executar a ação ou encerrar a sua sessão. Vale também para um parâmetro: em sistemas antigos, `clientes?excluir=1` apaga o cadastro 1. Tire esses nomes antes, ou combine o uso deles com o responsável pelo sistema:

```bash
grep -viEf lists/actions.grep lists/content/directories-top1k.txt > sem-acoes.txt
grep -viEf lists/actions.grep lists/content/directories.txt > completa-sem-acoes.txt
grep -viEf lists/actions.grep lists/parameters/parameters.txt > parametros-sem-acoes.txt
```

O mesmo comando serve a qualquer outra lista, como a combinada, a de uma tecnologia ou a do alvo. A `directories-first-pass.txt` já vem sem os que conhecemos. Para ver na tela o que ele tira, sem gravar nada:

```bash
grep -iEf lists/actions.grep lists/content/directories-top1k.txt
```

- **O filtro procura a raiz do verbo,** e por isso pega `gerar-boleto`, `gera_boleto.php`, `cancelaPedido` e `restoreBackup`. Os nomes que só mostram algo ficam, como `listar`.
- **Dos nomes de formulário,** `edit`, `new` e `novo` ficam, e `create`, `editar` e `cadastrar` saem, porque em alguns sistemas gravam na hora.
- **Leia o que ficou antes de rodar.** Ele tira algum nome que não age, como `pagar-me`, e nenhum filtro conhece toda ação de um sistema, como `sangria.php` ou `clone.php`.
- **Nas versões até a `0.1.0-rc.3`,** o arquivo não existe. Quem fixou uma delas usa o da `main`.

### Arquivos com segredo

A primeira passada e a `-top1k` pedem também arquivos que podem trazer senhas ou dados pessoais, como `.env`, `actuator/env`, `backup.zip` e `dump.sql`. Se um deles responder, pare na primeira evidência, não guarde a resposta e avise o responsável pelo sistema. As listas de `lists/frameworks/` pedem mais cuidado ainda: leia os [avisos delas](../../lists/frameworks/README.md#cuidados).

## Rodar

### Antes do primeiro pedido

Peça um nome inventado e anote a resposta. É com ela que você compara o que vier depois:

```bash
curl -s -o /dev/null -w '%{http_code} %{size_download} %{redirect_url}\n' https://alvo.exemplo/zz-nao-existe
```

Um 404 é o comum. Qualquer outro código quer dizer que [o site responde igual a tudo](#quando-o-site-responde-igual-a-tudo).

### A primeira passada

```bash
ffuf -w lists/content/directories-first-pass.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ
```

- **`-rate 3`** faz 3 pedidos por segundo. Sem ele, o `ffuf` não limita a velocidade.
- **`-ac`** esconde as respostas iguais às de um nome inventado. Sem ele, um site que responde a tudo mostra a lista inteira.
- **`-mc all -fc 404`** mostra toda resposta que não é 404. Sem isso, o `ffuf` esconde o 400, o 422 e o 429, a resposta de quem passou do limite de pedidos.
- **`-sa`** para o `ffuf` se o alvo recusa muitos pedidos: mais de um quinto com 429, ou quase todos com 403. Ele só confere depois de 50 pedidos, e pode não perceber um bloqueio no meio da lista.

A lista traz os nomes mais usados do núcleo e todos os que revelam a tecnologia do alvo, como `.git/HEAD`, `wp-login.php` e `swagger.json`, sem os que costumam executar uma ação. Dos nomes de formulário, `edit`, `new`, `register` e `cadastro` ficam nela, e `create`, `editar`, `cadastrar` e `novo` só estão na `-top1k`. A ordem dela não foi medida.

O que responder diz por onde seguir. Com um caminho como `wp-login.php`, procure a [lista da tecnologia](../../lists/frameworks/README.md#como-usar). Uma pasta entra no passo [das pastas já vistas](#em-cada-pasta-já-vista).

### Se o alvo passar a recusar

- **429 na tela, ou `unusual amount of 429 responses`:** o alvo limita os pedidos. Baixe o `-rate` e recomece, porque os nomes que deram 429 não foram testados.
- **Muitos 403 seguidos, ou `unusual amount of 403 responses`:** veja o que o nome inventado dava antes. Se dava 404, o alvo bloqueou você: pare com Ctrl+C e fale com o responsável. Se já dava 403, o site é assim: rode sem o `-sa`.
- **`Receiving spurious errors`:** o alvo caiu ou está cortando a conexão. Veja no navegador se ele abre. Se não abrir, pare e avise o responsável na hora.

No fim de cada lista, peça de novo uma tela que já abria. Se ela não abre mais, o alvo bloqueou você no meio, e o resto da lista não valeu.

### Em cada pasta já vista

Em muitos sistemas, a raiz não tem quase nada. No MapOS, por exemplo, `clientes` dá 404, e `index.php/clientes` é uma tela. No [ensaio](#quanto-as-listas-acham), a `-top1k` achou 1 rota dele na raiz e 38 com as pastas.

Troque as pastas do exemplo pelas que você viu navegando, no proxy ou na primeira passada, com a barra no fim. O `""` é a raiz. Entre uma pasta e outra, o comando espera, para você ver se o alvo ainda responde:

```bash
for pasta in "" index.php/ index.php/os/; do
  ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u "https://alvo.exemplo/${pasta}FUZZ" -o "saida-${pasta//\//_}.json"
  read -rp "Enter para a próxima pasta, Ctrl+C para parar " _
done
```

Deixe de fora:

- **A pasta em que só vem um número depois,** como `index.php/clientes/visualizar/5`. Ali o sistema lê qualquer nome como o número de um cadastro.
- **A pasta de uma ação,** como `clientes/excluir/` e `os/enviar_email/`. Cada nome da lista chamaria a ação de novo.

### A lista da tecnologia e a do alvo

```bash
grep -viEf lists/actions.grep lists/frameworks/laravel.txt > laravel-sem-acoes.txt
ffuf -w laravel-sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ
```

Se o produto está instalado numa pasta, rode a lista dele ali. A do alvo usa o vocabulário do próprio sistema, e tem [a página dela](target-list.md).

### PHP antigo e cópias de segurança

Sem a extensão, nomes como `conexao` e `cadastro` não são encontrados num PHP sem framework. Cada extensão repete a lista inteira: com estas cinco, são 6 vezes mais pedidos, cerca de uma hora.

```bash
ffuf -w completa-sem-acoes.txt -e .php,.bak,.old,.zip,.sql -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ
```

Para nomes gerais em inglês, como `lib` e `fonts`, rode a combinada.

### Junto com outra lista

Junte as duas num arquivo só, com esta na frente. O `grep` tira também os nomes de ação da outra. Passar duas opções `-w` ao `ffuf` não soma as listas: multiplica o número de pedidos.

```bash
awk '!visto[$0]++' completa-sem-acoes.txt minha-lista.txt | grep -viEf lists/actions.grep > juntas.txt
```

## Testar com login

Muita coisa só aparece para quem entrou. No i-Educar, a `-top1k` achou 3 rotas sem login e 25 com ele, nas mesmas pastas. Use uma conta criada para o teste:

```bash
ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -b "SESSAO=valor-do-cookie" -u https://alvo.exemplo/FUZZ
```

- **Ponha o mesmo `-b` no comando [das pastas já vistas](#em-cada-pasta-já-vista).** É nelas que está a maior parte das telas: no i-Educar, a raiz deu só 5 das 25.
- **Confira o cookie antes e depois,** numa tela que só abre com login. Se ele venceu no meio, o resto da lista rodou sem login, e nada avisa. Se a tela dava 200 e passou a dar 302 ou 307, entre de novo e repita:

    ```bash
    curl -s -o /dev/null -w '%{http_code}\n' -b "SESSAO=valor-do-cookie" https://alvo.exemplo/clientes
    ```

- **Se o cookie dura pouco,** divida a lista e entre de novo a cada parte. No MapOS, o cookie passado ao `ffuf` cai depois de 5 minutos, mesmo em uso. Este comando faz partes de 400 linhas, pouco mais de 2 minutos cada uma:

    ```bash
    split -l 400 sem-acoes.txt parte-
    ```

- **Não use o `-r`,** que segue os redirecionamentos, porque um deles pode levar a uma ação.
- **O cookie fica gravado** em mais de um campo do arquivo do `-o`, na saída do `katana` e no histórico do terminal. Guarde tudo com os dados do teste, não entregue esses arquivos a ninguém e saia da conta no fim.

## Quando o site responde igual a tudo

Há sites que dão 200 com a mesma página, 403 ou a tela de login para qualquer nome, e sem um filtro toda linha parece um achado. Sem login, o i-Educar mostrou 869 das 875 linhas. Com o `-ac`, sobraram 14, com todas as rotas que a lista acha ali.

O `-ac` pede alguns nomes inventados antes de começar e esconde as respostas do mesmo tamanho, ou com o mesmo número de palavras ou de linhas. O código e o destino do redirecionamento não contam, e por isso ele pode esconder também um achado:

- **Um redirecionamento sem corpo.** Se o nome inventado dá 302 para o login com tamanho 0, somem todas as rotas que respondem com tamanho 0, como um 301 para `/admin/`. Troque o `-ac` por `-fr 'Location: .*login'`, que esconde só o que vai para o login.
- **Uma pasta bloqueada com 403.** Um dos nomes que o `-ac` inventa começa por `.htaccess`, que muitos servidores bloqueiam. No MapOS, em que um nome inventado dá 404, ele escondeu assim a pasta `docs/`, que existe. Para ver os 403, rode a lista de novo sem ele: `ffuf -w sem-acoes.txt -rate 3 -sa -mc 403 -u https://alvo.exemplo/FUZZ`.
- **Um arquivo bloqueado pelo tipo.** No MapOS, todo nome que acaba em `.json` dá 403, e o `composer.json`, que existe, some junto. Pela resposta, não há como separar os dois.

Se ainda sobra ruído, filtre pelo que a página de erro tem de fixo: o tamanho com `-fs`, o número de palavras com `-fw` ou um trecho do texto com `-fr "Página não encontrada"`.

## Testar uma API

As listas de caminhos servem também para uma API, porque ela usa os mesmos nomes, como `clientes` e `pedidos`. Na do MapOS, em `index.php/api/v2/`, a `-top1k` achou 19 rotas mesmo sem um token: todas respondem 401. O que muda é onde e como rodar.

1. **Ache a documentação e o endereço base,** na raiz e nas pastas já vistas. Uma documentação aberta, como `openapi.json`, já traz as rotas, e para o `wlbr` aproveitá-las é preciso [tirá-las antes do arquivo](target-list-reference.md#openapi-e-javascript):

    ```bash
    awk '!visto[$0]++' lists/frameworks/api-docs.txt lists/frameworks/api-versions.txt > api.txt
    ffuf -w api.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ
    ```

2. **Rode os nomes mais prováveis nesse endereço:**

    ```bash
    ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/api/v1/FUZZ
    ```

3. **Leia o código:** 401 é uma rota que existe e pede o token, 405, uma que pede outro método, e 400 ou 422, uma que esperava outros dados. Com um token, acrescente `-H "Authorization: Bearer valor-do-token"`.

Não troque o método para `POST`, `PUT` ou `DELETE` com uma lista: cada linha vira uma tentativa de gravar ou apagar.

## As rotas do JavaScript

Muitas telas chamam rotas que só aparecem no código do navegador. O `katana` as lê com o `-jc`, e a saída dele vira a [lista do alvo](target-list.md). O primeiro comando prepara o filtro de ações para ele:

```bash
mkdir -p recon
sed 's/^/(?i)/' lists/actions.grep > nao-visitar.txt
katana -u https://alvo.exemplo -jc -rl 3 -fs fqdn -cos nao-visitar.txt -jsonl -omit-raw -omit-body -o recon/katana.jsonl
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt
```

- **`-fs fqdn`** segue só os links do endereço do `-u`. Sem ele, o `katana` visita também os outros sites do mesmo domínio, que podem estar fora da autorização, e manda o cookie a eles. Um redirecionamento para outro site ainda é seguido, sem o cookie: o `-dr` impede isso, mas também os de dentro do alvo.
- **`-cos nao-visitar.txt`** não deixa o `katana` abrir um link de ação. Ele visita tudo o que acha: sem essa opção, num site de teste, abriu os links de sair e de excluir. Nenhum filtro conhece toda ação, então combine antes o uso com login em produção. O filtro vale para o endereço inteiro: se o nome do alvo tem um verbo, como `agendar.exemplo`, o `katana` não abre nada. Nesse caso, apague esse verbo do `nao-visitar.txt`.
- **Com login,** acrescente `-H "Cookie: SESSAO=valor-do-cookie"`. No MapOS, com essas opções, ele achou 60 caminhos com login e 11 sem. Sem o `-jc`, com login, foram 43.

## Parâmetros

```bash
ffuf -w parametros-sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u "https://alvo.exemplo/pagina?FUZZ=zz9"
```

O `-ac` descarta as respostas iguais às de um parâmetro inexistente. O valor não é um número, para um nome de ação que escapou do filtro não achar o registro 1. Alguns só reagem ao 1, como `debug`: peça com `=1` só esses, escolhidos à mão, e nunca a lista inteira. Um 400, um 422 ou um 500 também é um achado: o parâmetro existe e não aceitou o valor.

## Outras ferramentas

### feroxbuster

```bash
feroxbuster -u https://alvo.exemplo -w sem-acoes.txt --rate-limit 3 --no-recursion --dont-extract-links
```

- **Não tire as duas últimas opções em produção.** Sem elas, ele repete a lista em cada pasta achada, até 4 níveis, e visita os links das páginas, inclusive os de sair e de excluir.
- **O `--rate-limit` vale por pasta,** e não no total. Sem o `--no-recursion`, várias pastas rodam ao mesmo tempo e passam do limite.
- **Ele já esconde a resposta igual à de um nome inventado,** sem opção nenhuma, com o mesmo [defeito do `-ac`](#quando-o-site-responde-igual-a-tudo) no redirecionamento sem corpo. Ele mostra também o 429.
- **Com login,** acrescente `-b "SESSAO=valor-do-cookie"`. Interrompido com Ctrl+C, ele grava na pasta um arquivo `.state` com o cookie dentro: apague-o, ou use o `--no-state`.

### Burp Intruder

Carregue o arquivo como lista de payloads simples. Em "Payload encoding", confira se a `/` não é codificada: com `%2F` no lugar dela, um caminho como `.git/HEAD` pode não ser encontrado.

## Guardar o resultado

Com `-o saida.json`, o `ffuf` grava o que achou, e o `wlbr target` lê esse arquivo: ponha-o na pasta `recon/` para os nomes entrarem na lista do alvo. As palavras da tela do `ffuf`, sem o `-v`, ele não aproveita.

## Quanto as listas acham

Ensaio de 31 de dezembro de 2026, com as listas e o `wlbr` da `main`, depois da `0.1.0-rc.4`, no MapOS 6.0.0, no SAPL 3.1.165 e no i-Educar 2.11.0. Os três foram instalados na própria máquina, sem internet e com dados inventados. Uma parte foi repetida com a [`0.1.0-rc.5`](#a-repetição-com-a-010-rc5) e com a [`0.1.0-rc.6` e a `0.1.0-rc.7`](#as-repetições-com-a-010-rc6-e-com-a-010-rc7), e as colunas da `-top1k` não mudaram. As [regras da conta](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/207#issuecomment-8266843672) foram publicadas antes da medição. A outra medida, contra as rotas de projetos públicos, está no [`README.md`](../../README.md#resultados).

Conta como achada a rota que existe no código do sistema e responde diferente de um nome inventado na mesma pasta, mesmo com um redirecionamento, um 401 ou um 404 próprio. Só entram as rotas que respondem sem número nem outro parâmetro. A tabela traz as achadas por um usuário com login, que cadastra e edita, mas não administra o sistema. São 875 linhas de cada lista: a `-top1k`, sem os nomes de ação, e o começo do `raft`.

| Sistema | Rotas que respondem | `-top1k`, só na raiz | `-top1k`, na raiz e nas pastas já vistas | `raft`, na raiz e nas mesmas pastas |
| --- | --- | --- | --- | --- |
| MapOS | 254 | 1 | 38, com 9 pastas | 12 |
| SAPL | 517 | 11 | 26, com 41 pastas | 4 |
| i-Educar | 394 | 5 | 25, com 11 pastas | 18 |

- **A raiz mostra pouco.** No MapOS, as telas ficam dentro de `index.php/`, e na raiz `clientes` dá 404. Cada pasta a mais são outros 875 pedidos, quase cinco minutos a 3 por segundo.
- **As pastas já vistas** são as que apareceram ao seguir, com login, os links do sistema, menos as que respondem a qualquer nome: 11 no MapOS, 15 no SAPL e 1 no i-Educar.
- **Parte das rotas os links já mostravam.** Sem elas, e sem as que eles mostravam com um número no fim, como `os/visualizar/5`, a `-top1k` achou 16, 14 e 11 rotas, e o `raft`, 3, 4 e 9.
- **Sem login,** nas mesmas pastas, a `-top1k` achou as mesmas rotas no MapOS e no SAPL. No i-Educar achou só 3, porque quase tudo leva à tela de entrada. Quem não tem conta conhece menos pastas: no MapOS só vê a `index.php/`, e com ela são 16 rotas, e não 38.
- **A primeira passada,** de 150 linhas, achou 1, 6 e 4 rotas na raiz e 13, 8 e 15 com as pastas. As 150 primeiras linhas da `-top1k` sem as ações acharam 14, 8 e 16 com as pastas.
- **A lista do produto,** sem os nomes de ação e só na raiz, achou rota em 7 de 28 linhas no MapOS, 44 de 56 no SAPL e 20 de 27 no i-Educar. As três saíram do código desses mesmos sistemas.
- **A lista do alvo,** com o mesmo número de linhas da `-top1k`, achou mais rotas novas no SAPL, quase o mesmo no MapOS e menos no i-Educar ([os números](target-list-measurements.md#quanto-ela-acha)).
- **Respostas falsas:** sem login, o i-Educar manda quase qualquer nome para a tela de entrada, e o `ffuf` mostrou 869 das 875 linhas na raiz. O MapOS responde 403 a qualquer nome que comece por ponto ou acabe em `.sql`, `.json` ou `.xml`, e 17 das 23 linhas mostradas nele tinham a mesma resposta de um nome inventado. Com o `-ac`, sobraram 14 linhas no i-Educar e 3 no MapOS, com todas as rotas que a lista acha ali. No MapOS, ele escondeu também o que existe e está bloqueado com o mesmo 403, como a pasta `docs/` e o `composer.json`.
- **As listas não mudaram nenhum cadastro,** nem com os nomes de ação, pedidos numa cópia descartável. Isso não prova que uma ação é inofensiva: no MapOS e no i-Educar esse usuário não podia excluir, nenhum nome levou o número de um registro, e os redirecionamentos não foram seguidos. Só navegar já pode gravar: no i-Educar, abrir uma tela criou um registro para o usuário.

O que o ensaio **não** diz:

- São três instalações novas, na configuração de fábrica ou perto dela. O i-Educar usou a do arquivo de exemplo dele, que liga o modo de depuração. O resultado num sistema em produção pode ser outro.
- Ficaram fora da conta as rotas que pedem um número ou outro parâmetro (31 no MapOS, 1.434 no SAPL e 44 no i-Educar), as que respondem a esse usuário como a um nome inventado (4, 264 e 17) e as que deram erro do servidor (nenhuma, 31 e 19).
- Das rotas que respondem, 75 no MapOS, 72 no SAPL e 14 no i-Educar têm nome de ação, que a lista filtrada não pede. Das 517 do SAPL, 141 são do painel do Django, que esse usuário não abre.
- Nas pastas, quem fez os pedidos foi um script, sem limite de velocidade. Na raiz, em 7.994 pedidos, o `ffuf` a 3 por segundo mostrou os mesmos nomes, com o mesmo código, que o script sem limite.
- No MapOS, a troca do cookie de sessão estava desligada: de fábrica, ela derruba a cada 5 minutos o cookie passado ao `ffuf`. Nas pastas, o limite da API dele, que de fábrica é de 300 pedidos por minuto, também estava desligado.
- Não foram medidas a lista de caminhos completa, a de parâmetros, a combinada e as outras 260 por tecnologia, nem as extensões com `-e`, o `feroxbuster` e a busca textual do SAPL.
- O SAPL e o i-Educar serviram de referência para o vocabulário da lista de caminhos deste projeto, o que a ajuda neles.
- Os scripts do ensaio não estão no repositório, então ninguém de fora refaz a conta sem escrevê-los.

### A repetição com a `0.1.0-rc.5`

Em 1º de janeiro de 2027, com o programa publicado da `0.1.0-rc.5`, uma navegação nova montou a lista do alvo de cada sistema, e ela, a primeira passada e a `-top1k` sem as ações rodaram de novo na raiz e nas pastas, com e sem login. As duas do repositório acharam as mesmas rotas, e as contas com [a navegação inteira](target-list-measurements.md#quanto-ela-acha) deram o mesmo.

- **Só o i-Educar mudou.** A tela de turmas mostra as do ano atual, e as inventadas são de 2026. A navegação trouxe 107 URLs, e não 110, 13 dos 500 nomes da lista do alvo são outros, e a única pasta dele que responde a qualquer nome não apareceu.
- **O resto dos números é só do primeiro ensaio,** como os do `raft`, das rotas que respondem, do `-ac`, do `katana` e dos sorteios da lista do alvo. As listas dos sorteios, montadas de novo com o programa publicado e as URLs do primeiro ensaio, saíram idênticas.
- **Na raiz,** só a primeira passada foi a 3 pedidos por segundo: as outras duas foram a 40.

### As repetições com a `0.1.0-rc.6` e com a `0.1.0-rc.7`

As duas versões mudaram o que o `wlbr` tira da lista do alvo, e a mesma parte foi repetida no mesmo dia com o programa publicado de cada uma. O código da `0.1.0` é o da `0.1.0-rc.7`, fora o número da versão. **Nenhum número mudou:** as listas do alvo saíram idênticas às da `0.1.0-rc.5`, e elas, a primeira passada e a `-top1k` sem as ações acharam as mesmas rotas.

- **No SAPL,** 22 respostas na primeira vez e 25 na segunda trocaram uma página de "não encontrado" por outra, como outras 25 na repetição com a `0.1.0-rc.5`: o sistema alterna entre as duas desde o primeiro ensaio. Nenhuma é de uma rota achada.
- **As listas dos sorteios,** montadas de novo com esses programas, também saíram idênticas.
