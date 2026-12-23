# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O projeto ganha o CLI `wlbr`, que coleta, filtra, ranqueia e gera as listas de palavras, com o filtro de
  dados pessoais antes de qualquer escrita em disco. O CI roda em Linux e Windows, a `main` só recebe pull requests e o
  repositório ganha a configuração do Claude Code. Ainda não há versão lançada: o benchmark não está implementado e a
  coleta nunca rodou contra o Wayback Machine de verdade.

## Adicionado

### O CLI `wlbr` coleta, filtra, ranqueia e gera as listas

Um binário em Rust com seis subcomandos que formam uma linha de montagem, cada etapa lendo e escrevendo arquivos:
`coletar` guarda os termos das URLs arquivadas em `dados/brutos/`, `normalizar` aplica as regras de corte e a stoplist,
`ranquear` conta frequência e escreve `ranking/ranking.tsv`, `gerar` monta as listas finais, `verificar` confere o
formato das listas e `diff` compara uma lista com o SecLists.

**Por quê.** As listas existentes têm quase só termos em inglês. Gerá-las por um comando torna a coleta reproduzível e
deixa o resultado conferível no CI, em vez de uma pilha de arquivos escritos à mão.

**Como funciona.** As regras de cada etapa vêm de `config/coleta.toml`, `config/dominios.toml` e `config/stoplist.txt`.
O ranking só mantém um termo que apareça em pelo menos 3 domínios e 5 vezes. `gerar --verificar` falha se as listas no
Git diferem do que seriam geradas.

**Onde está.** `crates/wlbr` (`src/main.rs` e um módulo por etapa).

**Limites.** O subcomando `benchmark` existe, mas responde que não está implementado e sai com código 2. A coleta só
fala com o Wayback Machine (o Common Crawl não está implementado) e nunca rodou contra o serviço real: só contra um
servidor simulado. `config/dominios.toml` não tem nenhum domínio, e o `coletar` recusa rodar assim.

**Testes.** Unitários, de propriedades e do CLI inteiro (veja a entrada de testes).

**Para quem usa:** o `wlbr` ainda não foi lançado. Quando for, traz `coletar`, `normalizar`, `ranquear`, `gerar`,
`verificar` e `diff`.

## Segurança

### Dado pessoal e dado de cliente não chegam ao disco nem ao Git

A coleta descarta, na memória, a URL inteira que tenha CPF ou CNPJ válidos, e-mail (também codificado), telefone
brasileiro ou token longo, e só grava nomes de caminho e de parâmetro, nunca a URL nem um valor. Um hook de commit
recusa qualquer arquivo em `dados/`, e outro recusa um commit cujo stage ou mensagem cite um nome de uma lista local de
clientes.

**Por quê.** Os termos do Internet Archive proíbem armazenar dado pessoal, e o repositório é público: um dado que
chegue a ele não se desfaz. Por isso o filtro vem antes da escrita, e não depois.

**Como funciona.** `contem_dado_pessoal` valida o dígito verificador de CPF e CNPJ. A lista de nomes de clientes fica em
`.git/bloqueio-clientes.txt`, fora do versionamento, e o hook a lê do `.git` comum a todas as worktrees: antes, numa
worktree, ele procurava no lugar errado e passava sem checar nada. Sem a lista, ele avisa e não bloqueia.

**Onde está.** `crates/wlbr/src/pii.rs`, `crates/wlbr/src/coletar.rs` e `scripts/hooks/bloquear_termos.py`.

**Limites.** O filtro é uma heurística e não reconhece o nome de uma pessoa num caminho. Os hooks são locais e dá para
contorná-los. A lista de clientes só existe na máquina de quem a criou.

**Testes.** Propriedades (todo CPF e CNPJ válido é detectado) e testes dos hooks que montam repositórios temporários,
inclusive com uma worktree.

**Para quem usa:** as listas geradas não contêm dado pessoal, e a ferramenta nunca guarda uma URL completa.

### A coleta respeita o servidor e só fala com domínios `.br`

