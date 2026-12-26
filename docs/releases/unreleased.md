# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O projeto ganha as primeiras listas em português do Brasil (caminhos e parâmetros ordenados por uso, uma
  lista por tecnologia e uma combinada com o `raft` e o SecLists) e o CLI `wlbr`, que coleta, filtra, ranqueia e gera as
  listas, com o filtro de dados pessoais antes de qualquer escrita em disco. O `wlbr` também monta uma lista sob medida
  para um teste autorizado, a partir das URLs do alvo. Ainda não há versão lançada: o benchmark
  não está implementado e a coleta nunca rodou contra o Wayback Machine de verdade.

## Adicionado

### O CLI `wlbr` coleta, filtra, ranqueia e gera as listas

Um binário em Rust com sete subcomandos que formam uma linha de montagem, cada etapa lendo e escrevendo arquivos:
`collect` guarda os termos das URLs arquivadas em `data/raw/`, `normalize` aplica as regras de corte e a stoplist,
`rank` conta frequência e escreve `ranking/ranking.tsv`, `generate` monta as listas finais, `combine` junta a lista do
projeto com as de terceiros, `verify` confere o formato das listas e `diff` compara uma lista com o SecLists.

**Por quê.** As listas existentes têm quase só termos em inglês. Gerá-las por um comando torna a coleta reproduzível e
deixa o resultado conferível no CI, em vez de uma pilha de arquivos escritos à mão.

**Como funciona.** As regras de cada etapa vêm de `config/collection.toml`, `config/domains.toml` e
`config/stoplist.txt`. O ranking só mantém um termo que apareça em pelo menos 3 domínios e 5 vezes. `generate --check` e
`combine --check` falham se as listas no Git diferem do que seriam geradas.

**Onde está.** `crates/wlbr` (`src/main.rs` e um módulo por etapa).

**Limites.** O subcomando `benchmark` existe, mas responde que não está implementado e sai com código 2. A coleta só
fala com o Wayback Machine (o Common Crawl não está implementado) e nunca rodou contra o serviço real: só contra um
servidor simulado. `config/domains.toml` não tem nenhum domínio, e o `collect` recusa rodar assim.

**Testes.** Unitários, de propriedades e do CLI inteiro (veja a entrada de testes).

**Para quem usa:** o `wlbr` ainda não foi lançado. Quando for, traz `collect`, `normalize`, `rank`, `generate`,
`combine`, `verify` e `diff`, além do `target`, da entrada seguinte.

### Uma lista sob medida para o alvo: `wlbr target`

Lê as URLs de um teste autorizado, de um arquivo ou da entrada padrão, e grava duas listas: os caminhos e os parâmetros.
Não usa a rede e aceita qualquer domínio.

**Por quê.** As listas prontas não aproveitam o vocabulário do alvo, e o `collect` não serve num teste: só aceita `.br`,
descarta a URL inteira quando ela tem dado pessoal e grava na pasta que alimenta as listas públicas.

**Como funciona.** Os nomes que aparecem em mais páginas vêm primeiro, com as maiúsculas do alvo, e as variações em
português, depois. Cada página conta uma vez, seja qual for a consulta. Saem números de identificação, datas, hashes,
nomes com mais de cinco palavras, com espaço ou com símbolos, imagens, áudio, vídeo, fontes, folhas de estilo e o pedaço
da URL com dado pessoal ou token longo. O comando mostra as linhas com documento, e-mail, conta ou senha (até 100) e, à
parte, as com token longo ou telefone (até 10). Ele recusa gravar dentro do repositório das listas, ler dali o arquivo de
`--urls` e substituir um arquivo. Numa linha com outros textos, como a saída do `httpx` ou um log de acesso do nginx ou
do Apache, ele usa a primeira URL. Lê UTF-8, Latin-1 e UTF-16, que o PowerShell 5.1 grava por padrão. O `collect` passa a
ler também nomes de caminho e de parâmetro em Latin-1, que antes viravam um caractere inválido.

**Onde está.** `crates/wlbr/src/target.rs` (as regras), `crates/wlbr/src/target_files.rs` (leitura e escrita) e
`crates/wlbr/src/url_terms.rs` (a leitura da URL).

**Limites.** Passam o nome de uma pessoa num caminho, um número de até três dígitos ou com cara de ano e um token sem 32
caracteres seguidos. Um `&` sem codificar no valor de um parâmetro leva o resto do valor para a lista. Um caminho sem
host começa por `/`: `login.php` sozinho é lido como host. Um nome em Latin-1 sai sem acento e em UTF-8, e não na
codificação do servidor. Num log do IIS, só os caminhos são aproveitados. O que vem depois de `#` é ignorado, e com ele
as rotas de uma SPA. Uma linha ignorada não é conferida. O ganho sobre a lista geral não foi medido, e o comando não foi
usado num teste real.

