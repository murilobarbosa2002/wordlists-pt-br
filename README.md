# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos e parâmetros de sistemas brasileiros, mais 263 listas por tecnologia, com os caminhos típicos de frameworks, produtos e plataformas.

> **Status: em desenvolvimento.** A versão atual é a [0.1.0-rc.4](https://github.com/murilobarbosa2002/wordlists-pt-br/releases/tag/v0.1.0-rc.4), um pré-lançamento de 30/12/2026.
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

Para citar num relatório a lista que você usou, fixe a versão: o [zip do código da 0.1.0-rc.4](https://github.com/murilobarbosa2002/wordlists-pt-br/archive/refs/tags/v0.1.0-rc.4.zip) traz as listas dela, e no clone o comando é `git switch --detach v0.1.0-rc.4`.

**Antes de rodar em produção:** as listas têm nomes de ação, como `excluir`, `delete`, `reset` e `logout-all`, e eles já aparecem entre as primeiras linhas. Num sistema mal feito, uma simples visita pode executar a ação ou encerrar a sua sessão. Vale também para um parâmetro: em sistemas antigos, `clientes?excluir=1` apaga o cadastro 1. Tire esses nomes antes, ou combine o uso deles com o responsável pelo sistema. A `directories-first-pass.txt` já vem sem os que conhecemos. Um comando só serve a qualquer outra lista, a de caminhos, a de parâmetros, a de uma tecnologia ou a do alvo:

```bash
grep -viEf lists/actions.grep lists/content/directories-top1k.txt > sem-acoes.txt
grep -viEf lists/actions.grep lists/parameters/parameters.txt > parametros-sem-acoes.txt
```

O primeiro tira 125 das 1.000 linhas. Para ver na tela o que ele tira, sem gravar nada:

```bash
grep -iEf lists/actions.grep lists/content/directories-top1k.txt
```

O filtro procura a raiz do verbo, e por isso pega `gerar-boleto`, `gera_boleto.php`, `cancelaPedido` e `restoreBackup`. Os nomes que só mostram algo ficam, como `listar`. Dos de formulário, `edit`, `new` e `novo` ficam, e `create`, `editar` e `cadastrar` saem, porque em alguns sistemas gravam na hora. Ele também tira algum nome que não age, como `pagar-me`, e nenhum filtro conhece toda ação de um sistema, como `sangria.php` ou `clone.php`: leia o que ficou antes de rodar. No Windows, use o Git Bash ou o WSL. O arquivo não existe nas versões até a `0.1.0-rc.3`: quem fixou uma delas usa o da `main`.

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

O `wlbr target` monta uma lista com o vocabulário do próprio alvo, a partir das URLs que você já tem do teste, como as do Burp, do `gau` ou do `katana`. Ele não usa a rede.

```bash
# Na pasta do teste, fora deste repositório: lê tudo o que está em recon/ e só aproveita o site do alvo
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt
```

Leia a lista antes de rodá-la ou de entregá-la a alguém: ela pode ter o nome de uma pessoa ou uma senha. Se o que você juntou pode ter senhas, passe a pasta no `--urls`, e não os arquivos dela nem a saída de outro comando por `|`, porque assim passam bem menos. Tire os nomes que executam uma ação, como `excluir` e `logout`, que aqui existem no alvo.

Os comandos para isso, o que ele aponta e o que ainda pode passar estão em [a lista do alvo](docs/guide/target-list.md).

## O CLI `wlbr`

Para usar as listas prontas, você não precisa do `wlbr`. Ele monta a lista do alvo, com o comando `wlbr target`, e vem pronto para Windows e Linux: veja [como instalar](docs/guide/install.md).

### Para quem mantém as listas

Quem gera e confere as listas deste repositório é outro programa, o `wlbr-lists`, que não vem no pacote publicado e roda na pasta do repositório. Os comandos dele estão em [listas](docs/contributing/lists.md#os-comandos). Até a `0.1.0-rc.3`, eles vinham dentro do `wlbr`.

## Resultados

São duas medidas: quanto das rotas de um projeto a lista contém, e quantas rotas ela acha num sistema instalado.

### Contra as rotas de projetos públicos

Medição de dezembro de 2026, com as rotas de 1.089 projetos brasileiros públicos no GitHub, em PHP, JavaScript, C#, Python, Java, Go e Ruby. Metade deles serviu para escolher e ordenar os termos. Os números abaixo vêm da outra metade, 545 projetos que não participaram da escolha: quanto das rotas de cada projeto a lista contém, em média. A amostra não é publicada, então ninguém de fora refaz a conta.

| Primeiras linhas | Esta lista | `raft-medium-directories` |
| --- | --- | --- |
| 100 | 37,7% | 13,9% |
| 500 | 55,7% | 24,9% |
| 1.000 | 60,2% | 30,4% |
| Lista inteira | 62,7% (2.043 linhas) | 57,7% (29.999 linhas) |
| As três listas juntas (`lists/combined/`) | 73,2% (32.931 linhas) | |

O que esses números **não** dizem:

- Eles comparam listas entre si. Não preveem quantos caminhos serão achados num sistema em produção.
- Muitos dos projetos são pequenos, e a busca por tema (agendamento, clínica, condomínio) favorece o vocabulário desses temas.
- PHP sem framework continua sendo o caso mais difícil: os nomes de arquivo são compostos e quase únicos, como `cadastrar_produto.php`.
- Os arquivos de `lists/frameworks/` não entram na conta: a medição usa as rotas que cada projeto escreve, e não as do produto que ele instala.

### Em sistemas instalados

Ensaio de 31 de dezembro de 2026, com as listas e o `wlbr` da `main`, depois da `0.1.0-rc.4`. Foram três sistemas brasileiros de código aberto, instalados na própria máquina, sem internet e com dados inventados: MapOS 6.0.0, SAPL 3.1.165 e i-Educar 2.11.0. As [regras da conta](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/207#issuecomment-8266843672) foram publicadas antes da medição.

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
- **A lista do alvo,** com o mesmo número de linhas da `-top1k`, achou mais rotas novas no SAPL, quase o mesmo no MapOS e menos no i-Educar ([os números](docs/guide/target-list.md#quanto-ela-acha)).
- **Respostas falsas:** sem login, o i-Educar manda quase qualquer nome para a tela de entrada, e o `ffuf` mostrou 869 das 875 linhas na raiz. O MapOS responde 403 a qualquer nome que comece por ponto ou acabe em `.sql`, `.json` ou `.xml`, e 17 das 23 linhas mostradas nele tinham a mesma resposta de um nome inventado. Com o `-ac`, sobraram 14 linhas no i-Educar e 3 no MapOS, com todas as rotas que a lista acha ali. No MapOS, ele escondeu também o que existe e está bloqueado com o mesmo 403, como a pasta `docs/` e o `composer.json`.
- **As listas não mudaram nenhum cadastro,** nem com os nomes de ação, pedidos numa cópia descartável. Isso não prova que uma ação é inofensiva: no MapOS e no i-Educar esse usuário não podia excluir, nenhum nome levou o número de um registro, e os redirecionamentos não foram seguidos. Só navegar já pode gravar: no i-Educar, abrir uma tela criou um registro para o usuário.

O que o ensaio **não** diz:

- São três instalações novas, na configuração de fábrica ou perto dela. O i-Educar usou a do arquivo de exemplo dele, que liga o modo de depuração. O resultado num sistema em produção pode ser outro.
- Ficaram fora da conta as rotas que pedem um número ou outro parâmetro (31 no MapOS, 1.434 no SAPL e 44 no i-Educar), as que respondem a esse usuário como a um nome inventado (4, 264 e 17) e as que deram erro do servidor (nenhuma, 31 e 19).
- Das rotas que respondem, 75 no MapOS, 72 no SAPL e 14 no i-Educar têm nome de ação, que a lista filtrada não pede. Das 517 do SAPL, 141 são do painel do Django, que esse usuário não abre.
- Nas pastas, quem fez os pedidos foi um script, sem limite de velocidade. Na raiz, em 7.994 pedidos, o `ffuf` a 3 por segundo mostrou os mesmos nomes, com o mesmo código, que o script sem limite.
- No MapOS, a troca do cookie de sessão estava desligada: de fábrica, ela derruba a cada 5 minutos o cookie passado ao `ffuf`. Nas pastas, o limite da API dele, que de fábrica é de 300 pedidos por minuto, também estava desligado.
- Não foram medidos os parâmetros, a lista combinada, as extensões com `-e`, o `feroxbuster` e a busca textual do SAPL.
- O SAPL e o i-Educar serviram de referência para o vocabulário da lista de caminhos deste projeto, o que a ajuda neles.
- Os scripts do ensaio não estão no repositório, então ninguém de fora refaz a conta sem escrevê-los.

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