Pagina o CDX do Wayback Machine, espera entre as requisições, espera mais ao receber `429` ou `503` (respeitando
`Retry-After`) e desiste depois de um número de tentativas, em vez de pressionar o servidor. Só aceita domínios `.br` com
letras, números, ponto e hífen, e identifica o projeto no `User-Agent` sem dado pessoal.

**Por quê.** Os termos do Internet Archive proíbem interferir nos servidores deles.

**Onde está.** `crates/wlbr/src/coletar.rs` e `config/coleta.toml` (`pausa_ms`, `max_paginas`, `max_tentativas`).

**Limites.** O cliente HTTP usa a política padrão de redirecionamento do `reqwest`, e o código não confere se o destino
continua em `.br`. A documentação da API CDX é de 2013 e não cita limite de requisições.

**Para quem usa:** a ferramenta não sobrecarrega o serviço de onde as URLs vêm.

## Build e publicação

### Um comando só, local e no CI: `just check`

O `justfile` junta formatação, `clippy` sem avisos, testes e a checagem das listas, e o CI roda exatamente esse comando
em Linux e Windows. O resultado local é o mesmo do CI.

**Limites.** O macOS não está na matriz: os runners Apple Silicon ficaram até 20 minutos na fila sem receber runner
neste repositório. O código é Rust puro e deve compilar lá, mas isso não é verificado. O repositório usa o formato de
objetos SHA-256, e o `actions/checkout` precisa estar na v7.

**Onde está.** `justfile` e `.github/workflows/ci.yml`.

### Auditoria de dependências e análise de código

`cargo-deny` (licenças, fontes e avisos de segurança) e `cargo-audit` rodam no CI, o CodeQL analisa o Rust, o gitleaks
varre o histórico, e o Dependabot abre PRs semanais para o Cargo e para as actions.

**Onde está.** `deny.toml`, `.github/workflows/` e `.github/dependabot.yml`.

### A `main` só recebe pull requests

A `main` exige pull request e sete checks verdes, vale também para o dono, só aceita merge commit e proíbe force push e
exclusão. Nenhum workflow escreve nela.

**Limites.** É uma configuração do GitHub, não um arquivo do repositório: se for desligada, nada no código a restaura.

### Hooks de commit e de mensagem

O `pre-commit` roda formatação, `clippy`, testes, `gitleaks` e os hooks do projeto em todo commit. A mensagem de commit
é recusada se não segue o commitizen, se não tem um corpo explicativo, se passa de 72 caracteres no cabeçalho ou se traz
`Co-Authored-By` ou atribuição a ferramenta de IA. O CI repete a checagem das mensagens em cada pull request.

**Onde está.** `.pre-commit-config.yaml` e `scripts/hooks/`.

**Limites.** São locais e contornáveis. O CI só pega uma mensagem fora do padrão em pull request.

## Testes

### Quatro níveis de teste, e nenhuma requisição real

Funções puras testadas ao lado do código, propriedades com `proptest` (normalização idempotente, todo CPF e CNPJ válido
detectado), o CLI inteiro com `assert_cmd` contra uma pasta temporária, e a coleta contra um servidor simulado
(`wiremock`: paginação, pausa, `429` e desistência). Os scripts dos hooks têm testes em `pytest`.

**Limites.** Nenhum teste fala com o Wayback Machine, então o comportamento real do serviço não está coberto.

## Documentação

### README, base legal e documentos de comunidade

`README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, modelos de issue e de pull request e `CODEOWNERS`.
`docs/legal.md` registra a base legal da coleta (LGPD, Common Crawl, Internet Archive) e `docs/fontes.md`, cada fonte
consultada com a data.

**Limites.** A redação vigente da LGPD ainda precisa ser conferida na versão compilada, e a consulta a um advogado
sobre as listas agregadas não foi feita.

### O `CLAUDE.md` e a configuração do Claude Code

Instruções para o Claude Code (regras de comportamento, o que ler, onde está cada coisa), regras por área, quatro skills
e um agente de revisão de privacidade, em `.claude/`.

**Onde está.** `CLAUDE.md` e `.claude/`.
