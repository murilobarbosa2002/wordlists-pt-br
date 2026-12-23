# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos, parâmetros, endpoints de API e subdomínios de sistemas brasileiros, mais rotas típicas de frameworks.

> **Status: em desenvolvimento, sem release.**
> Existem listas manuais iniciais (cerca de 473 termos de 6 setores e 91 nomes de parâmetro, escritos à mão, **sem coleta**), mais as variações geradas a partir deles. `frameworks/` ainda está vazio, o benchmark não foi implementado e **não há medição** de que estas listas superem as do SecLists. A coleta nunca rodou em escala. As metas abaixo descrevem o que a `v0.1.0` pretende entregar.

## Por que existe

As listas mais usadas, como o SecLists, são quase todas em inglês. Um painel em `/painel-administrativo` ou um parâmetro `cpf` passa batido. Este projeto cobre esse buraco e mede o resultado contra as listas existentes em vez de afirmar que é melhor.

## Conteúdo

| Pasta | O que tem |
| --- | --- |
| `setores/` | Termos por setor: financeiro, saúde, educação, e-commerce, governo e infraestrutura brasileira. Fonte canônica, editada à mão |
| `conteudo/` | Diretórios, arquivos e painéis administrativos. Gerado |
| `parametros/` | Nomes de parâmetros (`cpf`, `cnpj`, `pedido_id`...). Gerado |
| `api/` | Endpoints de API. Gerado |
| `subdominios/` | Subdomínios comuns (`painel`, `hml`, `homolog`...). Gerado |
| `frameworks/` | Rotas e arquivos de Laravel, Next.js e Rails na v0.1 |

Cada lista é ordenada por relevância: termos escritos à mão primeiro, depois os coletados por frequência e por fim as variações. As versões `-top1k.txt` e `-top10k.txt` só são geradas quando a lista completa é maior que isso.

## Uso das listas

```bash
# FFUF
ffuf -w conteudo/diretorios-top1k.txt -u https://alvo.exemplo/FUZZ

# feroxbuster
feroxbuster -u https://alvo.exemplo -w conteudo/diretorios-top1k.txt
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
wlbr verificar    # ordem, duplicadas, linhas vazias, UTF-8, LF e dados pessoais
wlbr diff --seclists <pasta> --lista <arquivo>   # sobreposição com o SecLists
```

O `coletar` descarta, em memória, qualquer URL com cara de dado pessoal (CPF e CNPJ válidos, e-mail, telefone, token longo) antes de gravar, e nunca guarda URL completa nem valor de parâmetro. Veja [`docs/legal.md`](docs/legal.md). O subcomando `benchmark` ainda não está implementado.

## Resultados

Medidos por [`docs/benchmark.md`](docs/benchmark.md) contra alvos de teste, comparando com o `raft-medium-directories` do SecLists. A sobreposição com o SecLists está em [`docs/diff-seclists.md`](docs/diff-seclists.md).

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar sistemas de terceiros sem permissão é crime. Os autores não se responsabilizam pelo uso indevido. Detalhes sobre como as listas são construídas, sem dados pessoais e sem tocar em sistemas de terceiros, estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

## Licença

[MIT](LICENSE).
