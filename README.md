# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos e parâmetros de sistemas brasileiros, mais 263 listas por tecnologia, com os caminhos típicos de frameworks, produtos e plataformas.

> **Status: em desenvolvimento.** A versão atual é a [0.1.0-rc.3](https://github.com/murilobarbosa2002/wordlists-pt-br/releases/tag/v0.1.0-rc.3), um pré-lançamento de 29/12/2026.
> As listas de caminhos e de parâmetros existem e podem ser usadas. As deste projeto (`lists/content/`, `lists/parameters/` e `lists/frameworks/`) foram escritas a partir de vocabulário geral, documentação oficial e código público, **sem coleta de sites**. As de `third-party/`, que também entram na lista combinada, foram feitas por outros projetos, e o `raft` foi extraído de arquivos `robots.txt` de sites. O que ainda não existe está marcado como planejado na tabela abaixo.

<!-- só no GitHub -->
**[Leia a documentação no site](https://murilobarbosa2002.github.io/wordlists-pt-br/)**, com menu e busca, ou siga por esta página.
<!-- fim -->

## Por que existe

As listas mais usadas são quase todas em inglês. Para conteúdo web, o SecLists tem uma em português, a `common_pt-br.txt`, traduzida da `common.txt`, e ela não traz o vocabulário de negócio brasileiro: `cpf`, `boleto`, `pix`, `nfe`, `painel-administrativo`.

Este projeto é um **complemento** a elas. Ele traz os termos mais prováveis de um sistema brasileiro no topo da lista, em português e em inglês, o vocabulário de cada setor, as integrações nacionais (pagamento, nota fiscal, ERPs, órgãos), nomes de parâmetro e uma lista por tecnologia, 79 delas de sistemas e integrações do Brasil.

## Conteúdo

**Para usar num teste, abra `lists/`.** O que está em `vocabulary/` é a fonte escrita à mão, de onde as listas saem, e não serve para carregar no `ffuf`.

| Pasta | O que tem | Situação |
| --- | --- | --- |
| `lists/content/` | A lista de caminhos deste projeto, gerada: a completa, a `-top1k.txt` e a `-first-pass.txt`, de 150 linhas | Existe |
| `lists/parameters/` | A lista de parâmetros, gerada (`cpf`, `id_cliente`, `idCliente`...): a completa e a `-top1k.txt` | Existe |
| [`lists/frameworks/`](lists/frameworks/README.md) | Uma lista por tecnologia (`laravel.txt`, `spring-boot.txt`, `wordpress.txt`...), com os sistemas e as integrações do Brasil em `lists/frameworks/br/` (`totvs-rm.txt`, `sei.txt`, `pix-api.txt`...) | Existe |
| `lists/combined/` | A lista deste projeto, o [`raft`](third-party/raft/README.md) (lista geral de nomes de diretório, quase toda em inglês) e a [lista em português do SecLists](third-party/seclists/README.md) num arquivo só, sem repetições. **GPL-3.0 ou posterior** | Existe |
| `vocabulary/sectors/` | Fonte dos caminhos, escrita à mão: um núcleo comum a todo sistema, ordenado por uso (`00-core.txt`), caminhos que revelam a tecnologia do alvo (`02-stack-markers.txt`), financeiro, saúde, educação, e-commerce, governo, RH, ERP, infraestrutura brasileira e as ações (`01-actions.txt`) | Existe |
| `vocabulary/seeds/` | Fonte dos nomes de parâmetro, escrita à mão: os comuns e os de produtos e integrações | Existe |
| `third-party/` | As duas listas de terceiros, sem alteração, cada uma com a sua licença | Existe |
| `lists/api/`, `lists/subdomains/` | Endpoints de API e subdomínios | Planejado |

A lista de caminhos sai nesta ordem: o núcleo, as ações, os caminhos que revelam a tecnologia, os setores e por fim as variações geradas. A versão `-top1k.txt` traz as primeiras 1.000 linhas, para quando cada requisição conta.

A `directories-first-pass.txt` é outra seleção, para a primeira passada em cada site: os nomes mais usados do núcleo e todos os que revelam a tecnologia do alvo, como `.git/HEAD`, `wp-login.php` e `swagger.json`. Os que costumam executar uma ação numa visita, como `logout` e `excluir`, ficam de fora. Dos nomes de formulário, `edit`, `new`, `register` e `cadastro` ficam nela, e `create`, `editar`, `cadastrar` e `novo` saem: eles estão na `-top1k.txt`. A 3 requisições por segundo, leva menos de um minuto. A ordem dela não foi medida.

## Uso das listas

As listas são arquivos de texto deste repositório, e não vêm no pacote do `wlbr`. Baixe tudo com o `git`:

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git
cd wordlists-pt-br
```

O repositório usa o formato SHA-256 do Git, que um Git anterior ao 2.29 não lê. Nesse caso, baixe o [zip da `main`](https://github.com/murilobarbosa2002/wordlists-pt-br/archive/refs/heads/main.zip).

Para citar num relatório a lista que você usou, fixe a versão: o [zip do código da 0.1.0-rc.3](https://github.com/murilobarbosa2002/wordlists-pt-br/archive/refs/tags/v0.1.0-rc.3.zip) traz as listas dela, e no clone o comando é `git switch --detach v0.1.0-rc.3`.

**Antes de rodar em produção:** as listas têm nomes de ação, como `excluir`, `delete`, `reset` e `logout-all`, e eles já aparecem entre as primeiras linhas. Num sistema mal feito, uma simples visita pode executar a ação ou encerrar a sua sessão. Vale também para um parâmetro: em sistemas antigos, `clientes?excluir=1` apaga o cadastro 1. Tire esses nomes antes, ou combine o uso deles com o responsável pelo sistema. A `directories-first-pass.txt` já vem sem os que conhecemos. Um comando só serve a qualquer outra lista, a de caminhos, a de parâmetros, a de uma tecnologia ou a do alvo:

```bash
grep -viEf lists/actions.grep lists/content/directories-top1k.txt > sem-acoes.txt
grep -viEf lists/actions.grep lists/parameters/parameters.txt > parametros-sem-acoes.txt
```

O primeiro tira 125 das 1.000 linhas. Para ver na tela o que ele tira, sem gravar nada:

```bash
grep -iEf lists/actions.grep lists/content/directories-top1k.txt
```

O filtro procura a raiz do verbo, e por isso pega `gerar-boleto`, `gera_boleto.php`, `cancelaPedido` e `restoreBackup`. Os nomes que só mostram algo ficam, como `listar`. Dos de formulário, `edit`, `new` e `novo` ficam, e `create`, `editar` e `cadastrar` saem, porque em alguns sistemas gravam na hora. Ele também tira algum nome que não age, como `pagar-me`, e nenhum filtro conhece toda ação de um sistema, como `sangria.php` ou `clone.php`: leia o que ficou antes de rodar. No Windows, use o Git Bash ou o WSL. O arquivo não existe nas versões até a rc.3: quem fixou uma delas usa o da `main`.

Nos exemplos abaixo, a `sem-acoes.txt` e a `parametros-sem-acoes.txt` são as duas listas desse comando. Os que usam `directories.txt`, `laravel.txt` ou a lista combinada pedem a lista inteira: em produção, passe cada uma pelo filtro antes, com outro nome de saída.

**Arquivos com segredo:** a primeira passada e a `-top1k.txt` pedem também arquivos que podem trazer senhas ou dados pessoais, como `.env`, `actuator/env`, `backup.zip` e `dump.sql`. Se um deles responder, pare na primeira evidência, não guarde a resposta e avise o responsável pelo sistema. As listas de `lists/frameworks/` pedem mais cuidado ainda: leia os [avisos delas](lists/frameworks/README.md#cuidados).

```bash
# Primeira passada: 150 linhas, a 3 por segundo (sem o -rate, o ffuf não limita a velocidade)
ffuf -w lists/content/directories-first-pass.txt -rate 3 -u https://alvo.exemplo/FUZZ

# Depois, as linhas mais prováveis, já sem os nomes de ação
ffuf -w sem-acoes.txt -u https://alvo.exemplo/FUZZ

# PHP antigo: sem a extensão, nomes como conexao e cadastro não são encontrados
# (para nomes gerais em inglês, como lib e fonts, rode a lista combinada, abaixo)
# Cada extensão repete a lista inteira: com estas cinco, são 6 vezes mais requisições
ffuf -w lists/content/directories.txt -e .php,.bak,.old,.zip,.sql -u https://alvo.exemplo/FUZZ

# Parâmetros: -ac descarta as respostas iguais às de um parâmetro inexistente. O valor não é um número, para um nome de
# ação que escapou do filtro não achar o registro 1. Alguns só reagem ao 1, como debug: rode de novo com ele
ffuf -w parametros-sem-acoes.txt -u "https://alvo.exemplo/pagina?FUZZ=zz9" -ac

# Tecnologia conhecida: a lista dela
ffuf -w lists/frameworks/laravel.txt -u https://alvo.exemplo/FUZZ

# feroxbuster: sem as duas últimas opções, ele repete a lista em cada pasta achada, até 4 níveis,
# e visita os links das páginas, inclusive os de sair e de excluir
feroxbuster -u https://alvo.exemplo -w sem-acoes.txt --no-recursion --dont-extract-links
```

Para cobertura máxima, use a lista combinada. Ela começa por esta lista e continua com o `raft` e com a do SecLists. São cerca de 32.900 linhas, contra cerca de 2.000 da lista deste projeto, então ela faz cerca de 16 vezes mais requisições. Ela não inclui os arquivos de `lists/frameworks/`:

```bash
ffuf -w lists/combined/directories.txt -u https://alvo.exemplo/FUZZ
```

Para usar com outra lista sua, junte as duas num arquivo só, com esta na frente. Passar duas opções `-w` ao `ffuf` não soma as listas: multiplica o número de requisições.

```bash
awk '!visto[$0]++' lists/content/directories.txt minha-lista.txt > juntas.txt
```

No Burp Intruder, carregue o arquivo como lista de payloads simples. Em "Payload encoding", confira se a `/` não é codificada: com `%2F` no lugar dela, um caminho como `.git/HEAD` pode não ser encontrado.

### Uma lista sob medida para o alvo

O `wlbr target` monta uma lista com o vocabulário do próprio alvo, a partir das URLs que você já tem do teste: do Burp, com "Copy URLs", do `gau`, do `katana` ou do `httpx`. Elas podem vir uma por linha, no JSON dessas ferramentas (`katana -jsonl` e `httpx -json`), num CSV, no XML do Burp, num `robots.txt`, num `sitemap.xml`, num log ou no meio de uma nota. Ele não usa a rede e aceita qualquer domínio. Veja [como instalar](#instalar).

```bash
# Na pasta do teste, fora deste repositório: lê tudo o que está em recon/ e só aproveita o site do alvo
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt

# Os nomes de ação do próprio alvo saem com o filtro do repositório, sem sair da pasta do teste
grep -viEf ../wordlists-pt-br/lists/actions.grep alvo.txt > alvo-sem-acoes.txt
grep -viEf ../wordlists-pt-br/lists/actions.grep alvo-parameters.txt > alvo-parametros-sem-acoes.txt

ffuf -w alvo-sem-acoes.txt -u https://alvo.exemplo/FUZZ
ffuf -w alvo-parametros-sem-acoes.txt -u "https://alvo.exemplo/pagina?FUZZ=zz9" -ac

# As URLs também podem vir de um arquivo só ou direto de outro comando
wlbr target --urls urls.txt --output alvo-2.txt
gau alvo.exemplo | wlbr target --output alvo-3.txt
katana -u https://alvo.exemplo -jsonl -omit-raw -omit-body | wlbr target --output alvo-4.txt
```

- **De onde ele lê:** o `--urls` pode se repetir, com arquivos e pastas. Numa pasta, ele lê também as subpastas, menos as que começam com ponto, como a `.git`, e pula o que não é texto, como uma imagem. Ele não segue atalhos. No fim, diz quantos arquivos leu, quantos não tinham nenhuma URL, com o nome dos 10 primeiros, e o que não conseguiu abrir.
- **De que site:** com `--host alvo.exemplo`, só entram os nomes desse site e dos subdomínios dele. A opção pode se repetir. Um caminho sem o site, como `/painel` num log, e os campos de um formulário entram sempre, e o comando diz quantos foram. Uma wordlist com `/` na frente de cada linha entra do mesmo jeito: deixe-a fora da pasta. Sem o `--host`, entram também os nomes dos sites de terceiros que o histórico do Burp e os logs trazem.
- **O tamanho:** o `--max 500` grava só os 500 primeiros nomes de cada lista, e as variações são as primeiras a sair. O comando diz quantos ficaram de fora.
- **A ordem:** primeiro os nomes que aparecem em mais páginas do alvo, como estão lá. Depois as variações: plural em português, hífen e sublinhado, minúsculas, sem acento e, nas páginas como `login.php`, sem a extensão. Um parâmetro como `id_cliente` ganha `idCliente` e `idcliente`, sem plural.
- **O que sai:** números de identificação, datas, hashes, nomes com espaço, com símbolos como `!` ou com mais de cinco palavras separadas por hífen ou sublinhado, e imagens, áudio, vídeo, fontes e folhas de estilo nos formatos mais comuns, como `.png`, `.mp3`, `.mp4`, `.woff2` e `.css`. Um `.wav`, um `.avi` ou um `.tiff` fica. Um CPF, um e-mail ou um token longo no meio da URL sai sozinho, e o resto dela é aproveitado.
- **O que pode passar:** o nome de uma pessoa, como `/maria-silva`, um nome com um número de até três dígitos ou com cara de ano, como `pedido-104`, alguns tokens com menos de 32 caracteres seguidos e uma senha, inteira ou em pedaço, nos casos abaixo. Leia a lista antes de rodá-la e antes de entregá-la a alguém.
- **Dado pessoal na URL:** o comando diz em que linhas do seu arquivo há documento, e-mail, conta, senha ou chave privada (as 100 primeiras de cada arquivo) e, à parte, token longo ou telefone e o que tem cara de credencial (de cada um, as 10 primeiras de cada arquivo). Confira-as, porque isso pode ser um achado do teste. A busca vale para todas as URLs, inclusive as que o `--host` deixa fora da lista.
- **O que conta como senha:**
    - o que vem antes do `@` de um endereço, como em `https://usuario:senha@loja.exemplo` e `mysql://root:Abc/xyz@10.0.0.5`, também com um sinal como `)`, `}`, `>` ou aspas na senha. Com um desses sinais, o endereço pode não dar nomes;
    - um parâmetro com `senha`, `password`, `passwd` ou `pwd` no nome, como `?newpassword=`, ou com `pass` como palavra inteira, como `?user_pass=`;
    - uma linha de configuração, como `DB_PASSWORD=...`, também com `;` no fim, com `==` ou na saída do `grep -rn` de qualquer arquivo;
    - um campo de senha de um `multipart/form-data`;
    - um campo com um desses nomes colado a uma URL que vem depois de um `=`, como em `http.url=https://loja.exemplo,senha=...`;
    - o formato das listas de credenciais vazadas, `loja.exemplo/entrar:usuario:senha` ou `usuario:senha:https://loja.exemplo`, em que só o endereço vira nome.
- **Chave privada:** o que está entre o `-----BEGIN` e o `-----END` de uma chave privada não dá nome, também na saída do `grep`, num `diff` ou num log, a não ser uma linha com uma URL. A linha do `-----BEGIN` é apontada, também quando a chave inteira está numa linha, como num JSON. Num `.ppk`, a chave do PuTTY, é a do `Private-Lines`, e numa chave sem o começo, como a de um `tail id_rsa`, a do `-----END`. De um certificado, de uma chave pública ou de uma chave cortada, saem as linhas que parecem base64 e a última, mais curta. Sem marca nenhuma, sai a linha só de base64 com 60 sinais ou mais, apontada com os tokens se dava um nome. Logo depois de uma chave cortada, um caminho com número e sem nenhuma palavra, como `/V2/CLIENTES`, pode ser tomado por essa última linha, e num `.ppk` a que só falta a última, a rota seguinte também. Uma rota com um ID comprido e sem uma palavra inteira nem um nome composto comprido, como `/NFE/<ID>` ou `/GetConta/<ID>`, também sai, porque tem a forma de uma linha de base64.
- **O que tem cara de credencial:** `endereço;maria;Abc/xyz`, com `;` ou `|`, e `endereço:LOJA/maria:senha`, com o domínio do Windows. A credencial pode vir depois de outras colunas, como em `endereço;200;maria;Abc/xyz`. O que parece senha fica fora da lista, e a linha aparece à parte, se a senha dava um nome. Com `|` ou com o domínio do Windows, o último nome do endereço também não entra. Um texto comum pode ter a mesma forma: de `https://loja.exemplo/pedidos;Vendas;Pedidos/Emitir`, `pedidos` fica e `Emitir` sai, e de `https://loja.exemplo/wiki/Usuario:Maria/Testes:Rascunho/editar`, saem os dois nomes com `:` e o que vem depois deles no caminho. Num arquivo passado direto, `base=loja/pedidos;` também perde o nome. Um nome que aparece também em outra linha continua na lista.
- **Chave e token:** numa linha `NOME=valor`, o valor de um nome que acaba em `API_KEY`, `ACCESS_KEY`, `SECRET_KEY`, `PRIVATE_KEY`, `SECRET`, `AUTH_TOKEN` ou `ACCESS_TOKEN` não vai para a lista. Se ele dava um nome, como em `API_KEY=/abc/xyz`, a linha é apontada com os tokens. `CLIENT_SECRET=/conta/chave` perde os nomes pelo mesmo motivo. Outro nome, como `GITHUB_TOKEN`, não conta. Um valor que é uma URL inteira, como `https://loja.exemplo/conta`, dá os nomes dele. Com `:`, como em `API_KEY: /abc/xyz`, os nomes ficam, sem aviso.
- **O que passa sem aviso:** o comando não é um buscador de segredos. Entre o que ele não aponta estão:
    - um parâmetro com outro nome, como `?pin=` ou `?userpass=`, e uma chave que não dava nome, como `API_KEY=Abc123`;
    - a senha que é um campo de um JSON, de um YAML ou de um XML, que está no meio de um código ou que tem um espaço num formulário;
    - numa linha de configuração que acaba em `;`, que tem `==` ou que vem do `grep` de um arquivo de extensão desconhecida, pode faltar o aviso da senha que tem um espaço entre aspas, da só de letras e da que tem `$`, parênteses ou chaves. Com um espaço em volta do `=`, falta para quase toda senha, como em `DB_PASSWORD = Abc123;` e em `recon/my.cnf:3:password = Abc123`;
    - a saída do `grep` de um arquivo com espaço no nome;
    - a senha antes do `@` que começa por aspas ou tem uma aspa junto de `,`, `:`, `;`, `=`, `>` ou de um sinal de abrir ou de fechar, como num JSON ou numa tag; a que tem um sinal como `)`, ou um `+` num `.env` ou num parâmetro, e começa por um número que pode ser a porta, como em `https://ana:12;abc)x@loja.exemplo` e `DB_URL=mysql://ana:996+Abc@10.0.0.5`; a que começa por um número desses e tem `&nome=` logo depois, num parâmetro, como em `?u=mysql://ana:8080&b=1@10.0.0.5`; a que tem um desses sinais, ou esse `+`, e algo como `&nome=`, que é a forma de uma query; a de um usuário com um desses sinais ou com um `+`, ou que é um e-mail e tem uma senha com um deles; a que começa como um modelo, como `<senha>`; e a que está codificada num parâmetro e só tem `/`, `?` ou `#`;
    - a credencial no valor de um parâmetro, como em `?id=1:usuario:senha`, a separada por `;` ou `|` numa senha sem `/` nem `?`, como `entrar;maria;Abc123`, a que está entre aspas num CSV, a que não tem nome de senha e vem colada depois da aspa simples que fecha uma URL, como em `['--url=https://loja.exemplo/a','--proxy=ana:Abc123@10.0.0.5:3128']`, a que tem o domínio do Windows depois de um endereço sem caminho, como `https://loja.exemplo:LOJA/maria:Abc123`, a que está na ordem `usuario:senha:endereço` sem o `https://`, e a que tem um sinal como `;` ou `?` na senha que vem antes de uma URL.
- **Quanto ainda passa:** medimos no código da `main` de 29/12/2026, com 4.000 senhas inventadas em cada forma de linha. Como a conta é feita, e quando uma forma vira um conserto, está no [ADR-0017](docs/adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue).
    - **Na maioria das linhas, pouco.** Escrevemos à mão 394 linhas como as de ferramentas e arquivos comuns, da saída do `hydra` e do `netexec` a um `.env` e às senhas exportadas do Chrome. Em 356, passa menos de uma senha em cada 100. Não rodamos as ferramentas.
    - **Passe a pasta, e não o arquivo.** Num arquivo passado direto, um texto solto é lido como um nome de wordlist ou um caminho. O que vem por `|` conta como arquivo: se pode ter senhas, grave-o numa pasta. De cada 100 senhas, num arquivo passado direto, vão para a lista:
        - 40 em `maria.silva/Abc123`, em `loja.exemplo/maria:Abc123`, que é como o Impacket escreve, em `?:Abc123`, da saída do `john --show`, em `maria:/entrar:Abc123`, em `12:/entrar:maria:Abc123`, em `intranet/entrar:LOJA/maria:Abc123` e em `web/dump.sql:1;maria:loja.exemplo/entrar:Abc123;ativo`. Dentro de um JSON, ou com `@10.0.0.5` no fim, 14;
        - 33 quando a senha está sozinha na linha, também depois de um arquivo e números, como em `recon/vazamento.txt:12:98:Abc123`;
        - 10 depois de um hash quebrado, como no `hashcat.potfile`, somando todos os tipos. Se o hash tem uma `/`, de 14 a 26.
        - Numa pasta, em todas estas, até 2.
    - **A pasta não ajuda nestas.** De cada 100 senhas, vão para a lista:
        - 45 com o usuário em branco, como em `https://loja.exemplo/entrar::Abc123`, com a senha no próprio caminho, como em `https://loja.exemplo/entrar/maria:Abc123`, e com um espaço, como em `maria: https://loja.exemplo/entrar:Abc123`;
        - 40 em `/p:Abc123`, `/pass:Abc123` e `/password:Abc123`, no começo da linha, e em `/entrar:LOJA/maria:Abc123`;
        - 13 depois de uma palavra de log, como em `ERROR:maria:https://loja.exemplo/entrar:flamengo`;
        - 3 num CSV que começa pelo endereço, como o do LastPass.
    - **Nas outras formas que medimos,** até 6 em cada 100.
- **A senha que ainda pode ir para a lista,** inteira ou em pedaço, quase sempre sem aviso. Estes são os casos conhecidos:
    - a de um login com barra, como em `maria.silva/Abc123`, e a que vem depois de `?:`, como na saída do `john --show`;
    - a de um hash quebrado, como em `$P$B1234567/abcdefghijklmnopqrstu:Abc123`, e a que vem depois de um domínio completo e do usuário, como em `loja.exemplo/maria:Abc123`;
    - a separada por vírgula, como em `https://loja.exemplo/entrar,maria,Abc/xyz`, e a que começa por `/` depois de `;` ou `|`, como em `https://loja.exemplo/entrar;maria;/Abc/xyz`;
    - com `;` ou `|`, a que vem antes do usuário, a de um usuário com até quatro números e a que tem no meio o próprio separador, um espaço antes de uma `/` ou algo como `?d=`;
    - a que vem depois de um `:` e começa por `/`, como em `senha: /Abc/xyz`, e a que tem um espaço antes de uma `/` num formulário, como em `usuario=ana&senha=Abc /xyz`, num parâmetro ou numa credencial. Em `https://loja.exemplo/a?senha=Abc /xyz` e em `/entrar:maria:Abc /xyz`, a linha é apontada. Sem o `https://` ou a `/` do começo, como em `loja.exemplo/entrar:maria:Abc /xyz`, não é;
    - a de um usuário que é um número de até oito dígitos, como uma matrícula, num endereço sem o `https://`, na ordem `usuario:endereço:senha` ou sozinha com ele na saída do `grep`. Com um CPF ou um telefone, só as formas dos outros itens. O número tem a forma da linha do `grep`, e por isso passam:
        - se ele tem até quatro dígitos, a sem número ou com um sinal de código, como em `loja.exemplo/login.php:1234:flamengo` e `loja.exemplo/login.php:1234:Senha;2024`, e, se ele tem até dois e está sozinho com ela na saída do `grep -n`, qualquer uma, como em `recon/vazamento.txt:12:98:Abc123`;
        - num endereço sem domínio, como `intranet/login.php`, e na saída do `grep` sem o `-n` de um arquivo de código, como `web/dump.sql:1234:Abc123`, qualquer uma se ele tem até quatro, e essas duas se tem até oito;
        - na saída do `grep` sem o `-n` de um arquivo de dados, qualquer uma, como em `recon/vazamento.txt:123456:Abc123`;
        - na ordem `usuario:endereço:senha`, também essas duas, com ou sem o `https://`, e qualquer uma se o endereço não tem nem ele nem um domínio;
        - em todas, a que começa por `/`, a que tem uma `/` e um dos sinais `:`, `=`, `<`, `>`, `{` ou `}`, como `Abc1/xyz=`, a que tem a forma de um caminho, como `flamengo/10/1990` e `abc1/v2`, e a que vem depois de dois espaços ou mais;
    - na ordem `usuario:https://loja.exemplo/entrar:senha`, a que começa como uma rota, com uma palavra em minúsculas antes de uma `/`, um `?` ou um `#`, como em `maria:https://loja.exemplo/entrar:flamengo/10`, a que tem um `@` e uma `/` depois de um endereço sem caminho, como em `maria:https://loja.exemplo:Abc@1/xyz`, e a que vem depois de um `,`, um `;` ou um `|` no endereço, como em `maria:https://loja.exemplo/entrar;id=1:Abc1/xyz`. Numa linha de log, como `ERROR:maria:https://loja.exemplo/entrar:flamengo`, também a que não tem número;
    - a que vem antes do endereço e tem uma `/`, um `?` ou um `#`, como em `1234/56789-0:Abc1?xyz:https://loja.exemplo/entrar`;
    - sem o `https://`, quando o endereço se confunde com um caminho:
        - a de um usuário antes de um caminho sem site, como em `maria:/entrar:Abc123`, ou depois dele com o número da linha na frente, como em `12:/entrar:maria:Abc123`, e, na saída do `grep` sem o `-n` de um arquivo de código, a de um usuário antes do endereço dentro de um JSON ou depois de outra coluna, como em `web/dump.sql:1;maria:loja.exemplo/entrar:Abc123;ativo`;
        - a de um usuário com o domínio do Windows, se o endereço não tem um domínio ou não está no começo da linha, como em `/entrar:LOJA/maria:Abc123`;
        - com `;` ou `|`, a que tem uma `/`, um `?` ou um `#`, se o usuário vem antes do endereço, se o endereço não está na primeira coluna ou se ele não tem um domínio, como em `intranet/entrar;maria;Abc1/xyz`;
    - a que está no próprio caminho, como em `https://loja.exemplo/entrar/maria:Abc123`;
    - a de uma opção de comando, como em `/p:Abc123`, e a que está na linha de baixo de `Password:`;
    - a de um usuário em branco, como em `https://loja.exemplo/entrar::Abc123`;
    - a que vem antes do `@` e começa por `/` ou `?`, se o usuário tem um ponto, como em `https://joao.silva:/Abc/x@loja.exemplo`, a que começa por um número seguido de `/` ou `?` e tem `{`, `}`, `<`, `>` ou aspas, como em `https://ana:12/xyz}1@loja.exemplo`, e, às vezes sem aviso, a que tem a forma de um site com porta ou de uma query: num endereço `http`, `https`, `ws` ou `wss`, a que começa por um número de 80 a 65535 seguido de `/`, `?` ou `&`, como em `https://ana:3306/Abc/x@loja.exemplo`; em outro, como `mysql://`, só se ela também tem algo como `?nome=` ou `&nome=`; e a de um usuário com ponto que tem algo como `&nome=`;
    - uma linha de uma chave privada de uma saída com cor, como a do `grep --color=always`, ou de um log em que as letras antes dela mudam a cada linha. Na saída do `grep` ou num log, também a que não tem marca nenhuma ou está separada das marcas por 10 linhas seguidas de outra coisa. De uma chave cortada, sem marcas ou de um arquivo ordenado, como o do `sort -u`, às vezes a última linha dela e, mais raro, uma do meio que começa por `/` e tem um trecho com cara de palavra. Se o corte cai no meio de uma linha, como o do `tail -c`, também o que sobra dela;
    - com o domínio do Windows em minúsculas numa coluna, como em `https://loja.exemplo/entrar;loja/maria;Abc/xyz`;
    - num arquivo passado direto, a de `maria;Abc/xyz`, sem o endereço, e a de um `multipart/form-data` na saída do `grep` de um arquivo de extensão desconhecida.
- **O valor de um parâmetro:** não vai para a lista, a não ser que tenha um `&` sem codificar, porque o que vem depois dele é lido como outro nome, ou um espaço antes de uma `/`.
- **O que é apontado à toa:** um nome que só cita a senha, como `PASSWORD_MIN_LENGTH=8` e `tem_senha=sim /conta/entrar`, em que o caminho também sai da lista, um texto que só cita o `-----BEGIN` de uma chave privada ou o `Private-Lines` de um `.ppk`, um número de 11 ou 14 dígitos sozinho na linha que passe por acaso na conta do CPF ou do CNPJ, um em cada cem, e um texto que só tem a mesma forma, como em `loja.exemplo/a:b:c` ou `app:worker:https://loja.exemplo`. O que vem depois dele não vira nome, a não ser a URL. O mesmo acontece com uma URL que tem um `:` no caminho e está colada depois de uma palavra, como em `maria:https://loja.exemplo/wiki/Especial:Busca/abc`: `Especial:Busca` e `abc` saem da lista.
- **Como ele lê uma linha:** aproveita toda URL `http`, `https`, `ws` ou `wss` que esteja sozinha, entre aspas ou parênteses, ou depois de um espaço, de uma vírgula, de um `;`, de um `|`, de um `:`, como no log do Python, ou de um nome e um `=`, como em `http.url=` e `--url=`. A URL acaba num espaço, numa aspa dupla, em `<`, `>`, `\` ou crase, e num `)`, `]` ou `}` que não foi aberto nela: de `https://loja.exemplo/a)b/conta`, `conta` não vira nome. Aproveita também um caminho que esteja sozinho, no começo, no fim depois de colunas, depois de um método, como em `GET /painel`, ou numa regra de um `robots.txt`, como `Disallow: /painel`. O corpo de um formulário sozinho na linha, com dois campos ou mais, como `usuario=ana&senha=...`, dá o nome deles à lista de parâmetros. Uma linha de configuração, como `LOGIN_URL=/conta/entrar`, só dá nomes se o valor for um endereço, e numa pasta, só se ele começar por `http://`, `https://`, `ws://` ou `wss://`. Um caminho no meio de uma frase não vira nome. Da saída do `grep -rn`, o `arquivo:linha:` do começo é ignorado, se o arquivo tem uma extensão conhecida, como `.txt`, e o resto é lido como se estivesse no próprio arquivo. Uma palavra solta depois desse número pode ser a senha de um CPF ou de uma matrícula. Ela sai da lista, e a linha é apontada: num arquivo de código, a que tem um número, acima da linha 9.999; quando a primeira pasta tem a forma de um domínio, como em `loja.exemplo/index.html:12:` e `Loja.Web/app.js:12:`, a que tem um número, em qualquer linha, e qualquer uma acima da 9.999; e, com o número da coluna, como na saída do `rg --vimgrep`, a que tem um número, a partir da coluna 100, e qualquer uma a partir da 10.000, como `api/pedidos` num JavaScript minificado. Um caminho com a `/` do começo não sai. Em qualquer linha, sai o fim de uma URL com um `:` no caminho e um número depois dele, como `wiki/Especial:Pagina2`, com o texto que vem depois.
- **O que ele não lê:**
    - Uma linha sem URL **não passa pela busca de dado pessoal nem de senha**, a não ser uma linha de configuração, o campo de senha de um `multipart/form-data`, o começo ou o fim de uma chave privada, um CPF ou CNPJ sozinho na linha e uma linha só de base64 que daria um nome. O comando diz quantas foram.
    - Numa linha que tem outra URL, a que está colada a um símbolo como `-`, `+`, `#`, `]` ou `)`. A senha num parâmetro dela não é apontada, e nada avisa.
    - O que vem depois do `#` não vira nome, e com ele as rotas de muitas SPAs. Uma URL dentro do parâmetro de outra também não dá nomes, mas a senha dela é apontada.
    - `login.php` sozinho é tomado pelo nome de um site: ponha uma `/` na frente de um caminho que comece por um nome com ponto.
    - O corpo de um formulário entre aspas, dentro de um JSON ou de um comando, não é lido como formulário, e a senha pode não ser apontada. De um `multipart/form-data`, só o campo de senha ou de chave é reconhecido: o valor de outro campo é lido como uma linha qualquer.
    - Numa pasta, uma palavra sozinha na linha só é lida com a `/` na frente, com parâmetros, como `entrar?id=1`, ou com uma credencial depois de um domínio, porque pode vir de uma wordlist ou de uma lista de usuários. Para ler esse arquivo inteiro, passe-o direto no `--urls`.
