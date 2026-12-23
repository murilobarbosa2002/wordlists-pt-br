# wordlists-pt-br

Wordlists em português do Brasil para fuzzing de aplicações web: diretórios, arquivos, parâmetros, endpoints de API e subdomínios de sistemas brasileiros, mais rotas típicas de frameworks.

> **Status:** em desenvolvimento, ainda sem release. Os números e as tabelas abaixo serão preenchidos na `v0.1.0`.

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

Cada lista tem versões `-top1k.txt`, `-top10k.txt` e a completa, ordenadas da mais para a menos frequente.

## Uso

```bash
# FFUF
ffuf -w conteudo/diretorios-top1k.txt -u https://alvo.exemplo/FUZZ

# feroxbuster
feroxbuster -u https://alvo.exemplo -w conteudo/diretorios-top1k.txt
```

No Burp Intruder, carregue o arquivo como lista de payloads simples.

## Resultados

Medidos por [`docs/benchmark.md`](docs/benchmark.md) contra alvos de teste, comparando com o `raft-medium-directories` do SecLists. A sobreposição com o SecLists está em [`docs/diff-seclists.md`](docs/diff-seclists.md).

## Aviso legal

Use apenas em sistemas seus ou com autorização por escrito de quem os administra. Testar sistemas de terceiros sem permissão é crime. Os autores não se responsabilizam pelo uso indevido. Detalhes sobre como as listas são construídas, sem dados pessoais e sem tocar em sistemas de terceiros, estão em [`docs/legal.md`](docs/legal.md).

## Contribuir

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança no próprio projeto: [SECURITY.md](SECURITY.md).

## Licença

[MIT](LICENSE).