**Testes.** Unitários e de propriedades em `target.rs`, e o CLI inteiro em `crates/wlbr/tests/target.rs`.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** um arquivo com as URLs do alvo vira uma lista pronta para o `ffuf`, com os nomes que ele mais usa no
começo. Documentos, e-mails, telefones e tokens longos que estavam nas URLs ficam de fora, mas o filtro não é perfeito:
leia a lista antes de compartilhá-la.

### Listas de caminhos e de parâmetros, ordenadas por uso

`content/directories.txt` tem 2.043 caminhos e `parameters/parameters.txt`, 1.272 nomes de parâmetro, cada um com uma
versão `-top1k.txt`. Saem de arquivos escritos à mão: `sectors/` (um núcleo comum a todo sistema, ações, caminhos que
revelam a tecnologia do alvo, oito setores e as marcas de integração do Brasil) e `seeds/` (parâmetros comuns e de
produtos).

**Por quê.** A lista em português do SecLists é traduzida do inglês e não traz o vocabulário de negócio brasileiro. A
ordem importa tanto quanto o tamanho: quem tem poucas requisições só usa o começo da lista.

**Como funciona.** `sectors/00-core.txt` começa pelos termos mais usados em projetos brasileiros públicos. `generate`
põe os termos escritos à mão primeiro e as variações depois (sem acento, hífen, sublinhado, `camelCase` e plural em
português). A linha `#! no-plural` desliga o plural de um arquivo, e `#! literal` desliga todas as variações e mantém as
maiúsculas, para caminhos exatos como `_next/static`.

**Onde está.** `sectors/`, `seeds/`, `crates/wlbr/src/generate.rs` e `docs/sources.md`.

**Limites.** Nenhum termo vem de coleta de sites. A medição compara listas com as rotas de projetos públicos (as
primeiras 500 linhas contêm 55,7% das rotas de cada projeto, em média, contra 24,9% do `raft`) e não prevê acerto num
sistema em produção. Nenhum teste contra um alvo foi feito.

**Testes.** Unitários da ordem, das variações e das diretivas, e a conferência de sincronia no `just check`.

**Para quem usa:** listas em português do Brasil, com os nomes mais prováveis no começo e uma versão curta de 1.000
linhas para quando cada requisição conta.

### Uma lista por tecnologia

`frameworks/` tem 263 arquivos com os caminhos de frameworks, produtos e plataformas, 79 deles de sistemas e integrações
do Brasil, em `frameworks/br/`.

**Por quê.** A lista geral traz só um ou dois caminhos de cada stack, o que é pouco quando a tecnologia do alvo já é
conhecida.

**Como funciona.** Cada arquivo serve sozinho e é usado como está: o `generate` não o lê. Por isso um caminho entra
mesmo que o SecLists já o tenha. Ficam de fora caminhos de uma instalação só, rotas que entregam dados pessoais sem
login e rotas que desligam algo de terceiros com uma simples visita.

**Onde está.** `frameworks/README.md` (índice, uso e cuidados em produção) e `docs/framework-sources.md` (de onde veio
cada arquivo).

**Limites.** Os caminhos vêm da documentação e do código dos produtos e nunca foram testados num sistema real, e a
versão instalada pode ser outra. A licença de cada fonte não foi verificada uma a uma, e 41 caminhos não têm fonte
pública. Das 4.967 citações que apontam uma página, 4.327 foram confirmadas nela por um script, 576 foram lidas uma a
uma e 64 não abriram. Dos 446 caminhos do Brasil achados em busca de código, só uma amostra de 40 foi refeita, e todos
apareceram.

**Testes.** `crates/wlbr/tests/frameworks.rs` confere que o índice e as fontes citam todos os arquivos e que todo
caminho pode ser juntado a uma URL.

**Para quem usa:** quando a tecnologia do alvo é conhecida, há uma lista só dela, inclusive para sistemas brasileiros
como TOTVS, SEI, PJe, NFS-e, Pix e VTEX. Leia os cuidados antes de usar em produção.

### Lista combinada com o `raft` e o SecLists

`combined/directories.txt` junta a lista do projeto, a `raft-medium-directories` e a `common_pt-br` do SecLists, nessa
ordem e sem repetições: 32.931 linhas.

