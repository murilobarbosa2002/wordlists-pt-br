# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos, parâmetros, endpoints de API e subdomínios de sistemas brasileiros, mais os caminhos típicos de mais de 250 frameworks, produtos e plataformas.

> **Status: em desenvolvimento, sem release.**
> As listas de caminhos e de parâmetros existem e podem ser usadas. As deste projeto (`content/`, `parameters/` e `frameworks/`) foram escritas a partir de vocabulário geral, documentação oficial e código público, **sem coleta de sites**: a coleta nunca rodou contra o Wayback Machine e o benchmark não está implementado. As de `third-party/`, que também entram na lista combinada, foram feitas por outros projetos, e o `raft` foi extraído de arquivos `robots.txt` de sites. O que ainda não existe está marcado como planejado na tabela abaixo.

## Por que existe

As listas mais usadas são quase todas em inglês. Para conteúdo web, o SecLists tem uma em português, a `common_pt-br.txt`, traduzida da `common.txt`, e ela não traz o vocabulário de negócio brasileiro: `cpf`, `boleto`, `pix`, `nfe`, `painel-administrativo`.

Este projeto é um **complemento** a elas. Ele traz os termos mais prováveis de um sistema brasileiro no topo da lista, em português e em inglês, o vocabulário de cada setor, as integrações nacionais (pagamento, nota fiscal, ERPs, órgãos), nomes de parâmetro e uma lista por tecnologia, inclusive dos sistemas mais usados no Brasil.

## Conteúdo

| Pasta | O que tem | Situação |
| --- | --- | --- |
| `sectors/` | Fonte dos caminhos, escrita à mão: um núcleo comum a todo sistema, ordenado por uso (`00-core.txt`), caminhos que revelam a tecnologia do alvo (`02-stack-markers.txt`), financeiro, saúde, educação, e-commerce, governo, RH, ERP, infraestrutura brasileira e as ações (`01-actions.txt`) | Existe |
| `seeds/` | Fonte dos nomes de parâmetro, escrita à mão: os comuns e os de produtos e integrações | Existe |
| [`frameworks/`](frameworks/README.md) | Uma lista por tecnologia (`laravel.txt`, `spring-boot.txt`, `wordpress.txt`...), com os sistemas e as integrações do Brasil em `frameworks/br/` (`totvs-rm.txt`, `sei.txt`, `pix-api.txt`...) | Existe |
| `content/` | A lista de caminhos deste projeto, gerada: a completa e a `-top1k.txt` | Existe |
| `parameters/` | A lista de parâmetros, gerada (`cpf`, `id_cliente`, `idCliente`...): a completa e a `-top1k.txt` | Existe |
| `combined/` | A lista deste projeto, o [`raft`](third-party/raft/README.md) (lista geral de nomes de diretório, quase toda em inglês) e a [lista em português do SecLists](third-party/seclists/README.md) num arquivo só, sem repetições. **GPL-3.0 ou posterior** | Existe |
| `third-party/` | As duas listas de terceiros, sem alteração, cada uma com a sua licença | Existe |
| `api/`, `subdomains/` | Endpoints de API e subdomínios | Planejado |

A lista de caminhos sai nesta ordem: o núcleo, as ações, os caminhos que revelam a tecnologia, os setores, os termos coletados por frequência (quando houver coleta) e por fim as variações geradas. A versão `-top1k.txt` traz as primeiras 1.000 linhas, para quando cada requisição conta.

## Uso das listas

```bash
# As linhas mais prováveis primeiro
ffuf -w content/directories-top1k.txt -u https://alvo.exemplo/FUZZ

# PHP antigo: sem a extensão, nomes como conexao e cadastro não são encontrados
# (para pastas como css e includes, rode a lista combinada, abaixo)
ffuf -w content/directories.txt -e .php,.bak,.old,.zip,.sql -u https://alvo.exemplo/FUZZ

# Parâmetros: -ac descarta as respostas iguais às de um parâmetro inexistente
ffuf -w parameters/parameters.txt -u "https://alvo.exemplo/pagina?FUZZ=1" -ac

# Tecnologia conhecida: a lista dela
ffuf -w frameworks/laravel.txt -u https://alvo.exemplo/FUZZ

# feroxbuster
feroxbuster -u https://alvo.exemplo -w content/directories-top1k.txt
```

