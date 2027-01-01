# Testes

Um teste vale o que ele pega. Antes de confiar em um, quebre o código de propósito: ele tem de falhar.

- **Uma quebra de propósito pode deixar rastro.** O `proptest` grava o caso que falhou em
  `crates/wlbr/proptest-regressions/`. Apague o arquivo antes do commit: só o caso de um bug de verdade fica.
- **Um bug ganha o seu teste primeiro,** e ele falha pelo motivo relatado. Depois vem a correção. Veja o teste falhar
  sem ela, e pelo motivo certo: um teste que falha por um erro da própria preparação não prova nada.
- **Teste o que pode ser observado:** o que a função devolve, o que foi escrito, o código de saída. Não qual função
  interna foi chamada.
- **O nome diz o comportamento,** não a função: `target_refuses_to_write_inside_the_repository`.
- **Cubra as bordas:** vazio, falha, resposta cortada, duas vezes seguidas, a API que responde 500.
- **Uma mudança no que o `wlbr target` lê ou aponta aparece em `tests/reading.rs`,** de `crates/wlbr`. Ele passa ao
  `target` as linhas e as saídas de ferramentas de [`tests/reading`](../../crates/wlbr/tests/reading/README.md) e falha
  se um nome, um parâmetro, um aviso ou o número de caminhos sem nome é outro. Leia cada caso que ele mostra antes de
  aceitar o resultado novo: um nome ou um aviso que sumiu pode ser um defeito, e [já
  foi](../bugs/target.md#o-wlbr-target-perdia-os-nomes-de-um-site-interno-com-porta).
- **O que falta nessas linhas passa,** e [já
  passou](../bugs/target.md#o-wlbr-target-perdia-os-nomes-depois-de-uma-senha-vazia-ou-com-aspa). Uma mudança na leitura
  traz os casos dela: o que tem de mudar e o que não pode. Para achar o que ninguém previu, passe outras linhas
  inventadas à última versão publicada e ao programa com a mudança, e compare. Só com a `main` não basta: um defeito que
  já está nela não aparece. Ponha um site interno com porta, um e-mail, um JSON e um campo de senha vazio, com aspa e
  com uma sonda de injeção. Leia também cada linha com `origem=` no lugar de `senha=`: o nome que só essa dá foi a trava
  contra senhas que tirou, e às vezes [à
  toa](../bugs/target.md#o-wlbr-target-perdia-a-rota-de-um-log-depois-de-uma-senha-vazia). Conte ainda os avisos que
  somem com a senha preenchida e os que aparecem com ela vazia. Nada faz isso sozinho.
- **Um teste que falha é um defeito,** no código ou no teste. Descubra qual antes de mudar qualquer um dos dois. "Já
  estava falhando" não é resposta, e nunca se enfraquece um teste para ele passar.

## Qual nível

| O quê | Como |
| --- | --- |
| Uma regra | Uma função pura, num `#[cfg(test)] mod` no mesmo arquivo. O padrão |
| Uma propriedade que vale para toda entrada | `proptest`: todo CPF e CNPJ válido é detectado, todo caminho da lista do alvo cabe numa URL, e, numa linha só, fora de uma chave ou de um certificado, a trava contra segredo não põe nome novo, não cala um aviso e não tira um nome sem avisar |
| O que o `wlbr target` lê de uma linha ou da saída de uma ferramenta | `tests/reading.rs`, em `crates/wlbr`, contra o resultado guardado em `tests/reading` |
| O exemplo do `README.md` | `tests/readme.rs`, em `crates/wlbr`, roda o que a página mostra |
| O CLI inteiro | `assert_cmd` contra uma pasta temporária (`tempfile`): `tests/target.rs`, em `crates/wlbr`, e `tests/cli.rs`, em cada pacote |
| Os arquivos do próprio repositório | Um teste que os lê direto, em `crates/wlbr-lists`: `tests/frameworks.rs` (índice e fontes), `tests/third_party.rs` (hash e licença), `tests/first_pass.rs` (a primeira passada tem todo nome de tecnologia e nenhuma ação) e `tests/actions.rs` (o filtro tira os nomes de ação e deixa os outros) |
| Os scripts Python | `pytest`, ao lado de cada script: `scripts/hooks/`, `scripts/changelog/`, `scripts/release/`, `scripts/refactoring/`, `scripts/site/` e `scripts/writing/` |

Faça mock só do que é lento, pago ou aleatório. O único serviço de fora simulado é a API do GitHub, por um servidor
local em `scripts/hooks/test_check_flow.py`. Um mock de um módulo nosso testa o que imaginamos que ele faz.

## Rede e dados

- **Nenhum teste usa a rede,** nem localmente nem no CI.
- **Nenhum dado real em fixture.** Use valores que você inventou, ou gere (os testes de CPF e CNPJ montam números
  válidos a partir de uma base). Nunca um domínio, um termo ou uma rota que veio de um cliente: veja
  [privacidade](privacy.md).
- **A saída de uma ferramenta é gravada contra um site ou uma pasta inventados,** na própria máquina e sem rede, e não
  pode trazer o nome dela nem uma pasta sua: [como
  gravar](../../crates/wlbr/tests/reading/README.md#gravar-a-saída-de-uma-ferramenta).

## Um teste que roda `git`

Dentro de um hook, o `git` define variáveis como `GIT_DIR` e `GIT_INDEX_FILE`, e um subprocesso as herda. Um teste que
cria um repositório temporário sem limpá-las age sobre o repositório **real**: [já
aconteceu](../bugs/hooks-and-tests.md#um-teste-que-roda-git-agiu-no-repositório-real), e deixou o repositório principal
marcado como `bare`. Todo subprocesso de teste que roda `git` passa um ambiente sem as variáveis `GIT_*` herdadas e
`stdin=subprocess.DEVNULL`. Veja `scripts/hooks/test_block_client_terms.py`. A configuração global também entra no
teste, como a de assinar todo commit. `scripts/changelog/test_release_tag.py` a desliga por inteiro, com
`GIT_CONFIG_GLOBAL` e `GIT_CONFIG_NOSYSTEM`.

## Outros sistemas

- Um caminho é montado com `Path` e `PathBuf`, também no valor esperado: no Windows o separador é outro. O nome de uma
  pasta de listas, como `lists/content`, tem uma `/`. No programa, ele passa por `native_path` antes de abrir ou gravar.
  Em `tests/cli.rs`, do `wlbr-lists`, passa por `native` quando o caminho aparece na mensagem esperada. Ficam com `/`
  nos dois sistemas o nome da lista combinada, nas mensagens de gravada e de fora de sincronia, e o da pasta sem termos
  que o `generate` recusa.
- Quebra de linha é LF, em arquivo gerado e em fixture (`.gitattributes` garante isso no Git). A exceção são as saídas
  de `crates/wlbr/tests/reading/tools`, que ficam como a ferramenta as escreveu.
- Não dependa do fuso horário, do idioma do sistema nem da ordem dos arquivos numa pasta.
- Para simular um arquivo que não abre, ponha uma pasta no lugar dele: a leitura e a gravação falham no Windows e no
  Linux. O `verify` e o `diff` entrariam nessa pasta, e o `generate` a recusa em `vocabulary/sectors/` e
  `vocabulary/seeds/`. Para esses casos há `while_unreadable`, em `crates/wlbr-lists/tests/cli.rs`: o arquivo existe, e
  só a leitura dele falha. O `target` não segue um atalho, então `while_closed`, em `crates/wlbr/tests/target.rs`, trava
  um arquivo ou uma pasta de verdade.
- Para simular um link que o sistema não consegue seguir, use `link_folder`, em `crates/wlbr/tests/links/mod.rs`, que os
  dois pacotes usam, com um link para si mesmo. É o caso em que `Path::exists` e `Path::is_dir` respondem "não" sem ter
  descoberto, e uma pasta no lugar do arquivo não o mostra.
- O conserto de uma busca lenta é testado pelo resultado de uma entrada enorme, e não pelo relógio, que a biblioteca não
  usa. Escolha um tamanho que o conserto lê em um ou dois segundos e que a versão anterior não termina num minuto, como
  em `a_huge_path_with_encoded_colons_is_read_only_once`, em `target/passwords_in_paths.rs`. Compare também o tempo de
  um arquivo comum, que o conserto pode piorar.
- Uma variável de teste com nome de senha ou de conta, como `password` e `account`, não entra na mensagem de um
  `assert!`: o CodeQL lê isso como um dado secreto gravado em log, e o check fica vermelho mesmo com um valor inventado.
  Dê a ela o nome do que ela é no teste, como `line` ou `column`. Um parâmetro de uma função também não se chama
  `password`: o CodeQL toma por senha escrita no código todo texto fixo dos testes que chega a ele.
- Um teste que só faz sentido num sistema é pulado nos outros pelo nome (`#[cfg(windows)]` ou `#[ignore = "motivo"]`),
  nunca com um `return` antecipado, que conta como sucesso.

## Refatorar com segurança

Refatorar é mudar a forma sem mudar o que o programa faz, em passos pequenos que funcionam um a um
([Fowler](https://refactoring.com/)). Se muda um byte de uma lista, uma mensagem ou um código de saída, é outro
trabalho, com a issue dele.

1. **Grave antes de mexer** a saída dos dois programas: os arquivos, o stdout, o stderr e o código de saída, como
   [abaixo](#gravar-e-comparar-a-saída). Num script, o `pytest` faz esse papel.
2. **Cubra o que você vai mexer e nenhum teste vê.** O teste entra num commit só dele, antes da mudança, e você o vê
   falhar com o código quebrado de propósito. A gravação roda só na sua máquina, e não no CI: ela basta para mover código,
   e não para mudá-lo. Do `--help`, os testes do CLI conferem só um trecho de cada descrição, e o resto só a gravação vê.
3. **Mova antes de mudar, em commits separados.** No commit que move só mudam o lugar, os `mod` e `use`, a visibilidade
   e o recuo, e nenhuma asserção muda. O hook roda o `clippy` e os testes em todo commit que toca Rust, então mover e
   acertar os `use` vão juntos. Num commit que troca um tipo, um teste que lê o campo trocado muda a pergunta, e nunca
   o valor esperado. Para revisar, este comando esmaece o que só trocou de lugar:
   `git show --color-moved=dimmed-zebra --color-moved-ws=allow-indentation-change`.
4. **Um passo verde por vez.** Depois de cada passo, rode `just test`, `just lists` e a comparação. Se algo
   falhar, desfaça o passo e tente um menor, em vez de consertar por cima.
5. **Compare de novo no fim** e escreva o resultado no pull request.

No caminho:

- **Um comportamento estranho fica como está** e vira uma issue, porque
  [alguém pode depender dele](https://michaelfeathers.silvrback.com/characterization-testing). A exceção é dado pessoal
  ou de cliente numa saída: pare e avise quem mantém.
- **Uma função extraída não ganha um teste só por existir,** se um teste do mesmo arquivo [já passa por
  ela](https://blog.cleancoder.com/uncle-bob/2017/10/03/TestContravariance.html). Os de `target.rs` entram por
  `count_names` e `build_target_lists`: dividir o arquivo não pode mudar nenhum. A exceção é o que sorteia linhas,
  `the_lock_never_adds_a_name_nor_hides_what_it_takes`, que compara com a leitura sem a trava e muda junto. Uma regra
  que só um teste do CLI alcança, como era a dos cortes, ganha o dela.
- **Um teste que lê o código não acompanha a mudança.** `the_binary_never_embeds_list_files`, em `tests/third_party.rs`,
  de `crates/wlbr-lists`, lê a pasta `src` de cada pacote, com as subpastas. Se o código sair dali, o teste continua
  verde sem ler o que saiu.

### Gravar e comparar a saída

`scripts/refactoring/cli_snapshot.py` roda 33 casos, com sucessos, erros e ajudas do `wlbr` e do `wlbr-lists`, numa
pasta com cópias das listas e URLs inventadas. Ele guarda tudo o que sai, e acusa um caso que termina com um código de
saída diferente do esperado. A pasta fica fora do repositório, porque o `target` recusa gravar dentro dele.

Antes de mexer:

```bash
cargo build --workspace
python scripts/refactoring/cli_snapshot.py record target/debug ../wlbr-snapshot/before
```

Depois de cada passo:

```bash
cargo build --workspace
python scripts/refactoring/cli_snapshot.py record target/debug ../wlbr-snapshot/after
python scripts/refactoring/cli_snapshot.py compare ../wlbr-snapshot/before ../wlbr-snapshot/after
```

"Nada mudou" quer dizer que a saída é a mesma, byte a byte. A gravação só vale na mesma máquina, porque o separador dos
caminhos muda com o sistema. Se falta um caso que a sua mudança toca, acrescente-o em `CASES` **antes** de mexer no
código e grave o `before` de novo. Todas as worktrees veem a mesma `../wlbr-snapshot`: com mais de uma aberta, ponha o
número da issue no nome.

### O que o `--check` prova

| Comando | Prova | Não prova |
| --- | --- | --- |
| `generate --check` | Cada lista que o código de agora gera é igual, byte a byte, à que está em `lists/content/` ou `lists/parameters/`, e não sobrou um corte que a lista não alcança nem outro `.txt` que ele não gera | A gravação, que ele não executa, e o corte `-top10k`, que nenhuma lista alcança. Se o código esquece a `-top1k`, ele acusa o arquivo que ficou, e aprova assim que alguém o apaga. Quem prova os cortes são `a_cut_exists_only_above_its_limit` e `a_cut_is_either_written_or_unused`, em `generate.rs`. Que a lista de primeira passada não tem nenhum termo de `01-actions.txt`, quem prova é `tests/first_pass.rs` |
| `combine --check` | O código de agora produz, byte a byte, `lists/combined/directories.txt` a partir das três fontes, e não sobrou em `lists/combined/` outro `.txt` | A gravação, e se `lists/content/directories.txt`, uma das fontes, está em dia. O filtro de dado pessoal quase não aparece: nas fontes de hoje ele só tira uma linha, por token longo. Que o `combine` tira CPF e e-mail, quem prova é `drops_terms_with_inner_whitespace_or_personal_data`, em `combine.rs` |

Nenhum dos dois diz algo sobre o `verify`, o `diff`, o `target` nem sobre as mensagens ao gravar. Quem confere isso são
os testes do CLI e a gravação acima.

**Não rode `wlbr-lists generate` nem `wlbr-lists combine` no repositório durante uma refatoração.** O código novo
regravaria as listas, e o `--check` aprovaria o próprio erro. No fim, estes dois comandos não podem mostrar nada nessas
pastas, nem num arquivo novo nem no que já está num commit: `git status --short` e
`git diff --stat $(git merge-base origin/main HEAD) -- lists`.

### Os refactorings que mais servem aqui

Cite o nome do catálogo do Fowler no corpo do commit: quem revisa já sabe o que esperar. Os exemplos são deste código, uns
por fazer e outros já feitos.

| Refactoring | Quando | Exemplo |
| --- | --- | --- |
| [Move Function](https://refactoring.com/catalog/moveFunction.html) | A função mora longe do assunto dela | `find_sensitive_data`, em `target.rs`, acha um documento ou uma senha na URL e mora com a limpeza dos nomes |
| [Extract Function](https://refactoring.com/catalog/extractFunction.html) | Um trecho aceita um nome | Em `choose_files`, de `bin/wlbr/target.rs`, o trecho que monta o nome do arquivo de parâmetros |
| [Split Phase](https://refactoring.com/catalog/splitPhase.html) | Uma função lê, decide e monta a saída | `run_diff`, em `bin/wlbr-lists/diff.rs`, lê, compara e escreve a tabela. A tabela vira uma função que devolve o texto |
| [Remove Flag Argument](https://refactoring.com/catalog/removeFlagArgument.html) | Um booleano escolhe entre dois trabalhos | Já feito: `find_unreleased_problems` e `find_version_problems`, em `scripts/changelog/changelog.py`, no lugar de um booleano em `check_page`. Em Rust, o `clippy` recusa um `bool` num parâmetro |
| [Replace Magic Literal](https://refactoring.com/catalog/replaceMagicLiteral.html) | Um número ou um texto sem nome precisa de explicação, ou se repete | Já feito: `fetch_issue`, em `scripts/hooks/check_flow.py`, compara com `HTTPStatus.GONE`, e não com `410` ([literais](code-style.md#literais)) |
| [Replace Primitive with Object](https://refactoring.com/catalog/replacePrimitiveWithObject.html) | Um valor simples carrega uma regra | O conjunto que `compare`, em `diff.rs`, recebe ([newtype](design-patterns.md#newtype)) |

Para trocar a assinatura de uma função com muitos usos, ponha a nova ao lado da antiga, migre os usos e apague a antiga
no mesmo pull request ([Parallel Change](https://martinfowler.com/bliki/ParallelChange.html)). Com poucos usos, troque
todos num commit só: o compilador acha cada um.

## Rodando

```bash
just test                           # cargo test --workspace
cargo test nome_do_teste            # um teste só, nos dois pacotes
python -m pytest scripts            # todos os scripts de scripts/
just check                          # o job quality do CI: lint, testes, listas e changelog
```

O `just check` **não** roda os testes dos scripts: quem mexe em `scripts/` roda o `pytest` à mão. O hook de commit e o
job `hooks` do CI também os rodam.

Rode o que a mudança toca e depois `just check` e `just hooks` até o fim, e o `just site` se mudou uma página. Diga o
que você rodou, em que sistema, e o que não rodou.
