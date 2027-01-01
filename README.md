# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos e parâmetros de sistemas brasileiros, mais 263 listas por tecnologia, com os caminhos típicos de frameworks, produtos e plataformas.

> **Status: em desenvolvimento.** A versão atual é a [0.1.0-rc.5](https://github.com/murilobarbosa2002/wordlists-pt-br/releases/tag/v0.1.0-rc.5), um pré-lançamento de 01/01/2027.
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
| `lists/subdomains/` | Subdomínios ([#201](https://github.com/murilobarbosa2002/wordlists-pt-br/issues/201)) | Planejado |

A lista de caminhos sai nesta ordem: o núcleo, as ações, os caminhos que revelam a tecnologia, os setores e por fim as variações geradas. A versão `-top1k.txt` traz as primeiras 1.000 linhas, para quando cada requisição conta.

A `directories-first-pass.txt` é outra seleção, para a primeira passada em cada site: os nomes mais usados do núcleo e todos os que revelam a tecnologia do alvo, como `.git/HEAD`, `wp-login.php` e `swagger.json`. Os que costumam executar uma ação numa visita, como `logout` e `excluir`, ficam de fora. Dos nomes de formulário, `edit`, `new`, `register` e `cadastro` ficam nela, e `create`, `editar`, `cadastrar` e `novo` saem: eles estão na `-top1k.txt`. A 3 requisições por segundo, leva menos de um minuto. A ordem dela não foi medida.

## Uso das listas

As listas são arquivos de texto deste repositório, e não vêm no pacote do `wlbr`. No Linux, no WSL ou no Git Bash:

```bash
git clone https://github.com/murilobarbosa2002/wordlists-pt-br.git

# Uma pasta para o teste, fora do clone, que é público
mkdir teste && cp -r wordlists-pt-br/lists teste/ && cd teste

# Tira da lista os nomes que executam uma ação, como excluir e logout
grep -viEf lists/actions.grep lists/content/directories-top1k.txt > sem-acoes.txt

# Primeira passada: 150 nomes, a 3 por segundo
ffuf -w lists/content/directories-first-pass.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ

# Depois, os nomes mais prováveis, na raiz e em cada pasta que você já viu, menos a de uma ação, como clientes/excluir/
ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/FUZZ
ffuf -w sem-acoes.txt -rate 3 -ac -sa -mc all -fc 404 -u https://alvo.exemplo/index.php/FUZZ
```

- **Nomes de ação:** num sistema mal feito, uma simples visita a `excluir` ou `logout` executa a ação. O filtro tira os que conhecemos, e não todos: leia a lista antes de rodá-la em produção.
- **Arquivos com segredo:** as listas pedem também arquivos como `.env` e `dump.sql`. Se um deles responder, pare na primeira evidência, não guarde a resposta e avise o responsável pelo sistema.

**O passo a passo está em [usar as listas num teste](docs/guide/using-the-lists.md):** que lista escolher e quanto tempo cada uma leva, o teste com login, o site que responde igual a tudo, uma API, os parâmetros, o `feroxbuster` e o Burp.

### Uma lista sob medida para o alvo

O `wlbr target` monta uma lista com o vocabulário do próprio alvo, a partir das URLs que você já tem do teste, como as do Burp, do `gau` ou do `katana`. Ele não usa a rede.

```bash
# Na pasta do teste, fora deste repositório: lê tudo o que está em recon/ e só aproveita o site do alvo
wlbr target --urls recon --host alvo.exemplo --max 500 --output alvo.txt
```

Leia a lista antes de rodá-la ou de entregá-la a alguém: ela pode ter uma senha, o nome de uma pessoa ou uma ação do alvo, como `excluir`. Os cuidados, o filtro das ações, o que ele aponta e o que ainda pode passar estão em [a lista do alvo](docs/guide/target-list.md).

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

Ensaio de 31 de dezembro de 2026 com três sistemas brasileiros de código aberto, instalados na própria máquina, sem internet e com dados inventados: MapOS 6.0.0, SAPL 3.1.165 e i-Educar 2.11.0. A tabela traz as rotas achadas com login e 875 linhas de cada lista: a `-top1k`, sem os nomes de ação, e o começo do `raft`.

| Sistema | Rotas que respondem | `-top1k`, só na raiz | `-top1k`, na raiz e nas pastas já vistas | `raft`, na raiz e nas mesmas pastas |
| --- | --- | --- | --- | --- |
| MapOS | 254 | 1 | 38, com 9 pastas | 12 |
| SAPL | 517 | 11 | 26, com 41 pastas | 4 |
| i-Educar | 394 | 5 | 25, com 11 pastas | 18 |

- **A raiz mostra pouco:** rode a lista também [nas pastas que você já viu](docs/guide/using-the-lists.md#em-cada-pasta-já-vista).
- **Sem login, nas mesmas pastas,** a `-top1k` achou as mesmas rotas no MapOS e no SAPL, e só 3 no i-Educar. Mas quem não tem conta conhece menos pastas: no MapOS, seriam 16 rotas, e não 38.
- **A lista do alvo,** com o mesmo número de linhas da `-top1k`, achou mais rotas novas no SAPL, quase o mesmo no MapOS e menos no i-Educar.
- **São três instalações novas.** O resultado num sistema em produção pode ser outro.

O que contou como rota achada, os outros números e o que não foi medido estão em [quanto as listas acham](docs/guide/using-the-lists.md#quanto-as-listas-acham).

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
