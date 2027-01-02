# O que foi medido na lista do alvo

Quantas rotas a lista do alvo achou num ensaio, quantas senhas, de cada 100, ainda passam para ela e cada forma conhecida em que isso acontece. Os passos e os cuidados estão no [passo a passo](target-list.md).

## Quanto ela acha

No [ensaio com três sistemas abertos](using-the-lists.md#quanto-as-listas-acham), metade das rotas da navegação, sorteada, montou a lista do alvo. Só contaram as rotas que essa metade não tinha, nem com um número no fim: `os/visualizar` não conta se ela tinha `os/visualizar/5`. As duas listas rodaram com login, com o mesmo número de linhas e sem os nomes de ação, na raiz e nas pastas que a metade mostrava. Os números são a mediana de 200 sorteios:

| Sistema | Linhas de cada lista | Rotas novas com a do alvo | Rotas novas com a geral | Sorteios em que a do alvo achou mais |
| --- | --- | --- | --- | --- |
| SAPL 3.1.165 | 166 | 25 | 8 | 200 |
| MapOS 6.0.0 | 23 | 6 | 5 | 83, com 48 empates |
| i-Educar 2.11.0 | 285 | 4 | 10 | 0 |

- **O comando do [passo a passo](target-list.md#rodar-a-lista) roda só na raiz,** e ali as duas acham menos: na mediana, 7 rotas novas contra 6 da geral no SAPL, nenhuma no MapOS e 1 contra 4 no i-Educar. Rode a lista também [em cada pasta já vista](using-the-lists.md#em-cada-pasta-já-vista).
- **Ela rende onde os nomes se repetem entre as pastas.** No SAPL, a maior parte das rotas novas é da API, que usa os mesmos nomes dos cadastros.
- **Ela não troca o final de um nome.** No i-Educar, 188 das 394 rotas acabam em `_lst`, `_det` ou `_cad`, como `educar_aluno_lst.php`. As [variações](target-list-reference.md#o-tamanho-e-a-ordem) mudam o plural, o hífen e a extensão, e não levam de um final a outro.
- **Continue com a geral,** como no [passo a passo](target-list.md#rodar-a-lista). Com a navegação inteira, só a do alvo achou 29 rotas novas no SAPL, 1 no i-Educar e nenhuma no MapOS. Só as 875 linhas da `-top1k` sem ações acharam 11, 10 e 15.
- **Sorteando módulos inteiros,** e não rotas, a metade deixa de mostrar as pastas do resto, e a geral achou mais: na mediana, 7 contra 6 no SAPL, 2 contra 1 no MapOS e 7 contra 1 no i-Educar.
- **Contando também a tela já vista com um número,** seriam 38 rotas contra 8 no SAPL e 11 contra 5 no MapOS. As regras publicadas antes da medição não diziam o que fazer com esse caso.

## Quanto ainda passa

Medimos em 30/12/2026, com 4.000 senhas inventadas em cada forma de linha. Como a conta é feita, e quando uma forma vira um conserto, está no [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue).

- **Numa pasta, pouco.** Escrevemos à mão 394 linhas como as de ferramentas e arquivos comuns, da saída do `hydra` e do `netexec` a um `.env` e às senhas exportadas do Chrome. Em 382, passa menos de uma senha em cada 100, e nas outras, até 3. Depois rodamos 13 ferramentas, entre elas o `katana`, o `ffuf`, o `hydra` e o `grep`, contra um site, uma pasta e hashes inventados. Elas gravaram 71 formas de linha com senha: em todas, passa menos de uma em cada 100.
- **Em algumas formas, muitas, também numa pasta.** De cada 100 senhas, passam:
    - 47 num login com uma `/` no caminho, num log ou numa URL, como em `GET /login/maria/Abc123` e `https://loja.exemplo/login/maria/Abc123`, que tem a forma de uma rota. Medido em 02/01/2027;
    - 47 quando a senha começa por `/` na coluna depois de um método, como em `10.0.0.5|POST|/Abc123|401`, porque a linha é igual à de um log;
    - 46 num login numa coluna depois de um endereço, como em `https://loja.exemplo/entrar;maria/Abc123`;
    - 40 num login com uma `\` e sem um `:` antes da senha, numa coluna depois de um caminho sem o site, como em `/entrar;maria.silva\Abc123` e `/entrar;.\maria/Abc123`;
    - de 27 a 45 em três formas raras depois de um parâmetro sem valor, que estão [na lista de baixo](#as-senhas-que-ainda-podem-ir-para-a-lista), com a conta das chaves privadas cortadas;
    - 67 das que têm dentro delas um método em maiúsculas, um espaço e uma `/`, como em `DB_PASSWORD=POST /Abc123`;
    - quase todas as que são uma palavra só de letras depois de um `:` no caminho, como em `https://loja.exemplo/entrar::flamengo`.
- **Estas ficam como limite, também numa pasta.** Medidas em 01/01/2027, passam de 1 a 3 de cada 100 senhas. A linha é igual a uma comum, e uma regra contra elas tiraria nomes bons:
    - num formulário ou numa URL, a senha com um `&` escrito como ele é, como em `usuario=ana&senha=Abc&Xyz12`: `Xyz12` pode ser um parâmetro sem valor. O formato pede `%26` no lugar do `&`, e assim não passou nenhuma;
    - numa coluna, a que vem antes do usuário, como em `https://loja.exemplo/entrar;Abc/xyz;maria`: `Abc/xyz` pode ser outra rota;
    - numa coluna, a de um usuário de até quatro números ou com um domínio em minúsculas, como em `https://loja.exemplo/entrar;1234;Abc/xyz` e `https://loja.exemplo/entrar;loja/maria;Abc/xyz`: `1234` pode ser o tamanho de uma resposta, e `loja/maria`, outra rota.
- **Passe a pasta, e não o arquivo.** Num arquivo passado direto, um texto solto é lido como um nome de wordlist ou um caminho. O que vem por `|` conta como arquivo: se pode ter senhas, grave-o numa pasta. De cada 100 senhas, num arquivo passado direto, vão para a lista:
    - 47 em `10.0.0.5|POST|/Abc123|401`, em que a senha está na coluna depois de um método, e em `GET /login/maria/Abc123`. Aqui, passar a pasta no lugar do arquivo não ajuda;
    - 46 em `https://loja.exemplo/entrar;maria/Abc123`, também com outro usuário que parece um pedaço de um caminho, como `rui.luz` ou `1234`. Aqui também, passar a pasta no lugar do arquivo não ajuda;
    - 40 em `maria/Abc123`, `rui.luz/Abc123` e nas outras formas em que a linha pode ser um caminho;
    - 33 quando a senha está sozinha na linha, também depois de um arquivo e números, como em `recon/vazamento.txt:12:98:Abc123`;
    - 6 em `loja.exemplo/login.php:1234:Abc123`, com um usuário de até quatro números, e nas outras formas que medimos, até 3, fora as que têm um número maior nesta página.

## As senhas que ainda podem ir para a lista

A senha vai inteira ou em pedaço, quase sempre sem aviso. Estes são os casos conhecidos:

- a que vem depois de uma `/`, quando a linha tanto pode ser um login como um caminho: `maria/Abc123` tem a mesma forma de `rest/MATA410`. Numa coluna depois de um endereço, como em `https://loja.exemplo/entrar;maria/Abc123` e `https://loja.exemplo/entrar;rui.luz/Abc123`, ela passa também numa pasta. São estes os casos:
    - um usuário de um nome só, como em `maria/Abc123`;
    - um `nome.sobrenome` com maiúsculas no sobrenome, como em `Maria.Silva/Abc123`, ou com um sobrenome de até três letras, como em `rui.luz/Abc123`, que parece um site;
    - um domínio do Windows antes de uma `/`, como em `LOJA/maria/Abc123`;
    - um número de até quatro dígitos, como em `1234/Abc123`, ou com a forma de uma data, como em `202405/Abc123`;
    - qualquer usuário no caminho de um log ou de uma URL, também numa pasta, como em `GET /login/maria/Abc123` e `https://loja.exemplo/login/maria/Abc123`;
    - qualquer usuário depois de um endereço e outra `/`, como em `10.0.0.5/maria.silva/Abc123`;
    - um ponto no lugar do domínio do Windows, como em `.\maria/Abc123`, e uma `\` no lugar da `/`, como em `maria.silva\Abc123`, que tem a forma de uma conta do Windows. Estes passam num arquivo passado direto e, também numa pasta, depois de um caminho sem o site, como em `/entrar;maria.silva\Abc123`;
- a de uma conta do Windows numa coluna depois de um caminho sem o site, também numa pasta, se é um número de até três dígitos ou com cara de ano, como em `/entrar;LOJA\maria:2024`, ou se tem a forma de uma rota e o usuário parece um arquivo ou vem depois de duas `\`, como em `/entrar;LOJA\svc.sql:flamengo` e `/entrar;SRV01\SQL\sa:flamengo`;
- a que começa por `/` e está na coluna depois de um método, também numa pasta, como em `10.0.0.5|POST|/Abc123|401`: a linha é igual à de um log;
- a que tem um método em maiúsculas, um espaço e uma `/`, nessa ordem, também numa pasta, como em `DB_PASSWORD=POST /Abc123`, `senha=!POST /Abc123` e `password="POST /Abc123" status=200`: a linha é igual à de um log com a senha vazia. Passam 67 de cada 100 senhas feitas com essa forma;
- também com um usuário que o comando reconhece, como `maria.silva`, um e-mail ou um CPF, a senha que tem a forma de uma rota ou de um arquivo, como em `maria.silva/flamengo`, `maria.silva/abc/xyz1` e `maria.silva/Abc123.xyz`, e a que tem algo como `?d=`;
- a que só tem letras e vem depois de um hash sem um começo próprio, como o DES crypt, em `Ab.dEf9Gh/Iz1:flamengo`, com um pedaço do hash;
- depois de um `:` no caminho, a que tem a forma de uma rota: só letras, como em `https://loja.exemplo/entrar::flamengo` e `/p:flamengo`, um número de até três dígitos ou com cara de ano, uma versão, como `2024-abc`, e a que começa por uma palavra ou um número antes de uma `/`, de uma `,`, de um `;`, de um `#` ou de algo como `?d=`, como em `https://loja.exemplo/entrar/maria:Flamengo/abc` e `https://loja.exemplo/entrar/maria:Senha;2024`. Num log, também a que tem uma dessas formas antes de uma aspa ou de uma barra invertida, que o nginx escreve como `\x22` e `\x5C`, e o Apache, como `\"` e `\\`, como em `GET /login/maria.silva:flamengo\x22x9`: entra o pedaço antes dela, em cerca de 22 de cada 100 senhas com um desses dois sinais. O mesmo vale para o acento de um site antigo fora da requisição, como em `https://loja.exemplo/login/maria.silva:flamengo\xe7x9`;
- num caminho, também numa pasta, a que tem a forma de um parâmetro da rota com um número no nome, como em `https://loja.exemplo/entrar/$Abc123` e `https://loja.exemplo/entrar/:flamengo10`. Com uma maiúscula logo depois do `:`, como em `:Abc123`, ela sai e é apontada;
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

## Nos pré-lançamentos

Esta página descreve a `0.1.0`. Os pré-lançamentos da `0.1.0-rc.2` à `0.1.0-rc.6` cortam o nome num acento que o log escreve como `\xC3\xA7`: a senha e o CPF depois dele não são apontados, e um pedaço da senha pode ir para a lista ([o que mudou](../releases/0.1.0-rc.7.md)). Os até a `0.1.0-rc.5` deixam passar mais senhas, sem aviso, como a de `https://loja.exemplo/entrar?sair:Abc123`, e os até a `0.1.0-rc.4` perdem também rotas, como as de um log em colunas e as de uma coleção do Postman. Se você montou uma lista com um deles, refaça-a com a [última versão](install.md#baixar).