**Por quê.** As três se completam, e usar uma lista só evita repetir requisições.

**Como funciona.** `wlbr combine` lê as três e descarta repetidas e o que parecer dado pessoal. As de terceiros ficam em
`third-party/` sem alteração, cada uma com a sua licença. Como o `raft` é GPL, a lista combinada é GPL-3.0 ou posterior;
o código e as listas do projeto continuam MIT. O `REUSE.toml` declara a licença de cada arquivo.

**Onde está.** `crates/wlbr/src/combine.rs`, `third-party/README.md`, `combined/README.md` e `REUSE.toml`.

**Limites.** Ela tem cerca de 16 vezes mais linhas que a lista do projeto e não inclui os arquivos de `frameworks/`.

**Testes.** `crates/wlbr/tests/third_party.rs` confere as listas de terceiros, e o `just check`, a sincronia da combinada.

**Para quem usa:** uma lista única para cobertura máxima, com licença GPL-3.0 ou posterior. As outras listas do projeto
são MIT.

## Alterado

### Pastas, listas, comandos e código passam a ter nomes em inglês

As pastas de listas, os arquivos gerados, os subcomandos e as opções do `wlbr`, a configuração, as receitas do
`justfile` e os jobs do CI deixam de ter nome em português, e o código fica sem comentários.

**Por quê.** Um nome de arquivo aparece em comandos, links e scripts, e metade deles já era em inglês. Antes da primeira
versão, a troca não quebra quem segue uma versão.

**Como funciona.** `setores/` virou `sectors/`; `sementes/`, `seeds/`; `conteudo/diretorios.txt`,
`content/directories.txt`; `parametros/parametros.txt`, `parameters/parameters.txt`. No CLI, `coletar`, `normalizar`,
`ranquear`, `gerar` e `verificar` viraram `collect`, `normalize`, `rank`, `generate` e `verify`, e `gerar --verificar`,
`generate --check`. As opções `--raiz`, `--setor`, `--pausa-ms` e `--lista` viraram `--root`, `--sector`, `--pause-ms` e
`--list`; `config/coleta.toml` e `config/dominios.toml`, `config/collection.toml` e `config/domains.toml`, com chaves em
inglês; e `just testar`, `listas`, `auditar` e `construir`, `just test`, `lists`, `audit` e `build`. A diretiva
`#! sem-plural` virou `#! no-plural`. Nos arquivos intermediários da coleta, o tipo do termo passa de `caminho` e
`parametro` para `path` e `parameter`: um arquivo gravado com os nomes antigos dá erro, e não é lido pela metade. Não há
apelidos para os nomes antigos. Duas proteções aceitam os dois: o hook lê a lista de nomes de clientes pelo nome novo e
pelo antigo, e tanto `data/` quanto `dados/` ficam fora do Git.

**Limites.** As listas têm exatamente as mesmas linhas. Só os termos de saúde mudam de posição, depois da linha 1.000,
porque os setores entram em ordem alfabética.

**Testes.** Os mesmos de antes, com os nomes novos, e mais quatro para o hook: ele lê os dois nomes da lista, junta as
duas quando existem, confere a mensagem de commit e recusa um argumento que não conhece.

**Para quem usa:** os caminhos das listas e os comandos mudaram. Quem baixou o projeto antes precisa trocar os nomes nos
seus scripts, e as listas trazem os mesmos termos.

## Segurança

### Dado pessoal e dado de cliente não chegam ao disco nem ao Git

A coleta descarta, na memória, a URL inteira que tenha CPF ou CNPJ válidos, e-mail (também codificado), telefone
brasileiro ou token longo, e só grava nomes de caminho e de parâmetro, nunca a URL nem um valor. Um hook de commit
recusa qualquer arquivo em `data/`, e outro recusa um commit cujo stage ou mensagem cite um nome de uma lista local de
clientes.

**Por quê.** Os termos do Internet Archive proíbem armazenar dado pessoal, e o repositório é público: um dado que
chegue a ele não se desfaz. Por isso o filtro vem antes da escrita, e não depois.

**Como funciona.** `contains_personal_data` valida o dígito verificador de CPF e CNPJ. A lista de nomes de clientes fica
em `.git/blocked-clients.txt`, fora do versionamento, e o hook a lê do `.git` comum a todas as worktrees: antes, numa
worktree, ele procurava no lugar errado e passava sem checar nada. Sem a lista, ele avisa e não bloqueia.

**Onde está.** `crates/wlbr/src/pii.rs`, `crates/wlbr/src/collect.rs` e `scripts/hooks/block_client_terms.py`.

