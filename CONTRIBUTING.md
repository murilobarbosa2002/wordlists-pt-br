# Como contribuir

Obrigado por querer ajudar. Este guia explica o que aceitamos e como enviar.

## Antes de começar

- Leia o [Código de Conduta](CODE_OF_CONDUCT.md).
- Toda mudança começa numa issue, com o motivo dela, menos uma falha de segurança, que começa num relatório privado ([SECURITY.md](SECURITY.md)). Espere a resposta antes de fazer uma mudança grande (nova lista, nova stack, comando novo).
- Não envie dados pessoais, dados vazados, URLs completas de sistemas reais, nomes de clientes ou credenciais. PR com isso é fechado. O que já foi enviado pode continuar visível no GitHub, mesmo depois de apagado.

## Dados de clientes e de testes reais

Este projeto é público. Termos, rotas, domínios, IPs e qualquer detalhe que venha de um teste de invasão, de um cliente ou de um sistema real **não entram**, nem anonimizados. Só entra vocabulário genérico que tenha fonte pública (documentação de framework, código aberto ou conhecimento geral de domínio). De código aberto saem só nomes de rota e de parâmetro, e nada é copiado de um repositório sem licença.

Quem mantém o repositório usa um hook local (`scripts/hooks/block_client_terms.py`) que lê uma lista de nomes bloqueados em `.git/blocked-clients.txt`, fora do versionamento, e recusa commits que os citem. Se você contribui em um projeto com clientes, crie esse arquivo com os nomes que não podem aparecer: veja [privacidade](docs/contributing/privacy.md).

## O que aceitamos

- Termos novos para `vocabulary/sectors/` e nomes de parâmetro para `vocabulary/seeds/`, em português do Brasil ou no inglês que é padrão em sistemas brasileiros.
- Caminhos e arquivos de frameworks, produtos e plataformas para `lists/frameworks/` (os do Brasil em `lists/frameworks/br/`).
- Correções nos scripts, nos testes e na documentação. Para os textos, siga a página de [escrita](docs/contributing/writing.md).

Toda mudança conserta, no mesmo pull request, as páginas que deixou erradas: veja [documentação em dia](docs/contributing/documentation-upkeep.md).

## Regras das listas

As regras completas (onde cada termo entra, formato, diretivas, fontes e licenças) estão em [docs/contributing/lists.md](docs/contributing/lists.md). Leia essa página antes de mexer numa lista. O essencial:

- **Edite só o que é escrito à mão:** `vocabulary/sectors/`, `vocabulary/seeds/`, `lists/frameworks/` e, para um nome que executa uma ação, `lists/actions.grep`. O que está em `lists/content/`, `lists/parameters/` e `lists/combined/directories.txt` é gerado. Depois de mudar `vocabulary/sectors/` ou `vocabulary/seeds/`, rode `cargo run -p wlbr-lists -- generate` e em seguida `cargo run -p wlbr-lists -- combine`. O CI falha se os arquivos gerados não estiverem em sincronia.
- **Todo termo é genérico,** de fonte pública ou de conhecimento geral. Não copie nada de outra lista pronta, nem das que estão em `third-party/` e `lists/combined/`.
- **Em `lists/frameworks/`** entra o caminho exato do produto, com fonte pública, mesmo que o SecLists já o tenha. Um arquivo novo entra também em `lists/frameworks/README.md` e em `docs/framework-sources.md`.
- **Formato:** UTF-8, quebra de linha LF, um termo por linha, sem linha vazia nem duplicada. O termo não tem acento, espaço, barra no começo ou no fim, nem `://`. `cargo run -p wlbr-lists -- verify` confere.

## Preparar o ambiente

