# wordlists-pt-br e wlbr

Duas coisas para descobrir páginas e parâmetros escondidos de um site, num teste de segurança autorizado:

- **Listas prontas,** com o vocabulário de sistemas brasileiros, como `boleto`, `nota-fiscal` e `id_cliente`, e os nomes em inglês que eles também usam, como `login` e `admin`. São 2.043 caminhos, 1.272 parâmetros e 263 listas por tecnologia, 79 delas de sistemas e integrações do Brasil, como TOTVS, SEI e Pix.
- **O `wlbr`,** um programa que lê as URLs e os logs que você já juntou no teste e monta a lista daquele alvo. Ele aponta também as linhas em que reconhece uma senha, uma chave privada, um token longo, um CPF, um CNPJ ou um e-mail. Uma parte passa sem aviso, como quase toda linha de log sem URL. Não usa a rede.

As duas servem para *fuzzing*: uma ferramenta como o `ffuf` pede ao site cada nome da lista, um por um, e mostra os que respondem diferente de um nome inventado.

**Use só em sistemas seus ou com autorização por escrito.** Testar o sistema de outra pessoa sem permissão pode ser crime ([aviso legal](#aviso-legal)).

A versão atual é a [0.1.0-rc.6](https://github.com/murilobarbosa2002/wordlists-pt-br/releases/tag/v0.1.0-rc.6), um pré-lançamento de 01/01/2027. As listas e o programa já podem ser usados.

<!-- só no GitHub -->
**[Leia a documentação no site](https://murilobarbosa2002.github.io/wordlists-pt-br/)**, com menu e busca, ou siga por esta página.
<!-- fim -->

## O que usar

| O que você tem | O que usar | Onde está explicado |
| --- | --- | --- |
| Só o endereço do alvo | `lists/content/directories-first-pass.txt`, de 150 nomes, e depois `lists/content/directories-top1k.txt` | [Usar as listas num teste](docs/guide/using-the-lists.md) |
| A tecnologia do alvo, como Laravel, TOTVS RM ou SEI | A lista dela, em `lists/frameworks/` | [Índice por tecnologia](lists/frameworks/README.md) |
| URLs ou logs do teste, do Burp, do `gau` ou do `katana` | O `wlbr target` | [A lista do alvo](docs/guide/target-list.md) |
| Uma página que recebe parâmetros | `lists/parameters/parameters.txt` | [Parâmetros](docs/guide/using-the-lists.md#parâmetros) |
| Uma lista qualquer, para um sistema em produção | O filtro `lists/actions.grep`, que tira nomes como `excluir` e `logout` | [Tirar os nomes de ação](docs/guide/using-the-lists.md#tirar-os-nomes-de-ação) |

## As listas prontas

São arquivos de texto deste repositório, e não vêm no pacote do `wlbr`. No Linux, no WSL ou no Git Bash:

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git

# Uma pasta para o teste, fora do clone, que é público
mkdir teste && cp -r wordlists-pt-br/lists teste/ && cd teste

# Tira da lista os nomes que executam uma ação, como excluir e logout
grep -viEf lists/actions.grep lists/content/directories-top1k.txt > sem-acoes.txt

# Primeira passada: 150 nomes, a 3 por segundo
ffuf -w lists/content/directories-first-pass.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ

# Depois, os nomes mais prováveis, na raiz
ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ

# E em cada pasta que você já viu: troque painel/ pela sua, e pule a de uma ação, como clientes/excluir/
ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/painel/FUZZ
```

O `FUZZ` marca onde entra cada nome da lista.

- **Nomes de ação:** num sistema mal feito, uma simples visita a `excluir` executa a ação. O filtro tira os que conhecemos, e não todos: leia a lista antes de rodá-la em produção.
- **Arquivos com segredo:** as listas pedem também endereços como `.env`, `actuator/env` e `dump.sql`. Se um deles responder, pare na primeira evidência, não guarde a resposta e avise o responsável pelo sistema.
- **Listas por tecnologia:** algumas têm rotas que pesam no servidor, como `actuator/heapdump`, e mais rotas que devolvem segredo, e o filtro não as tira. Leia antes os [cuidados](lists/frameworks/README.md#cuidados).

**O passo a passo está em [usar as listas num teste](docs/guide/using-the-lists.md):** que lista escolher e quanto tempo cada uma leva, o teste com login, o site que responde igual a tudo, uma API, os parâmetros, o `feroxbuster` e o Burp.

## O `wlbr`

Ele vem pronto para Windows e Linux de 64 bits (x86_64): veja [como instalar](docs/guide/install.md). A lista que ele monta serve para procurar, em outras pastas, os nomes que o alvo já usa: quem tem `/painel/pedidos.php` pode ter também `/api/v1/pedidos`.

Na pasta do teste, fora do clone deste repositório, crie a pasta `recon` e grave nela as URLs que você juntou, aqui em `recon/urls.txt`:

```text
https://loja.exemplo/painel/nota-fiscal/emitir?id_cliente=10
https://loja.exemplo/painel/pedidos.php?situacao=aberto
https://loja.exemplo/api/v1/boletos?cpf=529.982.247-25
https://loja.exemplo/entrar?usuario=ana&senha=Abc123
```

Depois rode o comando. Ele lê tudo o que está em `recon`, e o `--host` deixa de fora os nomes de outros sites:

```bash
wlbr target --urls recon --host loja.exemplo --output alvo.txt
```

Saem duas listas, com os nomes que aparecem em mais páginas na frente e as variações no fim, como `nota_fiscal` e `paineis`. Os nomes `cpf` e `senha` entram, porque são parâmetros do site. Os valores deles, `529.982.247-25` e `Abc123`, não:

| Arquivo | O que sai |
| --- | --- |
| `alvo.txt`, os caminhos | `painel`, `api`, `boletos`, `emitir`, `entrar`, `nota-fiscal`, `pedidos.php`, `v1`, `paineis`, `nota_fiscal`, `notafiscal`, `pedidos` |
| `alvo-parameters.txt`, os parâmetros | `cpf`, `id_cliente`, `senha`, `situacao`, `usuario`, `idCliente`, `idcliente` |

E, na tela, o arquivo e o número de cada linha com uma senha ou um CPF:

```text
1 linhas com senha:
  recon/urls.txt: 4
1 linhas com CPF ou CNPJ:
  recon/urls.txt: 3
```

Ele lê também o histórico do Burp em XML, o arquivo que o `ffuf` grava com o `-o` (a tela dele, só com o `-v`), a saída do `katana`, do `httpx` e do `gobuster`, rotas que o `nmap` acha, uma coleção do Postman e logs. Veja [o que ele lê](docs/guide/target-list.md#o-que-ele-lê) e [o que não lê](docs/guide/target-list.md#o-que-ele-não-lê).

**Leia a lista antes de rodá-la ou de entregá-la a alguém:** ela pode ter uma senha, o nome de uma pessoa ou uma ação do alvo, como o `emitir` deste exemplo. Depois, tire os nomes de ação, com o filtro da pasta `lists`, que você copiou em [as listas prontas](#as-listas-prontas), e rode o que sobrou:

```bash
grep -viEf lists/actions.grep alvo.txt > alvo-sem-acoes.txt
ffuf -w alvo-sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://loja.exemplo/FUZZ
```

Os cuidados, a lista de parâmetros e o que ainda pode passar estão em [a lista do alvo](docs/guide/target-list.md).

## O que o projeto não faz

- **Não visita o alvo.** O `wlbr` não usa a rede: as URLs vêm do Burp, do `gau` ou de outra ferramenta ([a decisão](docs/adr/0018-wlbr-does-not-collect-sites.md)). Quem faz os pedidos é o `ffuf`, o `feroxbuster` ou o Burp.
- **Não traz listas de senhas nem de usuários.** Os nomes são de caminhos e de parâmetros.
- **Não substitui o SecLists nem o `raft`.** As listas daqui se somam a eles ([a decisão](docs/adr/0013-own-lists-complement-raft-and-seclists-under-separate-licenses.md)).
- **Não é um buscador de segredos.** O `wlbr` aponta as senhas e os documentos que reconhece, e outros [passam sem aviso](docs/guide/target-list.md#o-que-ele-não-aponta).
- **Não manda nada do seu teste para cá.** O `wlbr` recusa gravar dentro deste repositório, e nenhum dado de alvo entra nas listas ([a decisão](docs/adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).
- **Não tem pacote para macOS nem para ARM.** O CI não testa nenhum dos dois: lá, [compile](docs/guide/install.md#compilar).

## O que vem

Nada daqui existe ainda. São issues abertas, sem data nem ordem, e cada uma pode mudar ou ser recusada.

- **O `wlbr` passa a ler** uma especificação OpenAPI ou Swagger ([#198](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/198)), as rotas do JavaScript ([#130](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/130)) e os campos do corpo das requisições do HAR e do `katana` ([#199](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/199)).
- **O `wlbr` passa a dizer** que nomes da lista parecem uma ação, como `excluir` ([#242](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/242)), e a montar nomes com o final trocado por outro que se repete no alvo ([#259](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/259)).
- **Listas novas:** a de subdomínios, com os ambientes brasileiros ([#201](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/201)), e os nomes de rota comuns que faltam ([#200](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/200)).
- **Os consertos à espera** estão nas [issues com a etiqueta `fix`](https://github.com/murilobarbosa2002/wordlists-pt-br/issues?q=is%3Aissue%20state%3Aopen%20label%3Afix). Os limites do `wlbr` que não têm conserto marcado estão na [página dele](docs/guide/target-list.md#o-que-pode-passar).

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

Em dezembro de 2026, parte das listas rodou com login em três sistemas brasileiros de código aberto, instalados na própria máquina, sem internet e com dados inventados. A tabela traz as rotas achadas com 875 linhas de cada lista: a `-top1k`, sem os nomes de ação, e o começo do `raft`.

| Sistema | Rotas que respondem | `-top1k`, só na raiz | `-top1k`, na raiz e nas pastas já vistas | `raft`, na raiz e nas mesmas pastas |
| --- | --- | --- | --- | --- |
| MapOS | 254 | 1 | 38 | 12 |
| SAPL | 517 | 11 | 26 | 4 |
| i-Educar | 394 | 5 | 25 | 18 |

- **A raiz mostra pouco:** rode a lista também [nas pastas que você já viu](docs/guide/using-the-lists.md#em-cada-pasta-já-vista).
- **A lista do alvo complementa a geral.** Ela achou mais rotas novas que a geral no SAPL, quase o mesmo no MapOS e menos no i-Educar ([quando ela rende](docs/guide/target-list.md#quanto-ela-acha)).
- **O SAPL e o i-Educar serviram de referência** para o vocabulário da lista de caminhos, o que a ajuda neles.
- **Nem toda lista foi medida assim.** Ficaram de fora a de caminhos completa, a de parâmetros, a combinada e 260 das 263 por tecnologia.
- **São três instalações novas.** O resultado num sistema em produção pode ser outro.

O que contou como rota achada, os outros números e o que não foi medido estão em [quanto as listas acham](docs/guide/using-the-lists.md#quanto-as-listas-acham).

## O que há em cada pasta

Para usar num teste, abra `lists/`. O que está em `vocabulary/` é a fonte escrita à mão, e não serve para carregar no `ffuf`.

| Pasta | O que tem |
| --- | --- |
| `lists/content/` | Os caminhos: a lista completa, a `-top1k.txt`, com as primeiras 1.000 linhas, e a `-first-pass.txt`, de 150 |
| `lists/parameters/` | Os parâmetros (`cpf`, `id_cliente`, `idCliente`...): a lista completa e a `-top1k.txt` |
| [`lists/frameworks/`](lists/frameworks/README.md) | Uma lista por tecnologia (`laravel.txt`, `wordpress.txt`...), com as do Brasil em `br/` (`totvs-rm.txt`, `sei.txt`, `pix-api.txt`...) |
| [`lists/combined/`](lists/combined/README.md) | A lista de caminhos deste projeto, o [`raft`](third-party/raft/README.md), quase todo em inglês, e a [lista em português do SecLists](third-party/seclists/README.md) num arquivo só, sem repetições. **GPL-3.0 ou posterior** |
| `vocabulary/` | A fonte dos caminhos e dos parâmetros: os nomes comuns a todo sistema, as ações, os que revelam a tecnologia e os de cada setor, como financeiro, saúde, educação e governo ([como as listas são geradas](docs/contributing/lists.md)) |
| `third-party/` | O `raft` e a do SecLists, sem alteração, cada um com a sua licença |
| `crates/` | O código do `wlbr` e o do `wlbr-lists`, o programa interno que [gera e confere as listas](docs/contributing/lists.md#os-comandos) |

- **A ordem dos caminhos:** os nomes comuns a todo sistema, já com as ações mais usadas, as outras ações, os que revelam a tecnologia do alvo, os dos setores e por fim as variações geradas.
- **Por que mais uma lista:** as mais usadas são quase todas em inglês. A do SecLists em português, a `common_pt-br.txt`, é a tradução da `common.txt` e não traz o vocabulário de negócio brasileiro, como `boleto`, `pix` e `nfe`.
- **De onde vêm os nomes:** de vocabulário geral, documentação oficial e código público, **sem coleta de sites**. As de `third-party/`, que entram na combinada, foram feitas por outros projetos, e o `raft` saiu de arquivos `robots.txt` de sites.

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