- **Páginas que não existem:** o código de resposta não é lido. Se a ferramenta grava também o que deu 404, esses nomes entram na lista.
- **O corpo da página no JSON:** sem o `-omit-raw` e o `-omit-body`, o `katana` grava a resposta inteira, e os links dela com `http://` ou `https://` também entram na lista. Os relativos, como `/conta`, não.
- **Um site novo do mesmo cliente:** sem URLs dele ainda, a lista pode sair das URLs dos outros sites do cliente. Use-as só se o contrato permitir levar dados de um teste para outro.
- **Onde grava:** os caminhos vão para o arquivo do `--output`, e os parâmetros, para outro, com `-parameters` no nome, como `alvo-parameters.txt`. Um arquivo que ficaria vazio não é criado. Os dois têm de ser novos, e nunca ficam dentro deste repositório, que é público. A lista tem nomes do alvo: guarde-a com os dados do teste.

O cuidado com `excluir`, `delete` e `logout` vale ainda mais aqui, porque são ações que existem no alvo. Para continuar com a lista geral, junte as duas como acima, com a do alvo na frente. O ganho sobre a lista geral ainda não foi medido.

## O CLI `wlbr`

Para usar as listas prontas, você não precisa do `wlbr`. Ele serve para montar a [lista do alvo](#uma-lista-sob-medida-para-o-alvo) e para gerar e conferir as listas deste repositório. É escrito em Rust, e o CI testa em Linux e Windows. O macOS não é testado no CI, embora o código seja Rust puro e deva compilar lá.

### Instalar

Cada [versão publicada](https://github.com/murilobarbosa2002/wordlists-pt-br/releases) traz o programa pronto para Windows 10 ou mais novo e para Linux, os dois de 64 bits (x86_64). Nenhum pede que você instale algo antes. O de Windows foi aberto na máquina do GitHub e num Windows 11 de desenvolvimento, e não num Windows 10. O de Linux foi aberto na máquina do GitHub e num Ubuntu 26.04 sem o Rust, pelo WSL. O pacote só tem o programa e as licenças: as listas ficam neste repositório. Baixe o arquivo do seu sistema e o `SHA256SUMS`, e confira o que veio. O segundo comando usa o [`gh`](https://cli.github.com) com uma conta do GitHub: na primeira vez, rode `gh auth login` antes:

```bash
sha256sum --check --ignore-missing SHA256SUMS                                           # o arquivo chegou inteiro
gh attestation verify wlbr-*-linux-x86_64.tar.gz --repo murilobarbosa2002/wordlists-pt-br  # e saiu deste repositório
```

No Windows, `Get-FileHash <arquivo>` mostra o hash para comparar com o do `SHA256SUMS`, e o segundo comando é o mesmo, com o nome do `.zip`. O sistema pode avisar que o autor é desconhecido, porque o programa não tem a assinatura de código da Microsoft.

Depois, descompacte. O programa fica numa pasta com o nome da versão, como `wlbr-0.1.0-rc.3-linux-x86_64`: ponha essa pasta no `PATH`, ou chame o `wlbr` pelo caminho dele.

Para usar o código de agora, ou num sistema sem pacote, compile com o [Rust](https://rustup.rs) e um linker de C ([o que instalar](docs/contributing/setup.md#o-que-instalar)), na pasta deste repositório:

```bash
cargo install --locked --path crates/wlbr
```

### Para quem mantém as listas

Os outros comandos só interessam a quem mantém as listas, e rodam na pasta do repositório:

```bash
wlbr generate     # vocabulary/ -> lists/content/ e lists/parameters/ (completa, top1k e first-pass)
wlbr verify       # duplicadas, linhas vazias, UTF-8, LF, forma do termo e dados pessoais
wlbr combine      # lists/content/ + raft + SecLists -> lists/combined/directories.txt (GPL-3.0 ou posterior)
wlbr diff --seclists <pasta> --list <arquivo>   # sobreposição com o SecLists
```

## Resultados

Medição de dezembro de 2026, com as rotas de 1.089 projetos brasileiros públicos no GitHub, em PHP, JavaScript, C#, Python, Java, Go e Ruby. Metade deles serviu para escolher e ordenar os termos. Os números abaixo vêm da outra metade, 545 projetos que não participaram da escolha: quanto das rotas de cada projeto a lista contém, em média. A amostra não é publicada, então ninguém de fora refaz a conta.

| Primeiras linhas | Esta lista | `raft-medium-directories` |
| --- | --- | --- |
| 100 | 37,7% | 13,9% |
| 500 | 55,7% | 24,9% |
| 1.000 | 60,2% | 30,4% |
| Lista inteira | 62,7% (2.043 linhas) | 57,7% (29.999 linhas) |
| As três listas juntas (`lists/combined/`) | 73,2% (32.931 linhas) | |

O que esses números **não** dizem:

- Eles comparam listas entre si. Não preveem quantos caminhos serão achados num sistema em produção, e nenhum teste contra um alvo foi feito.
- Muitos dos projetos são pequenos, e a busca por tema (agendamento, clínica, condomínio) favorece o vocabulário desses temas.
- PHP sem framework continua sendo o caso mais difícil: os nomes de arquivo são compostos e quase únicos, como `cadastrar_produto.php`.
- Os arquivos de `lists/frameworks/` não entram na conta: a medição usa as rotas que cada projeto escreve, e não as do produto que ele instala.

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar um sistema de terceiros sem permissão pode ser crime ([artigo 154-A do Código Penal](docs/legal.md#uso-permitido)). Os autores não se responsabilizam pelo uso indevido. Detalhes sobre como as listas deste projeto são construídas, sem dados pessoais e sem tocar em sistemas de terceiros, e sobre as listas de terceiros, estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

## Licença

O repositório tem arquivos com licenças diferentes, e cada um mantém a sua:

| O quê | Licença |
| --- | --- |
| O código, a documentação e as listas deste projeto (`vocabulary/sectors/`, `vocabulary/seeds/`, `lists/content/`, `lists/parameters/`, `lists/frameworks/`) | [MIT](LICENSE) |
| `third-party/raft/raft-medium-directories.txt` | [GPL-3.0 ou posterior](third-party/raft/COPYING) |
| `third-party/seclists/common_pt-br.txt` | [MIT, do SecLists](third-party/seclists/LICENSE) |
| `lists/combined/directories.txt` | [GPL-3.0 ou posterior](LICENSES/GPL-3.0-or-later.txt), porque inclui o `raft` |

Rodar qualquer uma delas num teste autorizado não traz obrigação de licença. Quem **redistribui** a combinada ou o `raft` (publica num repositório, inclui numa ferramenta ou imagem Docker, entrega o arquivo a alguém) precisa manter a GPL e os avisos descritos em [`lists/combined/README.md`](lists/combined/README.md) e [`third-party/raft/README.md`](third-party/raft/README.md). Para ficar só na MIT deste projeto, use os arquivos de `lists/content/`, `lists/parameters/` e `lists/frameworks/`; ao redistribuí-los, inclua o [`LICENSE`](LICENSE). O `REUSE.toml` declara a licença de cada arquivo num formato que ferramentas leem.