**Limites.** O filtro é uma heurística e não reconhece o nome de uma pessoa num caminho. Nas listas escritas à mão, o
`verify` aceita um nome comprido feito de quatro ou mais palavras, que o filtro da coleta trataria como token. Os
hooks são locais e dá para contorná-los. A lista de clientes só existe na máquina de quem a criou.

**Testes.** Propriedades (todo CPF e CNPJ válido é detectado) e testes dos hooks que montam repositórios temporários,
inclusive com uma worktree.

**Para quem usa:** as listas geradas não contêm dado pessoal, e a ferramenta nunca guarda uma URL completa.

### A coleta respeita o servidor e só fala com domínios `.br`

Pagina o CDX do Wayback Machine, espera entre as requisições, espera mais ao receber `429` ou `503` (respeitando
`Retry-After`) e desiste depois de um número de tentativas, em vez de pressionar o servidor. Só aceita domínios `.br` com
letras, números, ponto e hífen, e identifica o projeto no `User-Agent` sem dado pessoal. O nome do setor vira o nome do
arquivo em `data/raw/`, e por isso só aceita letras sem acento, números e hífen.

**Por quê.** Os termos do Internet Archive proíbem interferir nos servidores deles. E um nome de setor com `../` faria a
coleta escrever fora da pasta dela.

**Onde está.** `crates/wlbr/src/collect.rs`, `crates/wlbr/src/config.rs` (`SectorName`) e `config/collection.toml`
(`pause_ms`, `max_pages`, `max_attempts`).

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
procura segredos nos commits de cada pull request, e o Dependabot abre PRs semanais para o Cargo e para as actions.

**Limites.** Nenhuma checagem automática varre o histórico inteiro do repositório atrás de segredos.

**Onde está.** `deny.toml`, `.github/workflows/` e `.github/dependabot.yml`.

### A `main` só recebe pull requests

A `main` exige pull request e oito checks verdes, vale também para o dono, só aceita merge commit e proíbe force push e
exclusão. Nenhum workflow escreve nela.

**Limites.** É uma configuração do GitHub, não um arquivo do repositório: se for desligada, nada no código a restaura.

### Hooks de commit e de mensagem

O `pre-commit` roda formatação, `clippy`, testes, `gitleaks` e os hooks do projeto em todo commit. A mensagem de commit
é recusada se não segue o commitizen, se o corpo tem menos de 100 caracteres, se o cabeçalho passa de 72 ou se traz
`Co-Authored-By` ou atribuição a ferramenta de IA. O CI repete a checagem das mensagens em cada pull request.

**Onde está.** `.pre-commit-config.yaml` e `scripts/hooks/`.

**Limites.** São locais e contornáveis. O CI só pega uma mensagem fora do padrão em pull request. Apagar uma branch do
GitHub com `git push --delete` falha, porque o `pre-commit` não reconhece o hash zero de um repositório SHA-256: a página
do fluxo traz o comando que funciona.

### O fluxo de issue, branch e pull request é conferido sozinho

Um hook recusa o commit direto na `main`, outro recusa o envio para ela ou de uma branch fora de `tipo/N-descricao`, e o
check `flow` confere cada pull request: o título, o `Closes #N` no começo do texto, a assinatura de IA, a branch e a
issue, que precisa existir, estar aberta e ter o título no padrão.

**Por quê.** Isso dependia de quem revisa lembrar de cada regra.

**Como funciona.** `check_flow.py` tem as regras do hook de push e do `flow`. O `flow` lê a issue pela API do GitHub e
falha se não conseguir. O título e o texto do pull request vêm do arquivo do evento, e não de variáveis de ambiente, que
o GitHub imprime no log público. Os pull requests do Dependabot passam sem conferência, e num fork o nome da branch só
gera um aviso.

**Onde está.** `scripts/hooks/check_flow.py`, `.github/workflows/flow.yml`, `.pre-commit-config.yaml` e
`docs/contributing/issues-branches-and-pull-requests.md`.

**Limites.** Nada confere o idioma. Um pull request que altera o próprio check roda a versão alterada, e só a revisão
pega. O hook de push não roda quando a branch não tem commit novo e só vê a primeira branch de um envio. O caso do fork e
o do Dependabot só foram testados com dados simulados.

**Testes.** `scripts/hooks/test_check_flow.py`, com um servidor local no lugar da API do GitHub.

## Testes

### Quatro níveis de teste, e nenhuma requisição real