As listas têm nomes de ação, como `excluir`, `delete`, `reset` e `logout-all`. Num sistema mal feito, uma simples visita pode executar a ação ou encerrar a sua sessão. Em produção, tire esses nomes antes de rodar, ou combine o uso deles com o responsável pelo sistema. As listas de `frameworks/` pedem mais cuidado ainda: leia os [avisos delas](frameworks/README.md#cuidados) antes.

Para cobertura máxima, use a lista combinada. Ela começa por esta lista e continua com o `raft` e com a do SecLists. São cerca de 32.900 linhas, contra cerca de 2.000 da lista deste projeto, então ela faz cerca de 16 vezes mais requisições. Ela não inclui os arquivos de `frameworks/`:

```bash
ffuf -w combined/directories.txt -u https://alvo.exemplo/FUZZ
```

Para usar com outra lista sua, junte as duas num arquivo só, com esta na frente. Passar duas opções `-w` ao `ffuf` não soma as listas: multiplica o número de requisições.

```bash
awk '!visto[$0]++' content/directories.txt minha-lista.txt > juntas.txt
```

No Burp Intruder, carregue o arquivo como lista de payloads simples.

### Uma lista sob medida para o alvo

O `wlbr target` monta uma lista com o vocabulário do próprio alvo, a partir das URLs que você já tem do teste (do Burp, com "Copy URLs", do `katana` ou do `gau`), uma por linha. Ele não usa a rede e aceita qualquer domínio. Ainda não há binário pronto: instale com `cargo install --locked --path crates/wlbr`, na pasta deste repositório.

```bash
# Na pasta do teste, fora deste repositório
wlbr target --urls urls.txt --output alvo.txt

ffuf -w alvo.txt -u https://alvo.exemplo/FUZZ
ffuf -w alvo-parameters.txt -u "https://alvo.exemplo/pagina?FUZZ=1" -ac

# As URLs também podem vir direto de outro comando
gau alvo.exemplo | wlbr target --output alvo-2.txt
```

- **A ordem:** primeiro os nomes que aparecem em mais páginas do alvo, como estão lá. Depois as variações: plural em português, hífen e sublinhado, minúsculas, sem acento e, nas páginas como `login.php`, sem a extensão. Um parâmetro como `id_cliente` ganha `idCliente` e `idcliente`, sem plural.
- **O que sai:** números de identificação, datas, hashes, imagens, áudio, vídeo, fontes, folhas de estilo e nomes com espaço, com símbolos como `!` ou com mais de cinco palavras. Um CPF, um e-mail ou um token longo no meio da URL sai sozinho, e o resto dela é aproveitado.
- **O que pode passar:** o nome de uma pessoa, como `/maria-silva`, um número de até três dígitos ou com cara de ano, e um token sem 32 caracteres seguidos. Leia a lista antes de entregá-la a alguém.
- **Dado pessoal na URL:** o comando diz em que linhas do seu arquivo há documento, e-mail, conta ou senha (as 100 primeiras) e, à parte, token longo ou telefone (as 10 primeiras). Confira-as, porque isso pode ser um achado do teste.
- **Outros sites:** o histórico do Burp traz URLs de terceiros, e os nomes delas também entram. Filtre o arquivo pelo domínio do alvo antes.
- **Onde grava:** só em arquivos novos, e nunca dentro deste repositório, que é público. A lista tem nomes do alvo: guarde-a com os dados do teste.

O cuidado com `excluir`, `delete` e `logout` vale ainda mais aqui, porque são ações que existem no alvo. Para continuar com a lista geral, junte as duas como acima, com a do alvo na frente. O ganho sobre a lista geral ainda não foi medido.

## O CLI `wlbr`

Para usar as listas prontas, você não precisa do `wlbr`. Ele serve para montar a [lista do alvo](#uma-lista-sob-medida-para-o-alvo) e para gerar e conferir as listas deste repositório. É escrito em Rust, e o CI testa em Linux e Windows. O macOS não é testado no CI, embora o código seja Rust puro e deva compilar lá.

```bash
cargo build --release -p wlbr      # binário em target/release/wlbr
```

Os outros comandos só interessam a quem mantém as listas, e rodam na pasta do repositório:

```bash
wlbr collect      # URLs arquivadas -> só nomes de caminho e de parâmetro (data/raw/)
wlbr normalize    # regras de corte e stoplist
wlbr rank         # frequência por domínio e ocorrência -> ranking/ranking.tsv
wlbr generate     # sectors/ e seeds/ + ranking -> content/ e parameters/ (completa e top1k)
wlbr verify       # duplicadas, linhas vazias, UTF-8, LF e dados pessoais
wlbr combine      # content/ + raft + SecLists -> combined/directories.txt (GPL-3.0 ou posterior)
wlbr diff --seclists <pasta> --list <arquivo>   # sobreposição com o SecLists
```

As regras da coleta estão em [`docs/legal.md`](docs/legal.md). O subcomando `benchmark` ainda não está implementado.

## Resultados

Medição de dezembro de 2026, com as rotas de 1.089 projetos brasileiros públicos no GitHub, em PHP, JavaScript, C#, Python, Java, Go e Ruby. Metade deles serviu para escolher e ordenar os termos. Os números abaixo vêm da outra metade, 545 projetos que não participaram da escolha: quanto das rotas de cada projeto a lista contém, em média.

| Primeiras linhas | Esta lista | `raft-medium-directories` |
| --- | --- | --- |
| 100 | 37,7% | 13,9% |
| 500 | 55,7% | 24,9% |
| 1.000 | 60,2% | 30,4% |
| Lista inteira | 62,7% (2.043 linhas) | 57,7% (29.999 linhas) |
| As três listas juntas (`combined/`) | 73,2% (32.931 linhas) | |

O que esses números **não** dizem:

- Eles comparam listas entre si. Não preveem quantos caminhos serão achados num sistema em produção, e nenhum teste contra um alvo foi feito.
- Muitos dos projetos são pequenos, e a busca por tema (agendamento, clínica, condomínio) favorece o vocabulário desses temas.
- PHP sem framework continua sendo o caso mais difícil: os nomes de arquivo são compostos e quase únicos, como `cadastrar_produto.php`.
- Os arquivos de `frameworks/` não entram na conta: a medição usa as rotas que cada projeto escreve, e não as do produto que ele instala.

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar sistemas de terceiros sem permissão é crime. Os autores não se responsabilizam pelo uso indevido. Detalhes sobre como as listas deste projeto são construídas, sem dados pessoais e sem tocar em sistemas de terceiros, e sobre as listas de terceiros, estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

## Licença

O repositório tem arquivos com licenças diferentes, e cada um mantém a sua:

| O quê | Licença |
| --- | --- |
| O código, a documentação e as listas deste projeto (`sectors/`, `seeds/`, `content/`, `parameters/`, `frameworks/`) | [MIT](LICENSE) |
| `third-party/raft/raft-medium-directories.txt` | [GPL-3.0 ou posterior](third-party/raft/COPYING) |
| `third-party/seclists/common_pt-br.txt` | [MIT, do SecLists](third-party/seclists/LICENSE) |
| `combined/directories.txt` | [GPL-3.0 ou posterior](LICENSES/GPL-3.0-or-later.txt), porque inclui o `raft` |

Rodar qualquer uma delas num teste autorizado não traz obrigação de licença. Quem **redistribui** a combinada ou o `raft` (publica num repositório, inclui numa ferramenta ou imagem Docker, entrega o arquivo a alguém) precisa manter a GPL e os avisos descritos em [`combined/README.md`](combined/README.md) e [`third-party/raft/README.md`](third-party/raft/README.md). Para ficar só na MIT deste projeto, use os arquivos de `content/`, `parameters/` e `frameworks/`; ao redistribuí-los, inclua o [`LICENSE`](LICENSE). O `REUSE.toml` declara a licença de cada arquivo num formato que ferramentas leem.
