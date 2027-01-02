# A lista do alvo

O `wlbr target` lê as URLs e os logs que você já juntou no teste e faz duas coisas:

- **Monta a lista do alvo:** grava os nomes de caminhos e de parâmetros que o próprio sistema usa, para você procurar em outras pastas dele.
- **Aponta as linhas com dado sensível:** diz em que arquivo e linha reconheceu uma senha, uma chave, um token, um CPF, um CNPJ, um e-mail ou um telefone.

Ele não usa a rede e aceita qualquer domínio. As variações que ele acrescenta são as do português: num site em inglês, de `vendor` sai também `vendores`. Veja [como instalar](install.md) e [um exemplo do que entra e do que sai](../../README.md#o-wlbr).

**A lista pode ter uma senha, o nome de uma pessoa ou uma ação do alvo, como `excluir`.** Siga os passos na ordem: montar, conferir e só então rodar.

Os detalhes ficam em duas páginas:

| Para saber | Abra |
| --- | --- |
| Que arquivos e formatos ele lê e os que não lê, o que vai para a lista e o que cada aviso quer dizer | [O que o wlbr lê e aponta](target-list-reference.md) |
| Quantas rotas a lista achou, quantas senhas ainda passam e cada forma em que isso acontece | [O que foi medido na lista do alvo](target-list-measurements.md) |

**Esta página descreve a `0.1.0`.** Se você montou uma lista com um pré-lançamento até a `0.1.0-rc.6`, refaça-a com a [última versão](install.md#baixar): eles deixam passar [mais senhas](target-list-measurements.md#nos-pré-lançamentos).

## Montar a lista

Na pasta do teste, fora deste repositório, crie uma pasta para o que você juntou e ponha nela os arquivos. O nome é livre, e aqui é `recon`:

```bash
mkdir recon
gau alvo.exemplo > recon/gau.txt
```

O `gau` é só um exemplo, e consulta arquivos da internet. No Burp, use "Copy URLs" e cole em `recon/burp.txt`. Depois:

```bash
# Lê tudo o que está em recon/ e, das URLs, só aproveita as do alvo
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt
```

Saem duas listas: os caminhos, em `alvo.txt`, e os parâmetros, em `alvo-parameters.txt`. Os cuidados desta página valem para as duas, e o `--max 500` grava só os 500 primeiros nomes de cada uma ([o que vai para a lista](target-list-reference.md#o-que-vai-para-a-lista)).

Ponha na pasta o que você tem, sem converter: URLs copiadas do Burp ou do `gau`, uma por linha, o XML do Burp, a saída do `katana`, do `httpx` e do `ffuf`, logs, um `robots.txt`, uma coleção do Postman ([tudo o que ele lê](target-list-reference.md#o-que-ele-lê)). Cinco casos pedem atenção:

- **O Burp, o `gau` e o Postman não foram rodados nos testes,** e a leitura deles segue o formato conhecido: confira se as rotas que você viu neles entraram na lista.
- **De uma especificação OpenAPI ou de um `.js`,** [tire as rotas antes](target-list-reference.md#openapi-e-javascript), e deixe a especificação fora da pasta. De um `.js` e de uma especificação em JSON, quase nenhuma entra. De uma em YAML, muitas entram com um `:` no fim, como `boletos:`, que não existe no alvo.
- **Da tela do `ffuf`,** só a do `-v` é lida. Passe o arquivo do `-of csv`.
- **De um log de vários sites,** separe antes as linhas do alvo: um caminho sem o site, como `/conta`, entra mesmo com o `--host`. Pelo mesmo motivo, deixe fora da pasta uma wordlist com `/` na frente de cada linha ([de que site](target-list-reference.md#de-que-site)).
- **De um log em colunas,** quase só entra o caminho que é a primeira coluna ou que vem logo depois do método, e nada avisa quando ele se perde. Se o seu não é assim, deixe só a coluna do caminho ([o que ele não lê](target-list-reference.md#o-que-ele-não-lê)).

Se as URLs não têm senhas, podem vir também de um arquivo só ou direto de outro comando. O `katana` acessa o alvo e segue os links das páginas, inclusive os de sair e de excluir: veja antes [como barrá-los](using-the-lists.md#as-rotas-do-javascript):

```bash
wlbr target --urls urls.txt --output alvo-2.txt
gau alvo.exemplo | wlbr target --output alvo-3.txt
katana -u https://alvo.exemplo -rl 3 -fs fqdn -jsonl -omit-raw -omit-body | wlbr target --output alvo-4.txt
```

## Antes de usar a lista

- **Leia a lista** antes de rodá-la e antes de entregá-la a alguém. Ela pode ter [o que não devia](#o-que-pode-passar).
- **Passe a pasta no `--urls`, e não os arquivos dela nem a saída de outro comando por `|`,** se o que você juntou pode ter senhas: [passam bem menos](#as-senhas-que-ainda-podem-ir-para-a-lista).
- **Abra as linhas que o comando [aponta](target-list-reference.md#o-que-ele-aponta),** porque isso pode ser um achado do teste. Ele diz o tipo, o arquivo e o número da linha, e não mostra o dado:

    ```text
    1 linhas com senha:
      recon/urls.txt: 4
    ```

- **Não conte só com os avisos.** Ele não é um buscador de segredos: uma linha sem URL quase nunca é conferida, e outras senhas [passam sem aviso](target-list-reference.md#o-que-ele-não-aponta).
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

Ela se soma à lista geral, e não a substitui. Num [ensaio com três sistemas abertos](using-the-lists.md#quanto-as-listas-acham), com o mesmo número de linhas, achou mais rotas novas que a geral no SAPL (25 contra 8), quase o mesmo no MapOS (6 contra 5) e menos no i-Educar (4 contra 10).

- **Rode a lista também [em cada pasta já vista](using-the-lists.md#em-cada-pasta-já-vista).** Só na raiz, as duas acham bem menos.
- **Ela rende onde os nomes se repetem entre as pastas,** como numa API que usa os mesmos nomes dos cadastros.

Como a conta foi feita e os outros números estão em [quanto ela acha](target-list-measurements.md#quanto-ela-acha).

## O que pode passar

O `wlbr` deixa fora da lista quase tudo o que reconhece, e não reconhece tudo. Ao ler a lista, procure:

- **o nome de uma pessoa,** como `maria-silva`, ou um nome com um número de até três dígitos ou com cara de ano, como `pedido-104`;
- **um token curto,** com menos de 32 caracteres seguidos;
- **uma senha,** inteira ou em pedaço.

### As senhas que ainda podem ir para a lista

Elas entram quase sempre sem aviso. Estas são as formas comuns em que mais passam, de cada 100 senhas inventadas:

| Linha | Numa pasta | Num arquivo passado direto |
| --- | --- | --- |
| `/login/maria/Abc123`, num log ou numa URL | 47 | 47 |
| `10.0.0.5,POST,/Abc123,401` | 47 | 47 |
| `https://loja.exemplo/entrar;maria/Abc123` | 46 | 46 |
| `maria/Abc123` | menos de 1 | 40 |
| A senha sozinha na linha | menos de 1 | 33 |

Costuma passar também, numa pasta ou num arquivo, a senha que é uma palavra só de letras depois de um `:` no caminho, como em `/login/maria:flamengo`, porque tem a forma de uma rota.

De 394 linhas como as de ferramentas e arquivos comuns, numa pasta, em 382 passa menos de 1 em cada 100, e nas outras, até 3.

Há formas menos comuns em que passam de 27 a 67 de cada 100, também numa pasta. Elas e os outros casos conhecidos, um a um, estão em [as senhas que ainda podem ir para a lista](target-list-measurements.md#as-senhas-que-ainda-podem-ir-para-a-lista).
