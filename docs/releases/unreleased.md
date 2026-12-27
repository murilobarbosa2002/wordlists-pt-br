# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O projeto ganha as primeiras listas em português do Brasil (caminhos e parâmetros ordenados por uso, uma
  lista por tecnologia e uma combinada com o `raft` e o SecLists) e o CLI `wlbr`, que gera e confere as listas e monta uma
  lista sob medida para um teste autorizado, a partir das URLs do alvo.

## Adicionado

### O CLI `wlbr` gera, junta e confere as listas

Um binário em Rust. `generate` monta as listas finais a partir dos arquivos escritos à mão, `combine` junta a lista do
projeto com as de terceiros, `verify` confere o formato das listas e `diff` compara uma lista com o SecLists. O `target`
tem uma entrada própria, abaixo.

**Por quê.** Gerar as listas por um comando aplica as mesmas variações a todos os termos e deixa o CI conferir se o que
está no Git bate com as fontes.

**Como funciona.** `generate --check` e `combine --check` falham se as listas no Git diferem do que seriam geradas. Uma
pasta que falta ou está vazia é um erro no `generate` e no `verify`, para a conferência nunca passar sem ter conferido.
O `verify` recusa também uma pasta que não conhece e uma lista solta em `lists/` e em `vocabulary/`. Pelo mesmo motivo,
o `generate` recusa uma subpasta em `vocabulary/sectors/` e `vocabulary/seeds/`, o `diff` recusa uma pasta do SecLists
sem nenhuma lista, e os três param num link que não conseguem seguir e leem a extensão `.txt` com maiúsculas ou
minúsculas. Quando um arquivo não abre ou não pode ser gravado, a mensagem diz qual é e por quê. O programa não usa a
rede.

Nas listas deste projeto, o `verify` aponta também um termo com acento, com espaço no meio, com barra no começo ou no
fim, ou com `://`: ele não serviria para juntar ao endereço de um alvo. Um comentário só é aceito no vocabulário. Nele,
uma linha que começa por `#!` e não é uma diretiva conhecida é um erro no `verify` e no `generate`.

Quando uma lista encolhe, o `generate` apaga a versão `-top1k` ou `-top10k` que ela não alcança mais e diz qual apagou.
O `generate --check` falha enquanto essa versão existir. Ele falha também se `lists/content/` ou `lists/parameters/` tem
uma lista que o `generate` não gera, como a que sobra quando uma lista muda de nome. O `combine --check` faz o mesmo em
`lists/combined/`. Nenhum dos dois comandos apaga essa lista.

**Onde está.** `crates/wlbr`: as regras em `src`, um módulo por assunto, e o programa em `src/bin/wlbr`.

**Limites.** O plano inicial previa coletar palavras das URLs que o Wayback Machine guardou. Os comandos dessa coleta
nunca rodaram contra o serviço real e saíram antes da primeira versão.

**Testes.** Unitários, de propriedades e do CLI inteiro (veja a entrada de testes).

**Referências.** [ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md).

**Para quem usa:** o `wlbr` traz o `target`, para quem testa, e o `generate`, o `combine`, o `verify` e o `diff`, para
quem mantém as listas.

### O `wlbr` pronto para Windows e Linux

Uma tag de versão publica o programa compilado, para quem não tem o Rust instalado.

**Por quê.** Quem testa quer baixar e rodar, e precisa saber de onde veio o arquivo que vai rodar ao lado dos dados de
um cliente.

**Como funciona.** O workflow confere a tag, roda os testes, compila para Windows e Linux de 64 bits e publica os dois
pacotes, os hashes SHA-256 e um atestado do GitHub, que liga cada arquivo ao commit e ao workflow. O programa leva a
biblioteca de C dentro: não pede a glibc, no Linux, nem o Visual C++ Redistributable, no Windows. Cada pacote leva as
licenças do código de terceiros que vai dentro do programa.

**Onde está.** `.github/workflows/release.yml` e `scripts/release/package.py`.