Requisitos: Git 2.36 ou mais novo, [Rust](https://rustup.rs) (o `rust-toolchain.toml` escolhe o canal estável) e um linker de C, [`just`](https://just.systems), Python 3.12 ou mais novo, [`pre-commit`](https://pre-commit.com) e [`gh`](https://cli.github.com). O passo a passo está em [montar a máquina](docs/contributing/setup.md), e as convenções de código, por área, em [docs/contributing](docs/contributing/README.md).

```bash
pre-commit install   # hooks de commit (fmt, clippy, testes), de mensagem e de push
just check           # formatação, clippy, testes, listas e changelog: o que o job quality do CI roda
just hooks           # hooks da etapa de commit: textos, testes dos scripts e o resto do job hooks
just site            # se mudou uma página: monta o site e acusa link quebrado (pede as dependências do site)
just audit           # cargo-deny e cargo-audit (opcional, se instalados)
```

Nem o `wlbr` nem o `wlbr-lists` usam a rede, e os testes também não.

## Licença do que você envia

O que você envia (código, documentação, `vocabulary/sectors/`, `vocabulary/seeds/` e `lists/frameworks/`) entra sob a [MIT](LICENSE). Os arquivos de `third-party/` não são editados. As regras para listas de terceiros estão em [docs/contributing/lists.md](docs/contributing/lists.md#licenças).

## Commits e PR

A `main` é protegida: não aceita push direto, nem de quem mantém o repositório. Toda mudança entra por pull request, e o merge só é liberado com as conversas da revisão resolvidas e o CI verde (`just check` em Linux e Windows, hooks, a montagem do site, que falha com um link quebrado, `gitleaks`, `cargo-deny`, `cargo-audit`, CodeQL e a validação dos commits e do PR). O único tipo de merge permitido é o merge commit, que preserva os commits e suas assinaturas.

Cada issue tem a sua branch, numa pasta própria e a partir da `main` atualizada ([uma worktree por issue](docs/contributing/setup.md#uma-worktree-por-issue)). **Sem permissão de escrita aqui,** trabalhe num fork: o caminho muda um pouco e está em [a partir de um fork](docs/contributing/setup.md#a-partir-de-um-fork).

```bash
git fetch origin
# N é o número da issue: fix/42-plural-errado
git worktree add --no-track -b tipo/N-descricao ../wordlists-pt-br-N origin/main
cd ../wordlists-pt-br-N
# ... mudança, documentação em dia, entrada em docs/releases/unreleased.md, just check, just hooks, just site e commits ...
git push -u origin tipo/N-descricao
gh pr create                          # o texto começa por "Closes #N"
```

- **Registre a mudança** em `docs/releases/unreleased.md` e rode `just changelog-index` ([como](docs/releases/README.md#registrar-uma-mudança)). Um bug corrigido entra também em [`docs/bugs`](docs/bugs/README.md). O CI acusa um índice velho, mas não uma entrada que falta.
- **Um PR de listas espera o ok de quem mantém,** mesmo com o CI verde ([listas](docs/contributing/lists.md#revisão)).
- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/), em português: `feat(listas): adiciona termos de saúde`. As regras estão em [commits](docs/contributing/commits.md).
- Uma issue e um assunto por PR. O título segue o mesmo padrão, e o texto começa por `Closes #N` e diz o que muda e por quê. O passo a passo e as exceções estão em [issues, branches e pull requests](docs/contributing/issues-branches-and-pull-requests.md).
- Se o PR vem de um fork, o nome da branch fora do padrão é só um aviso.
- O porquê das regras do projeto está nos [ADRs](docs/adr/README.md).
- Mensagem de commit: cabeçalho de até 72 caracteres, corpo explicativo de pelo menos 100, sem `Co-Authored-By` e sem atribuição a ferramentas de IA. Os hooks e o CI conferem os tamanhos, o `Co-Authored-By` e as marcas do Claude. Qualquer outra atribuição, só quem revisa vê.

## Reportar problemas e propor mudanças

Há um modelo de issue para cada caso: reportar um problema, sugerir termos e propor uma mudança. Falha de segurança no próprio projeto não vai em issue pública: veja o [SECURITY.md](SECURITY.md).
