# ADR-0019: A biblioteca do wlbr só tem regras, e o programa fica em src/bin/wlbr, no mesmo pacote

## Status

Aceito (2026-12-26). Emendado (2026-12-26): o passo 4 ligou as travas, e cada linha do `clippy.toml` foi vista recusar
um uso proibido. Uma quinta trava recusa o `dbg!`, que as quatro previstas deixavam passar. Emendado (2026-12-27): os
cinco passos estão feitos, e falta só a pasta `target/`, que por enquanto tem `urls.rs`, `sites.rs`, `credentials.rs`,
`settings.rs`, `grep.rs`, `values.rs`, `robots.rs`, `secrets.rs`, `multipart.rs`, `pem.rs`, `logins.rs`,
`field_values.rs`, `numeric_users.rs`, `leading_users.rs`, `signed_users.rs`, `passwords_in_paths.rs`,
`cracked_hashes.rs`, `logins_with_a_slash.rs`, `settings_found_by_grep.rs`, `windows_accounts.rs`,
`columns_of_a_log.rs`, `marks_after_an_at_sign.rs`, `codes_of_ads.rs`, `lost_paths.rs`, `sites_of_the_names.rs`,
`terminal_codes.rs`, `screens_of_tools.rs`, `nmap_scripts.rs`, `templates.rs`, `burp.rs`, `base64.rs`,
`text_in_lines.rs`, `logins_after_a_query.rs` e `bytes_in_a_log.rs`. A árvore abaixo é a prevista na decisão: a de hoje
está em [arquitetura](../contributing/architecture.md#camadas). Emendado (2026-12-30): os comandos que cuidam das listas
do repositório foram para um pacote próprio, o [`wlbr-lists`](#o-pacote-das-listas), e cada pacote tem as duas partes. A
decisão é a mesma.

## Contexto

O `wlbr` tem 1.260 linhas de produção (contadas no commit `0c068d79`, sem os blocos de teste). O tamanho não atrapalha.
O que atrapalha é a mistura:

- **O disco está na biblioteca.** `combine.rs`, `verify.rs`, `diff.rs` e `target_files.rs` leem ou gravam arquivos. Só
  a revisão impede que uma regra passe a fazer o mesmo.
- **O `main.rs` junta quatro assuntos** em 255 linhas: argumentos, mensagens, disco e uma regra do produto.
  `build_generated_files` decide quando gravar os cortes `-top1k` e `-top10k`, e nenhum teste unitário a alcança.
- **Um assunto depende de outro.** `target.rs` usa `generate::variations`, e por isso a lista do alvo depende do módulo
  que monta as listas públicas.

A saída óbvia é um segundo pacote só com as regras, um `wlbr-core`. Ela não compensa:

- **A fronteira já existe.** Um pacote com biblioteca e programa
  [já são duas crates](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html). O programa importa a
  biblioteca, e a biblioteca não tem como importar o programa. Falta pôr cada coisa do lado certo.
- **O segundo pacote também não barra o disco.** A biblioteca padrão
  [entra em toda crate](https://doc.rust-lang.org/reference/names/preludes.html) sem `no_std`, e `std::fs` continuaria
  ao alcance das regras.
- **O que ele daria a mais é pouco:** as regras não poderiam usar `anyhow` nem `clap`.
- **O que ele custaria:** um segundo manifesto, uma exceção no `deny.toml` e mais uma versão para o `just release`
  atualizar, que hoje só muda a do `wlbr` no `Cargo.lock`. A exceção viria porque o `deny.toml` recusa dependência sem
  versão definida, e uma por caminho
  [conta como tal](https://raw.githubusercontent.com/EmbarkStudios/cargo-deny/main/docs/src/checks/bans/cfg.md).

Um pacote só também é a escolha de algumas ferramentas maiores. O `bat` guarda o programa em
[`src/bin/bat`](https://github.com/sharkdp/bat/tree/master/src/bin/bat), e o `cargo-deny` tem
[um arquivo por subcomando](https://github.com/EmbarkStudios/cargo-deny/tree/main/src/cargo-deny). O que se copia
deles é o lugar dos arquivos, e não a biblioteca sem disco.

## Decisão

- **Cada pacote tem duas partes.** `src/` é a biblioteca e só tem regras: texto entra, dado sai, sem disco nem tela.
  `src/bin/wlbr/` é o programa: argumentos, leitura, gravação, mensagens e código de saída.
- **Cada comando tem dois arquivos com o mesmo nome.** A regra do comando X fica em `src/X.rs`, e o comando, em
  `src/bin/wlbr/X.rs`.
- **O programa chama as regras, e elas nunca o chamam.** Quando uma regra precisa de um arquivo, o programa o lê e
  passa o texto. Nenhuma `trait` é criada só para isso.
- **A regra de um comando não usa a de outro.** O que duas usam fica num módulo próprio, como `pii` e `variations`.

```text
crates/wlbr/src/
  lib.rs                                                     os módulos e as travas
  generate.rs  combine.rs  verify.rs  diff.rs  target.rs     a regra de cada comando
  target/  urls.rs  names.rs  sensitive_data.rs              as partes da regra do alvo
  pii.rs  terms.rs  variations.rs  text_decoding.rs          o que mais de um módulo usa
  bin/wlbr/
    main.rs  cli.rs                                          o despacho e os argumentos
    generate.rs  combine.rs  verify.rs  diff.rs  target.rs   o que cada comando lê, grava e diz
    text_files.rs                                            as pastas de listas: ler, comparar e gravar
```

### O pacote das listas

O programa publicado tinha cinco comandos, e quem está num teste só usa o `target`. O `generate`, o `verify` e o
`combine` leem as pastas deste repositório, e fora dele não têm o que ler. O `diff` compara qualquer lista com o
SecLists, mas a sobreposição é uma métrica de quem mantém as listas
([ADR-0014](0014-frameworks-has-one-list-per-technology-and-accepts-seclists-overlap.md)). Os quatro apareciam na ajuda
ao lado do que interessa num teste.

- **`crates/wlbr` é o que se publica,** e só tem o que se usa num teste.
- **`crates/wlbr-lists` tem os quatro,** com as regras e os testes deles e os testes que leem as listas do repositório.
  Ele importa do `wlbr` o que os dois usam, como `pii` e `variations`, e o contrário não compila.
- **Cada pacote tem as duas partes** desta decisão, com as mesmas travas.
- **O `wlbr-lists` não se publica:** tem `publish = false` e a versão fixa `0.0.0`, que o `just release` não precisa
  mudar.

O contexto acima recusa um segundo pacote só para as regras, e isso continua valendo. Este separa o que se publica do
que é interno. Ele custa mais um manifesto e a exceção no `deny.toml`, `allow-wildcard-paths`, que só aceita uma
dependência por caminho num pacote que não se publica.

Dois caminhos foram testados num projeto mínimo e descartados:

- **Um segundo programa no mesmo pacote:** o `cargo install` instala os dois.
- **O mesmo, desligado por `required-features`:** o `cargo install` instala só o `wlbr`, mas o `clippy` e os testes de
  hoje pulam o outro, e um erro nele passa.

### As travas

Elas entram no mesmo pull request que tira o disco da biblioteca, para ela não voltar a sujar. Quando esta decisão foi
escrita, nada disto tinha sido executado: vinha da documentação e do código das ferramentas. O passo 4 viu cada trava
recusar.

- **`clippy.toml`,** com `disallowed-methods` e `disallowed-types`, recusa disco, rede, ambiente, processo e relógio. A
  lista inclui `Path` e `PathBuf`, porque `Path::exists`
  [lê o disco](https://doc.rust-lang.org/std/path/struct.Path.html) sem citar `std::fs`.
- **`clippy::print_stdout` e `clippy::print_stderr`** recusam `println!`, `eprintln!` e parecidos. Uma escrita direta em
  `std::io::stdout()` escapa delas. Por isso `stdin`, `stdout` e `stderr`, de `std::io`, entram em `disallowed-methods`.
- **`forbid` no `lib.rs`** liga as quatro, também nos testes que moram na biblioteca, e impede um `#[allow]` ali
  dentro.

Três detalhes desligam ou quebram uma trava:

- O `clippy.toml` vale para o pacote inteiro, com o programa e os testes. As proibições ficam desligadas no
  `Cargo.toml` da raiz, e só o `lib.rs` as liga,
  [como no `ruff`](https://raw.githubusercontent.com/astral-sh/ruff/main/clippy.toml).
- O `forbid` não pode ir para o `Cargo.toml`. O `derive` do `clap` libera o grupo `clippy::style` inteiro
  [no código que gera](https://raw.githubusercontent.com/clap-rs/clap/master/clap_derive/src/derives/subcommand.rs), e
  liberar um grupo com um lint em `forbid` é um erro de compilação.
- Um caminho escrito errado no `clippy.toml`
  [só gera um aviso](https://raw.githubusercontent.com/rust-lang/rust-clippy/rust-1.100.0/clippy_config/src/types.rs),
  mesmo com `-D warnings`, e um erro no nome da crate, nem isso. Cada linha só vale depois de vista recusar um uso
  proibido.

### A ordem

Cada passo é uma issue, uma branch e um pull request, com `just check` verde. O commit que move não muda nada.

| # | Passo | O que muda |
| --- | --- | --- |
| 1 | Esta decisão, as páginas, o agente `architecture-reviewer` e as skills `refactor` e `add-command` | Documentação e o script que compara a saída do CLI |
| 2 | O programa em `src/bin/wlbr` | Um arquivo por comando, menos o `target`, que ganha o dele no passo 4. A regra dos cortes `-top1k` e `-top10k` vai para a biblioteca. `the_binary_never_embeds_list_files` passa a ler as subpastas de `src`, porque hoje quebra na primeira |
| 3 | `terms`, `variations` e `text_decoding` | `target`, `target_files` e `combine` deixam de importar `generate` |
| 4 | O disco fora da biblioteca, com as travas | `verify` e `diff` passam a dividir a leitura das pastas |
| 5 | Tipos no lugar de `bool` | `has_plural` e `is_literal`, de `HandwrittenTerm`, e o `true` solto que `derived_names` passa a `variations` |

As pastas das listas na raiz e o script do changelog ficam fora desta decisão.

A divisão de `target.rs` na pasta `target/` ainda não tem um lugar nessa ordem. Depois do passo 4, as regras já estão
separadas e protegidas, e a série pode parar sem deixar a `main` pela metade.

## Consequências

- Uma regra é testada com texto, sem pasta temporária. O código de um comando se acha pelo nome.
- A instalação não muda: o binário [tem o nome da pasta](https://doc.rust-lang.org/cargo/guide/project-layout.html),
  que continua `wlbr`. A trava do
  [ADR-0017](0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) também não, porque
  `crates/wlbr/Cargo.toml` fica onde está.
- São mais arquivos, e cada comando tem dois com o mesmo nome. Seguir o histórico de uma função passa por uma mudança
  de arquivo.
- As páginas que citam um arquivo movido mudam no mesmo pull request.
- O `clippy` recusa no hook de commit, no `just lint` e no CI. O `cargo build` aceita.

**O que nenhuma ferramenta garante,** nem depois do passo 4. Quem revisa confere:

- Um comando não tem uma regra dentro dele, e um arquivo tem um só motivo para mudar.
- Uma função nova passa pelo filtro de dado pessoal antes de gravar.
- Dentro da biblioteca, um assunto não usa outro, e nenhum usa `anyhow` ou `clap`.
- A biblioteca não usa uma função da biblioteca padrão que falta na lista. A proibição é
  [função por função](https://doc.rust-lang.org/clippy/lint_configuration.html#disallowed-methods), e não por módulo.
- O programa não usa a rede ([ADR-0018](0018-wlbr-does-not-collect-sites.md)).

## Rever quando

Alguém de fora precisar das regras como biblioteca, ou voltar uma dependência pesada, como a de rede, que valha isolar
num manifesto próprio. Com as regras já separadas, dar um pacote só a elas é quase só mover a pasta.