**Limites.** O caminho inteiro ainda não rodou com uma tag de verdade, e não se sabe se o atestado funciona num
repositório SHA-256. O programa não tem a assinatura de código da Microsoft. Não há binário para macOS nem para ARM.

**Referências.** [ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

**Para quem usa:** o `wlbr` vem pronto para Windows e Linux de 64 bits, sem precisar instalar o Rust. Cada versão traz
os hashes e um atestado do GitHub, para conferir de onde o arquivo veio.

### Uma lista sob medida para o alvo: `wlbr target`

Lê as URLs de um teste autorizado, de um arquivo ou da entrada padrão, e grava duas listas: os caminhos e os parâmetros.
Não usa a rede e aceita qualquer domínio.

**Por quê.** As listas prontas não aproveitam o vocabulário do alvo.

**Como funciona.** Os nomes que aparecem em mais páginas vêm primeiro, com as maiúsculas do alvo, e as variações em
português, depois. Cada página conta uma vez, seja qual for a consulta. Saem números de identificação, datas, hashes,
nomes com mais de cinco palavras, com espaço ou com símbolos, imagens, áudio, vídeo, fontes, folhas de estilo e o pedaço
da URL com dado pessoal ou token longo. O comando mostra as linhas com documento, e-mail, conta ou senha (até 100) e, à
parte, as com token longo ou telefone (até 10). Ele recusa gravar dentro do repositório das listas, ler dali o arquivo de
`--urls` e substituir um arquivo. Numa linha com outros textos, como a saída do `httpx` ou um log de acesso do nginx ou
do Apache, ele usa a primeira URL. Lê UTF-8, Latin-1 e UTF-16, que o PowerShell 5.1 grava por padrão.

**Onde está.** `crates/wlbr/src/target.rs` (as regras), `crates/wlbr/src/bin/wlbr/target.rs` (leitura e escrita),
`crates/wlbr/src/url_terms.rs` (a leitura da URL) e `crates/wlbr/src/text_decoding.rs` (a codificação do arquivo).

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

`lists/content/directories.txt` tem 2.043 caminhos e `lists/parameters/parameters.txt`, 1.272 nomes de parâmetro, cada
um com uma versão `-top1k.txt`. Saem de arquivos escritos à mão: `vocabulary/sectors/` (um núcleo comum a todo sistema,
ações, caminhos que revelam a tecnologia do alvo, sete setores e as marcas de integração do Brasil) e
`vocabulary/seeds/` (parâmetros comuns e de produtos).

**Por quê.** A lista em português do SecLists é traduzida do inglês e não traz o vocabulário de negócio brasileiro. A
ordem importa tanto quanto o tamanho: quem tem poucas requisições só usa o começo da lista.

**Como funciona.** `vocabulary/sectors/00-core.txt` começa pelos termos mais usados em projetos brasileiros públicos.
`generate` põe os termos escritos à mão primeiro e as variações depois (sem acento, hífen, sublinhado, `camelCase` e
plural em português). A linha `#! no-plural` desliga o plural de um arquivo, e `#! literal` desliga todas as variações e
mantém as maiúsculas, para caminhos exatos como `_next/static`.

**Onde está.** `vocabulary/sectors/`, `vocabulary/seeds/`, `crates/wlbr/src/generate.rs` (a ordem e os cortes),
`crates/wlbr/src/variations.rs` (o plural e as grafias) e `docs/sources.md`.

**Limites.** Nenhum termo vem de coleta de sites. A medição compara listas com as rotas de projetos públicos (as
primeiras 500 linhas contêm 55,7% das rotas de cada projeto, em média, contra 24,9% do `raft`) e não prevê acerto num
sistema em produção. Nenhum teste contra um alvo foi feito.

**Testes.** Unitários da ordem, das variações e das diretivas, e a conferência de sincronia no `just check`.

**Para quem usa:** listas em português do Brasil, com os nomes mais prováveis no começo e uma versão curta de 1.000
linhas para quando cada requisição conta.

### Uma lista por tecnologia

`lists/frameworks/` tem 263 arquivos com os caminhos de frameworks, produtos e plataformas, 79 deles de sistemas e
integrações do Brasil, em `lists/frameworks/br/`.

**Por quê.** A lista geral traz só um ou dois caminhos de cada stack, o que é pouco quando a tecnologia do alvo já é
conhecida.

**Como funciona.** Cada arquivo serve sozinho e é usado como está: o `generate` não o lê. Por isso um caminho entra
mesmo que o SecLists já o tenha. Ficam de fora caminhos de uma instalação só, rotas que entregam dados pessoais sem
login e rotas que desligam algo de terceiros com uma simples visita.

**Onde está.** `lists/frameworks/README.md` (índice, uso e cuidados em produção) e `docs/framework-sources.md` (de onde
veio cada arquivo).

**Limites.** Os caminhos vêm da documentação e do código dos produtos e nunca foram testados num sistema real, e a
versão instalada pode ser outra. A licença de cada fonte não foi verificada uma a uma, e 41 caminhos não têm fonte
pública. Das 4.967 citações que apontam uma página, 4.327 foram confirmadas nela por um script, 576 foram lidas uma a
uma e 64 não abriram. Dos 446 caminhos do Brasil achados em busca de código, só uma amostra de 40 foi refeita, e todos
apareceram.

**Testes.** `crates/wlbr/tests/frameworks.rs` confere que o índice e as fontes citam todos os arquivos, e o
`verify`, a forma de cada caminho.

**Para quem usa:** quando a tecnologia do alvo é conhecida, há uma lista só dela, inclusive para sistemas brasileiros
como TOTVS, SEI, PJe, NFS-e, Pix e VTEX. Leia os cuidados antes de usar em produção.

### Lista combinada com o `raft` e o SecLists

`lists/combined/directories.txt` junta a lista do projeto, a `raft-medium-directories` e a `common_pt-br` do SecLists,
nessa ordem e sem repetições: 32.931 linhas.

**Por quê.** As três se completam, e usar uma lista só evita repetir requisições.

**Como funciona.** `wlbr combine` lê as três e descarta repetidas e o que parecer dado pessoal. As de terceiros ficam em
`third-party/` sem alteração, cada uma com a sua licença. Como o `raft` é GPL, a lista combinada é GPL-3.0 ou posterior;
o código e as listas do projeto continuam MIT. O `REUSE.toml` declara a licença de cada arquivo.

**Onde está.** `crates/wlbr/src/combine.rs` (o que ela descarta), `crates/wlbr/src/bin/wlbr/combine.rs` (as fontes e a
gravação), `third-party/README.md`, `lists/combined/README.md` e `REUSE.toml`.

**Limites.** Ela tem cerca de 16 vezes mais linhas que a lista do projeto e não inclui os arquivos de `lists/frameworks/`.

**Testes.** `crates/wlbr/tests/third_party.rs` confere as listas de terceiros, e o `just check`, a sincronia da combinada.

**Para quem usa:** uma lista única para cobertura máxima, com licença GPL-3.0 ou posterior. As outras listas do projeto
são MIT.

## Alterado

### As listas prontas ficam em `lists/`, e pastas, arquivos e comandos têm nomes em inglês

`lists/` tem o que se carrega no `ffuf`, e `vocabulary/`, o que é escrito à mão para o `wlbr generate`. As pastas, os
arquivos gerados, os subcomandos e as opções do `wlbr`, as receitas do `justfile` e os jobs do CI deixam de ter nome em
português, e o código fica sem comentários.

| Antes | Agora |
| --- | --- |
| `conteudo/` e `content/` | `lists/content/` |
| `parametros/` e `parameters/` | `lists/parameters/` |
| `frameworks/` | `lists/frameworks/` |
| `combined/` | `lists/combined/` |
| `setores/` e `sectors/` | `vocabulary/sectors/` |
| `sementes/` e `seeds/` | `vocabulary/seeds/` |
| `diretorios.txt` | `directories.txt` |
| `parametros.txt` | `parameters.txt` |

**Por quê.** A raiz tinha sete pastas de listas, e nada no nome dizia qual usar num teste: dava para carregar uma fonte ou
editar um arquivo gerado. Um nome aparece em comandos, links e scripts, e metade deles já era em inglês. Antes da primeira
versão, a troca não quebra quem segue uma versão.

**Como funciona.** `third-party/` continua na raiz. No CLI, `gerar` e `verificar` viraram
`generate` e `verify`, e `gerar --verificar`, `generate --check`. As opções `--raiz` e `--lista` viraram `--root` e
`--list`; e `just testar`, `listas`, `auditar` e `construir`, `just test`, `lists`, `audit` e `build`. A diretiva
`#! sem-plural` virou `#! no-plural`. Não há apelidos para os nomes antigos. Duas proteções aceitam os dois: o hook lê a
lista de nomes de clientes pelo nome novo e pelo antigo, e tanto `data/` quanto `dados/` ficam fora do Git.

**Onde está.** `crates/wlbr/src/bin/wlbr/repository.rs` diz ao CLI onde cada lista fica.

**Limites.** As listas têm exatamente as mesmas linhas. Só os termos de saúde mudam de posição, depois da linha 1.000,
porque os setores entram em ordem alfabética. O `REUSE.toml` aplica a última regra que casa com o arquivo, e a primeira
declara tudo como MIT. Por isso um teste confere a licença que vale para a lista combinada.

**Testes.** Os do CLI, com os nomes novos, o da licença, em `crates/wlbr/tests/third_party.rs`, e quatro para o hook: ele
lê os dois nomes da lista, junta as duas quando existem, confere a mensagem de commit e recusa um argumento que não
conhece.

**Referências.** [ADR-0020](../adr/0020-ready-lists-live-in-lists-and-handwritten-vocabulary-in-vocabulary.md).

**Para quem usa:** as listas prontas ficam todas numa pasta só, e os nomes das pastas e dos comandos mudaram. Quem
baixou o projeto antes precisa trocar os nomes nos seus scripts, e as listas trazem os mesmos termos.

## Segurança

### Dado pessoal e dado de cliente não chegam às listas nem ao Git

O `verify` recusa uma lista com CPF ou CNPJ válidos, e-mail, telefone brasileiro ou token longo, e o `combine` tira isso
das listas de terceiros. O `target` tira esses dados da lista do alvo e recusa gravá-la no repositório. Um hook de
commit recusa qualquer arquivo em `data/`, e outro recusa um commit que cite um nome de uma lista local de clientes. No
envio, ele relê os commits que ainda não estão no GitHub.

**Por quê.** O repositório é público: um dado que chegue a ele não se desfaz.

**Como funciona.** `contains_personal_data` valida o dígito verificador de CPF e CNPJ, inclusive o do CNPJ com letras,
que a Receita Federal adota a partir de julho de 2026. Na lista do alvo, um documento partido pela barra em dois pedaços
da URL sai inteiro. A lista de nomes de clientes fica em `.git/blocked-clients.txt`, fora do versionamento, e o hook a
lê do `.git` comum a todas as worktrees: antes, numa worktree, ele procurava no lugar errado e passava sem checar nada.
Sem a lista, ou com ela vazia, ele avisa e não bloqueia.

O hook lê os bytes do nome de cada arquivo, das linhas acrescentadas, da mensagem e da branch, em UTF-8, UTF-16 ou
Latin-1. Antes, ele lia o que o Git mostra a pessoas e deixava passar um nome com acento no nome de um arquivo, um
arquivo UTF-16 e outros casos. No envio, relê os commits das branches locais que ainda não estão no GitHub, com o autor:
um nome cadastrado depois do commit, ou um commit que veio de um `rebase`, também é pego.

**Onde está.** `crates/wlbr/src/pii.rs`, `crates/wlbr/src/bin/wlbr/target.rs` e `scripts/hooks/block_client_terms.py`.

**Limites.** O filtro é uma heurística e não reconhece o nome de uma pessoa num caminho nem um CNPJ com letras colado a
outra palavra. Nas listas escritas à mão, o `verify` aceita um nome comprido feito de quatro ou mais palavras, que
poderia ser um token. Os hooks são locais e dá para contorná-los. A lista de clientes só existe na máquina de quem a
criou, e o hook não vê o que está dentro de uma imagem, de um PDF ou de um arquivo compactado, nem a mensagem de uma
tag.

**Testes.** Propriedades (todo CPF e CNPJ válido é detectado, e um com o último dígito trocado é recusado) e testes dos
hooks que montam repositórios temporários, inclusive com uma worktree.

**Para quem usa:** as listas publicadas são conferidas contra documentos, e-mails, telefones e tokens longos.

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
`Co-Authored-By` ou uma das marcas do Claude. O CI repete a checagem das mensagens em cada pull request.

**Onde está.** `.pre-commit-config.yaml` e `scripts/hooks/`.

**Limites.** São locais e contornáveis. Uma atribuição de IA escrita de outro jeito passa. O CI só pega uma mensagem fora
do padrão em pull request. Apagar uma branch do GitHub com `git push --delete` falha, porque o `pre-commit` não
reconhece o hash zero de um repositório SHA-256: a página do fluxo traz o comando que funciona.

### O fluxo de issue, branch e pull request é conferido sozinho

Um hook recusa o commit direto na `main`, outro recusa o envio para ela ou de uma branch fora de `tipo/N-descricao`, e o
check `flow` confere cada pull request: o título, o `Closes #N` no começo do texto, a assinatura de IA, a branch e a
issue, que precisa existir, estar aberta e ter o título no padrão.

**Por quê.** Isso dependia de quem revisa lembrar de cada regra.

**Como funciona.** `check_flow.py` tem as regras do `flow` e do hook de push que confere a branch. O `flow` lê a issue
pela API do GitHub e falha se não conseguir. O título e o texto do pull request vêm do arquivo do evento, e não de
variáveis de ambiente, que o GitHub imprime no log público. Os pull requests do Dependabot passam sem conferência, e num
fork o nome da branch só gera um aviso.

**Onde está.** `scripts/hooks/check_flow.py`, `.github/workflows/flow.yml`, `.pre-commit-config.yaml` e
`docs/contributing/issues-branches-and-pull-requests.md`.

**Limites.** Nada confere o idioma. Um pull request que altera o próprio check roda a versão alterada, e só a revisão
pega. O hook de push não roda quando a branch não tem commit novo e só vê a primeira branch de um envio. O caso do fork e
o do Dependabot só foram testados com dados simulados.

**Testes.** `scripts/hooks/test_check_flow.py`, com um servidor local no lugar da API do GitHub.

### O texto e a tag de uma versão saem conferidos

`just release-notes` monta o texto da GitHub Release a partir da página da versão, e `just tag` cria a tag assinada.

**Por quê.** Uma tag enviada para o commit errado fica pública, e a mensagem de uma tag também, sem que nenhum hook a
leia.

**Como funciona.** O texto tem o resumo e as linhas "Para quem usa". O da versão final soma as dos pré-lançamentos dela.
O `just tag` escreve a mensagem sozinho e recusa um commit que não está na `main` ou que não bate com o `Cargo.toml` e
com a página da versão. Depois de um pré-lançamento, a versão final pode ser fechada sem mudança nova.

**Onde está.** `scripts/changelog/release_notes.py`, `scripts/changelog/release_tag.py` e `docs/releases/README.md`.

**Limites.** Nenhuma tag foi enviada ao GitHub: a criação e a conferência só foram ensaiadas num repositório temporário.

## Testes

### Três níveis de teste, e nenhum usa a rede

Funções puras testadas ao lado do código, propriedades com `proptest` (todo CPF e CNPJ válido é detectado, todo caminho
da lista do alvo cabe numa URL) e o CLI inteiro com `assert_cmd` contra uma pasta temporária. Os scripts Python têm
testes em `pytest`.

**Limites.** Nenhum teste roda o `ffuf` nem fala com um alvo.

## Documentação

### README, base legal e documentos de comunidade

`README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, modelos de issue e de pull request e `CODEOWNERS`.
`docs/legal.md` registra os aspectos legais (LGPD, licenças das listas e termos do Wayback Machine e do Common Crawl),
`docs/sources.md`, cada fonte consultada com a data, e `docs/framework-sources.md`, as fontes das listas por tecnologia.

**Como funciona.** São três modelos de issue: reportar um problema, sugerir termos e propor uma mudança. Cada um já
começa o título pelo tipo e avisa para não incluir dado pessoal nem nome de cliente. A issue em branco fica desligada, e
a falha de segurança tem um link direto para o relatório privado do repositório.

**Limites.** A redação vigente da LGPD ainda precisa ser conferida na versão compilada, e a consulta a um advogado
sobre as listas não foi feita. Nenhuma ferramenta confere se as etiquetas, as listas e o link dos modelos de
issue existem.

### As decisões do projeto ficam registradas em ADRs

`docs/adr/` tem uma página para cada decisão importante já tomada, com o problema, a decisão, o custo e o que faria
rever. A lista completa está em `docs/adr/README.md`.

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
princípios de desenho, estilo de código, design patterns, testes, segurança, listas, privacidade e CI. `docs/README.md` é
o mapa de toda a documentação.

**Por quê.** As convenções não estavam escritas em lugar nenhum, e as regras das listas estavam espalhadas em mais de um
arquivo, com risco de um contradizer o outro.

**Como funciona.** Cada regra mora num lugar só. As das listas ficam em `docs/contributing/lists.md`, e o
`CONTRIBUTING.md` traz um resumo e o link. O `CLAUDE.md` diz qual página ler antes de cada tarefa, e as regras em
`.claude/rules/` apontam para a página da área.

A página de estilo diz quando um valor vira um `enum`, uma constante ou uma função, onde ele mora e o que pode ficar
solto. Vale também para os scripts em Python. O `clippy` recusa um `bool` num parâmetro ou num campo de `struct`, e um
`_` no `match` de um `enum`, para um caso novo não passar sem aviso.

A página de princípios explica a regra da dependência, o núcleo puro, SOLID e código limpo com exemplos deste código, o
que confere cada um e quando não aplicar. Para refatorar, `scripts/refactoring/cli_snapshot.py` grava a saída de 30
casos do CLI antes e depois e mostra o que mudou. O ADR-0019 decide a arquitetura: a biblioteca só com regras e o
programa em `src/bin/wlbr`, no mesmo pacote. O `clippy` recusa disco, tela, rede, ambiente e relógio na biblioteca, pela
lista do `clippy.toml`.

**Onde está.** `docs/README.md` e `docs/contributing/`.

**Limites.** Nada confere sozinho se uma página ficou desatualizada, nem quem a repete em outro arquivo: só a revisão. A
lista do `clippy.toml` é função por função, e uma função nova passa até entrar nela. Um caso novo de um `enum` também
passa sem aviso por um `==`, um `matches!`, um `if let` ou um `_` num `Option`, num `Result` ou num par de valores. Uma
regra escrita dentro de um comando e um valor sem nome também só a revisão vê. A divisão do `target.rs` na pasta
`target/`, prevista no ADR-0019, não foi feita.

**Referências.** [ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md).

### O `CLAUDE.md` e a configuração do Claude Code

Instruções para o Claude Code (regras de comportamento, o que ler, onde está cada coisa), regras por área, seis skills
e dois agentes de revisão, um de privacidade e um de arquitetura, em `.claude/`.

**Como funciona.** O `settings.json` recusa `git stash`, `git gc`, `git worktree prune`, `git push --force` e todo
comando com `--no-verify`. Ele pede confirmação antes de enviar, de abrir uma issue ou um pull request, de fazer o merge
e de apagar algo pelo `gh api`.

**Onde está.** `CLAUDE.md` e `.claude/`.

**Limites.** Essas regras olham o texto do comando, e outro jeito de escrevê-lo escapa, como `git -C pasta push`.
