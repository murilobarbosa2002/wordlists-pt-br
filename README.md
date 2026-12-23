# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos, parâmetros, endpoints de API e subdomínios de sistemas brasileiros, mais rotas típicas de frameworks.

> **Status: em desenvolvimento, sem release.**
> As listas de caminhos e de parâmetros existem e podem ser usadas. Elas foram escritas a partir de vocabulário geral, **sem coleta de sites**: a coleta nunca rodou contra o Wayback Machine e o benchmark não está implementado. O que ainda não existe está marcado como planejado na tabela abaixo.

## Por que existe

As listas mais usadas são quase todas em inglês. Para conteúdo web, o SecLists tem uma em português, a `common_pt-br.txt`, traduzida da `common.txt`, e ela não traz o vocabulário de negócio brasileiro: `cpf`, `boleto`, `pix`, `nfe`, `painel-administrativo`.

Este projeto é um **complemento** a elas. Ele traz os termos mais prováveis de um sistema brasileiro no topo da lista, o vocabulário de cada setor, as integrações nacionais (pagamento, nota fiscal, ERPs, órgãos) e nomes de parâmetro em português.

## Conteúdo

| Pasta | O que tem | Situação |
| --- | --- | --- |
| `setores/` | Fonte dos caminhos, escrita à mão: um núcleo comum a todo sistema (`00-core.txt`), financeiro, saúde, educação, e-commerce, governo, RH, ERP, infraestrutura brasileira e as ações (`01-actions.txt`) | Existe |
| `sementes/` | Fonte dos nomes de parâmetro, escrita à mão | Existe |
| `conteudo/` | A lista de caminhos, gerada: é a que se carrega no `ffuf` | Existe |
| `parametros/` | A lista de parâmetros, gerada (`cpf`, `id_cliente`, `idCliente`...) | Existe |
| `api/`, `subdominios/`, `frameworks/` | Endpoints de API, subdomínios e rotas de Laravel, Next.js e Rails | Planejado |

A lista de caminhos sai nesta ordem: o núcleo, as ações, os setores, os termos coletados por frequência (quando houver coleta) e por fim as variações geradas. A versão `-top1k.txt` traz as primeiras 1.000 linhas, para quando cada requisição conta.

## Uso das listas

```bash
# As linhas mais prováveis primeiro
ffuf -w conteudo/diretorios-top1k.txt -u https://alvo.exemplo/FUZZ

# PHP antigo: sem a extensão, nomes como conexao e cadastro não são encontrados
# (para pastas como css e includes, rode também a lista combinada, abaixo)
ffuf -w conteudo/diretorios.txt -e .php,.bak,.old,.zip,.sql -u https://alvo.exemplo/FUZZ

# Parâmetros: -ac descarta as respostas iguais às de um parâmetro inexistente
ffuf -w parametros/parametros.txt -u "https://alvo.exemplo/pagina?FUZZ=1" -ac

# feroxbuster
feroxbuster -u https://alvo.exemplo -w conteudo/diretorios-top1k.txt
```

Para usar junto com outra lista, junte as duas num arquivo, com esta na frente. Passar duas opções `-w` ao `ffuf` não soma as listas: multiplica o número de requisições.

```bash
awk '!visto[$0]++' conteudo/diretorios.txt outra-lista.txt > combinada.txt
```

No Burp Intruder, carregue o arquivo como lista de payloads simples.

## O CLI `wlbr`

As listas são geradas pelo `wlbr`, escrito em Rust. O CI testa em Linux e Windows. O macOS não é testado no CI, embora o código seja Rust puro e deva compilar lá.

```bash
cargo build --release -p wlbr      # binário em target/release/wlbr

wlbr coletar      # URLs arquivadas -> só nomes de caminho e de parâmetro (dados/brutos/)
wlbr normalizar   # regras de corte e stoplist
wlbr ranquear     # frequência por domínio e ocorrência -> ranking/ranking.tsv
wlbr gerar        # setores/ + ranking -> conteudo/ e parametros/ (top1k, top10k, completa)
wlbr verificar    # duplicadas, linhas vazias, UTF-8, LF e dados pessoais
wlbr diff --seclists <pasta> --lista <arquivo>   # sobreposição com o SecLists
```

O `coletar` descarta, em memória, qualquer URL com cara de dado pessoal (CPF e CNPJ válidos, e-mail, telefone, token longo) antes de gravar, e nunca guarda URL completa nem valor de parâmetro. Veja [`docs/legal.md`](docs/legal.md). O subcomando `benchmark` ainda não está implementado.

## Resultados

Ainda não há resultado publicado. Uma medição preliminar, que cruza a lista com rotas de projetos PHP públicos, indica que ela sozinha encontra menos que a `raft-medium-directories` inteira do SecLists, e que as duas juntas encontram mais que a `raft` sozinha. Com o mesmo número de requisições, ela fica próxima da `raft` em projetos Laravel e bem abaixo em PHP antigo, porque não traz pastas técnicas em inglês, como `css`, `js` e `includes`. Isso compara listas entre si: não prevê acerto num sistema em produção, e nenhum teste contra um alvo foi feito.

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar sistemas de terceiros sem permissão é crime. Os autores não se responsabilizam pelo uso indevido. Detalhes sobre como as listas são construídas, sem dados pessoais e sem tocar em sistemas de terceiros, estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

## Licença

[MIT](LICENSE).