Funções puras testadas ao lado do código, propriedades com `proptest` (normalização idempotente, todo CPF e CNPJ válido
detectado), o CLI inteiro com `assert_cmd` contra uma pasta temporária, e a coleta contra um servidor simulado
(`wiremock`: paginação, pausa, `429` e desistência). Os scripts dos hooks e do changelog têm testes em `pytest`.

**Limites.** Nenhum teste fala com o Wayback Machine, então o comportamento real do serviço não está coberto.

## Documentação

### README, base legal e documentos de comunidade

`README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, modelos de issue e de pull request e `CODEOWNERS`.
`docs/legal.md` registra a base legal da coleta (LGPD, Common Crawl, Internet Archive), `docs/sources.md`, cada fonte
consultada com a data, e `docs/framework-sources.md`, as fontes das listas por tecnologia.

**Como funciona.** São três modelos de issue: reportar um problema, sugerir termos e propor uma mudança. Cada um já
começa o título pelo tipo e avisa para não incluir dado pessoal nem nome de cliente. A issue em branco fica desligada, e
a falha de segurança tem um link direto para o relatório privado do repositório.

**Limites.** A redação vigente da LGPD ainda precisa ser conferida na versão compilada, e a consulta a um advogado
sobre as listas agregadas não foi feita. Nenhuma ferramenta confere se as etiquetas, as listas e o link dos modelos de
issue existem.

### As decisões do projeto ficam registradas em ADRs

`docs/adr/` tem uma página para cada decisão importante já tomada, com o problema, a decisão, o custo e o que faria
rever. São 16: idioma, código sem comentários, fluxo de issue e pull request, commits, registro de bugs, changelog, Rust
e Python, SHA-256, macOS, proteção da `main`, dados de clientes, licenças das listas, `frameworks/`, gitleaks no CI,
listas sem coleta e o próprio uso de ADRs.

**Por quê.** O motivo dessas escolhas não aparece no código, e sem ele alguém as refaz ou desfaz sem saber o que
evitavam.

**Como funciona.** Só entra uma decisão confirmada. O número nunca é reaproveitado, e uma decisão nova substitui a
antiga sem apagá-la.

**Onde está.** `docs/adr/README.md` (índice e regras), `docs/sources.md` e a skill `create-adr`.

**Limites.** Nenhuma ferramenta confere se o índice cita todos os ADRs nem se uma decisão deixou de ser registrada.

### Os bugs corrigidos ficam registrados com a causa raiz

`docs/bugs/` tem um índice e um arquivo por categoria (CI e GitHub, coleta, hooks e testes, listas e fluxo de
trabalho). Traz os bugs e as falhas já corrigidos, cada um com o que aconteceu, a causa raiz, como foi achado, o impacto,
a correção e como saber que não voltou.

**Por quê.** Isso só aparecia, em parte, nas mensagens de commit, e dois erros tinham causas que quem escreve o próximo
hook ou o próximo teste não descobre lendo o código.

**Como funciona.** A entrada vai no mesmo pull request do conserto. O índice é lido antes de um trabalho que não seja
trivial. A skill `record-change` e o modelo de pull request pedem a entrada.

**Onde está.** `docs/bugs/README.md` e o ADR-0006.

**Limites.** Nenhuma ferramenta cobra a entrada nem confere o índice. A causa do `panic` do gitleaks no CI não foi
encontrada, e as falhas de processo dependem só de atenção para não voltar.

### Convenções de código por área e o mapa da documentação

`docs/contributing/` tem uma página por área: montar a máquina, fluxo de issue e pull request, commits, arquitetura,
estilo de código, design patterns, testes, segurança, listas, privacidade e CI. `docs/README.md` é o mapa de toda a documentação.

**Por quê.** As convenções não estavam escritas em lugar nenhum, e as regras das listas estavam espalhadas em mais de um
arquivo, com risco de um contradizer o outro.

**Como funciona.** Cada regra mora num lugar só. As das listas ficam em `docs/contributing/lists.md`, e o
`CONTRIBUTING.md` traz um resumo e o link. O `CLAUDE.md` diz qual página ler antes de cada tarefa, e as regras em
`.claude/rules/` apontam para a página da área.

**Onde está.** `docs/README.md` e `docs/contributing/`.

**Limites.** Nada confere sozinho se uma página ficou desatualizada, só a revisão.

### O `CLAUDE.md` e a configuração do Claude Code

Instruções para o Claude Code (regras de comportamento, o que ler, onde está cada coisa), regras por área, quatro skills
e um agente de revisão de privacidade, em `.claude/`.

**Onde está.** `CLAUDE.md` e `.claude/`.
