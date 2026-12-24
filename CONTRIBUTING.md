# Como contribuir

Obrigado por querer ajudar. Este guia explica o que aceitamos e como enviar.

## Antes de começar

- Leia o [Código de Conduta](CODE_OF_CONDUCT.md).
- Para mudança grande (nova lista, nova stack, mudança de regra de coleta), abra uma issue antes do PR.
- Não envie dados pessoais, dados vazados, URLs completas de sistemas reais, nomes de clientes ou credenciais. PR com isso é fechado e o conteúdo é removido.

## Dados de clientes e de testes reais

Este projeto é público. Termos, rotas, domínios, IPs e qualquer detalhe que venha de um teste de invasão, de um cliente ou de um sistema real **não entram**, nem anonimizados. Só entra vocabulário genérico que tenha fonte pública (documentação de framework, código aberto com licença, ou conhecimento geral de domínio).

Quem mantém o repositório usa um hook local (`scripts/hooks/bloquear_termos.py`) que lê uma lista de nomes bloqueados em `.git/bloqueio-clientes.txt`, fora do versionamento, e recusa commits que os citem. Se você contribui em um projeto com clientes, crie esse arquivo com os nomes que não podem aparecer.

## O que aceitamos

- Termos novos para `setores/`, em português do Brasil.
- Caminhos e arquivos de frameworks, produtos e plataformas para `frameworks/` (os do Brasil em `frameworks/br/`).
- Correções nos scripts, nos testes e na documentação.
- Novos alvos de teste em `tests/alvos/`.

## Critério de entrada

**Em `frameworks/`**, entra o caminho que a instalação padrão do produto responde ou que é comum em quem o usa, com uma fonte pública: a documentação oficial ou código aberto. Cada arquivo precisa servir sozinho, então o caminho entra mesmo que o SecLists já o tenha. A sobreposição é só uma métrica: rode `wlbr diff --seclists <pasta-do-seclists> --lista frameworks/<arquivo>.txt` e cite o resultado no PR. Um arquivo novo também entra no índice (`frameworks/README.md`) e em `docs/framework-sources.md`, e um teste confere os dois.

Ficam de fora de `frameworks/`:

- caminhos que só existem numa instalação, ou que não têm prova de uso em mais de uma;
- rotas que só existem no servidor do fornecedor;
- rotas que entregam dados pessoais sem login ou que desligam algo de terceiros com uma simples visita.

Na página de fontes, cite quem faz o produto, e não quem o usa.

**Nas listas gerais**, um termo em inglês entra quando é padrão em sistemas brasileiros. Os gerais (`login`, `admin`, `dashboard`) ficam em `setores/00-core.txt`, os de um setor (`checkout`, `cashback`) no arquivo do setor, os nomes de parâmetro (`token`, `redirect`) em `sementes/parametros.txt` e os de um produto (`preference_id`, `wc-api`) em `sementes/product-params.txt`.

## Arquivos gerados

`conteudo/`, `parametros/` e `combined/directories.txt` (e, nas próximas versões, `api/` e `subdominios/`) são gerados. Não edite à mão. Edite `setores/` (ou `sementes/`) e rode os dois comandos nesta ordem, porque a combinada começa por `conteudo/diretorios.txt`:

```bash
cargo run -p wlbr -- gerar
cargo run -p wlbr -- combine
```

O CI falha se os arquivos gerados não estiverem em sincronia.

## Preparar o ambiente

Requisitos: [Rust](https://rustup.rs) (o `rust-toolchain.toml` escolhe a versão), [`just`](https://just.systems) e [`pre-commit`](https://pre-commit.com) (precisa de Python).

```bash
pre-commit install   # hooks de commit (fmt, clippy, testes), de mensagem e de push
just check           # formatação, clippy, testes e checagem das listas: o mesmo que o CI roda
just hooks           # todos os hooks do pre-commit em todos os arquivos
just auditar         # cargo-deny e cargo-audit (opcional, se instalados)
```

Os testes nunca fazem requisição real ao Wayback Machine nem ao Common Crawl: o `coletar` é testado contra um servidor simulado.

## Licenças

O que você envia para `setores/`, `sementes/`, `frameworks/`, código e documentação entra sob a [MIT](LICENSE). Não copie para essas pastas nenhuma linha de `third-party/` ou de `combined/`, nem de outra lista que não seja sua. Um termo comum, como `login`, pode existir nas duas: o que não pode é usar essas listas como fonte para tirar termos. Os arquivos de `third-party/` não são editados: uma versão nova entra inteira, com a origem, a licença e o hash atualizados. A única exceção é retirar um dado pessoal, como descrito no [SECURITY.md](SECURITY.md).

## Formato das listas

- UTF-8, quebra de linha LF, um termo por linha.
- Minúsculas, salvo nomes de parâmetro em `camelCase` e caminhos exatos de um produto, sem linhas vazias, sem duplicadas.
- Os arquivos de `setores/` entram em ordem alfabética: `00-core.txt` primeiro, depois `01-actions.txt`, `02-stack-markers.txt` e os setores. A linha `#! sem-plural` desliga o plural do arquivo inteiro, mas um termo repetido em outro arquivo sem ela ainda ganha plural. A linha `#! literal` desliga todas as variações e mantém as maiúsculas, para caminhos exatos como `_next/static`.
- Os arquivos de `frameworks/` são usados como estão: o `wlbr gerar` não os lê, e eles não têm comentários nem diretivas.
- O `00-core.txt` começa pelos termos mais usados em projetos brasileiros públicos, do mais comum para o menos. Um termo novo entra na altura que combina com o uso dele.
- As listas geradas ficam ordenadas por relevância (manuais, depois por frequência), não em ordem alfabética.
- Sem espaços nas pontas. Sem barra inicial, salvo nas listas de endpoints.

## Commits e PR

A `main` é protegida: não aceita push direto, nem de quem mantém o repositório. Toda mudança entra por pull request, e o merge só é liberado com o CI verde (`just check` em Linux e Windows, hooks, `gitleaks`, `cargo-deny`, `cargo-audit`, CodeQL e a validação dos commits). O único tipo de merge permitido é o merge commit, que preserva os commits e suas assinaturas.

```bash
git switch -c tipo/assunto-curto
# ... commits ...
git push -u origin tipo/assunto-curto
gh pr create --fill
```

- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/), em português: `feat(setores): adiciona termos de saude`.
- Um assunto por PR. Descreva o que muda e por quê.
- O PR passa quando o CI está verde: `just check` em Linux e Windows, `cargo-deny`, `cargo-audit`, hooks, `gitleaks` e CodeQL.
- Mensagem de commit: Conventional Commits, com corpo explicativo, sem `Co-Authored-By` e sem atribuição a ferramentas de IA. Os hooks e o CI recusam o que fugir disso.

## Reportar problemas

Use os modelos de issue. Falha de segurança no próprio projeto não vai em issue pública: veja o [SECURITY.md](SECURITY.md).
