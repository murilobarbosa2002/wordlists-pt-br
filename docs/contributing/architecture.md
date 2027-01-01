# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz está no [`README.md`](../../README.md), e como usar o
`wlbr`, em [a lista do alvo](../guide/target-list.md).

## O fluxo de dados

São dois programas, e nenhum usa a rede ([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)). O `wlbr`, em
`crates/wlbr`, é o que se publica, e só tem o comando de quem está num teste, o `target`. O `wlbr-lists`, em
`crates/wlbr-lists`, gera e confere as listas, e nunca sai do repositório
([ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)).

As listas públicas saem do que está no repositório. Cada comando do `wlbr-lists` lê e escreve arquivos, e um não conhece
o outro:

```text
generate   lists/content/ e lists/parameters/   as listas finais, a partir de vocabulary/
combine    lists/combined/directories.txt       lists/content/directories.txt, o raft e a do SecLists, sem repetir
```

`verify` e `diff` leem as listas e não escrevem nada. `lists/frameworks/` fica fora dessa linha: os arquivos são
escritos à mão e usados como estão, e só `verify` e `diff` os leem.

A lista de um alvo sai das URLs de quem testa. O `target` as lê e grava a lista fora do repositório
([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

## Quero mudar isto, abro aquilo

O teste de uma regra está no mesmo arquivo que ela. Cada programa é testado pelo comando inteiro, na pasta `tests` do
pacote dele, e os testes das listas do repositório ficam em `crates/wlbr-lists/tests`.

### O que vale para os dois programas

Os arquivos ficam em `crates/wlbr/src`, e o `wlbr-lists` os importa.

| Quero mudar | Abro |
| --- | --- |
| O que conta como dado pessoal | `pii.rs`: `contains_personal_data`, e `is_personal_data_in_curated_list`, a versão com folga para nomes compridos. A lista combinada usa a primeira. O `verify` e o `target`, a segunda. O aviso do `target` usa também `contains_document`, `contains_email` e `contains_token_in_curated_list`, para separar os tipos |
| O plural e as palavras que não têm plural | `variations.rs`: `pluralize` |
| As variações (hífen, sublinhado, `camelCase`, acento) | `variations.rs`: `variations`. Vale também para a lista do alvo |
| A quebra de linha de uma lista gravada | `terms.rs`: `to_file_content` |
| A partir de que tamanho um texto é um token | `pii.rs`: `SHORTEST_TOKEN`. Vale também para a lista do alvo |

### As listas do repositório

Os arquivos ficam em `crates/wlbr-lists/src`. Os de `bin/wlbr-lists/` são o programa, e um comando tem o mesmo nome da
regra dele: `bin/wlbr-lists/generate.rs` e `generate.rs`.

| Quero mudar | Abro |
| --- | --- |
| O que conta como termo em `vocabulary/sectors/`, `vocabulary/seeds/` e no `--list` do `diff` | `term_lines.rs`: `parse_terms`. O `combine` e o `seclists_terms`, de `diff.rs`, têm cada um a sua regra |
| As diretivas, como `#! no-plural` e `#! action`, e a frase de uma desconhecida | `directives.rs`. O que cada uma faz está em `generate.rs`: `parse_handwritten` |
| A ordem das listas geradas | `generate.rs`: `build_list` |
| Os cortes `-top1k` e `-top10k` | `generate.rs`: `CUTS`, com os limites, `versions_by_suffix`, para os que a lista alcança, e `unused_cuts`, para os que o `generate` apaga |
| A lista de primeira passada, e o tamanho dela | `generate.rs`: `build_first_pass` e `MOST_FIRST_PASS_TERMS`. Quem entra e quem fica de fora vem das diretivas `#! technology` e `#! action` |
| Que pasta gera que lista | `bin/wlbr-lists/generate.rs`: `build_generated_lists` |
| O nome ou o lugar de uma pasta de listas | `bin/wlbr-lists/repository.rs`. O texto de ajuda, em `cli.rs`, repete alguns, e `scripts/refactoring/cli_snapshot.py` repete as seis pastas |
| As fontes da lista combinada | `bin/wlbr-lists/combine.rs`: `build_combined_list` |
| O que a lista combinada descarta | `combine.rs`: `combine` |
| O que o `verify` recusa, e as frases dele | `verify.rs`: `find_problems`, para o conteúdo de um arquivo, com as frases em `Problem` e `LineProblem`, e `bin/wlbr-lists/text_files.rs`: `describe_folder_without_lists`, para a pasta sem nenhuma lista. A do caminho que ele não conhece está em `bin/wlbr-lists/verify.rs`: `find_problems_in_folders` |
| Que arquivos de uma pasta são lidos | `bin/wlbr-lists/text_files.rs`: `text_files_in`, para as fontes do `generate`, e `visit_text_files`, para o `verify`, o `diff` e a lista que sobra |
| O que o `generate --check` e o `combine --check` acusam | `bin/wlbr-lists/generate.rs`: `find_outdated`, para uma lista que falta ou difere e para um corte ou uma `-first-pass` que a lista não alcança mais, e `bin/wlbr-lists/combine.rs`: `run_combine_check`, para a que falta ou difere. `bin/wlbr-lists/text_files.rs`: `find_leftovers`, nos dois, para um `.txt` que o comando nunca gera |
| As pastas que o `verify` confere, e que regras valem em cada uma | `bin/wlbr-lists/repository.rs`: `LIST_FOLDERS`, com o `ListKind`, de `verify.rs`. Uma pasta desconhecida ou um `.txt` solto ao lado delas é achado em `bin/wlbr-lists/text_files.rs`: `entries_outside` |
| Quando um termo conta como já presente no SecLists | `diff.rs`: `as_compared`, usada por `compare` e por `seclists_terms` |
| Um argumento ou um texto de ajuda | `bin/wlbr-lists/cli.rs`: `Cli` e `Command` |
| A mensagem de sucesso ou o código de saída | A função `run_`, no arquivo do comando em `bin/wlbr-lists/`. O `1` de todo erro e o `0` de quem só grava ou mostra (`generate`, `combine` e `diff`) estão em `bin/wlbr-lists/main.rs`. As mensagens que mais de um comando diz, como a de um erro de leitura ou de gravação, estão em `bin/wlbr-lists/text_files.rs` |

### A lista do alvo

Os arquivos ficam em `crates/wlbr/src`. Os de `bin/wlbr/` são o programa.

| Quero mudar | Abro |
| --- | --- |
| Que nome entra na lista do alvo | `target.rs`: `clean_name`, os limites no começo do arquivo e `without_split_documents`, para um documento partido em dois pedaços da URL |
| A ordem da lista do alvo e as variações dela | `target.rs`: `to_list` e `derived_names` |
| Que URLs saem de uma linha de texto | `target/urls.rs`: `find_urls`. Ela junta o que outros arquivos acham: `urls_in_values`, em `target/values.rs`, a URL depois de um `=`; `path_of_a_rule`, em `target/robots.rs`, o caminho de um `Allow` ou `Disallow`; `path_in_columns`, em `target/columns_of_a_log.rs`, o caminho numa coluna de um log; e `addresses_on_the_screen_of_a_tool`, em `target/screens_of_tools.rs`, os caminhos da tela do `gobuster`, do `nmap`, do `nikto` e do `hydra`. O formulário do `hydra` vira uma query antes da leitura, em `with_the_form_of_hydra_as_a_query`, do mesmo arquivo. Um documento sozinho na linha é achado por `is_only_a_document`, em `pii.rs`. Os nomes de dentro da URL saem de `url_terms.rs`: `names_in` |
| Que URL o `target` manda conferir | `target.rs`: `what_to_check` e `find_sensitive_data`, com os nomes de senha em `is_a_password_name` e o login de um endereço em `has_a_login_before_a_host`, com um `+` na senha, em `has_a_login_with_a_plus`, e com um e-mail de usuário, em `has_a_login_with_an_email` e `has_an_email_and_a_password`, os quatro de `target/logins.rs`. O aviso de um usuário sem senha sai de `what_a_user_is`. `PASSWORD_MARKS` casa em qualquer parte do nome, `SHORT_PASSWORD_WORD`, só como palavra inteira, e `WORDS_THAT_CONTAIN_SENHA` não conta. O `@` que não é de um e-mail nem de uma conta, como o de `logo@2x.png` e o de `swiper@latest`, vira um `+` antes da busca, em `without_marks`, de `target/marks_after_an_at_sign.rs`. O código de um anúncio, como o valor de `gclid`, sai antes da busca de token e de telefone, em `without_codes_of_ads`, de `target/codes_of_ads.rs`, e os nomes dos parâmetros estão em `PARAMETERS_OF_ADS`. O texto do relato é montado em `bin/wlbr/target.rs`: `describe_reading_of`. A senha num campo colado a uma URL depois de um `=` é achada por `what_a_value_hides`, em `target/urls.rs` |
| O que conta como credencial vazada, em `endereço:usuário:senha` | `target/credentials.rs`: `address_before_a_credential`. Na ordem `usuário:senha:endereço`, `ends_with_a_credential`, e com o endereço no meio, `usuário:endereço:senha`, `ends_with_a_user`. Quem escolhe entre as duas é `read_after_a_colon`, em `target/urls.rs` |
| O que conta como linha de configuração, como `DB_PASSWORD=...` | `target/settings.rs`: `setting_in`. Quando o valor dela dá nomes, `target/urls.rs`: `value_of_a_setting` |
| O `arquivo:linha:` que sai do começo da linha, na saída do `grep` | `target/grep.rs`: `line_found_by_grep` |
| O que uma variável no lugar do site ou num pedaço dele, como `{{baseUrl}}` e `https://{sub}.loja.exemplo`, um parâmetro escrito na rota, como `:id`, e o `FUZZ` viram | `target/templates.rs`: `with_a_site_in_place_of_a_variable`, `segment_of_a_route` e `is_a_word_of_a_fuzzer`. Quem os chama é `text_to_read`, em `target/urls.rs`, e `clean_names_in` e `clean_name`, em `target.rs` |
| Os códigos de cor do terminal, que saem do texto antes da leitura | `target/terminal_codes.rs`: `without_terminal_codes` |
| O que se lê do XML do Burp, também antes da leitura: a requisição e a resposta, em base64 ou não, e o corpo que é pulado | `target/burp.rs`: `with_the_messages_of_burp`, com `decode_base64`, em `target/base64.rs`. Quem deixa esse XML passar numa pasta, mesmo com uma imagem, é `looks_like_text`, em `text_decoding.rs` |
| O acento que um log escreve como `\xC3\xA1` ou `\xE1`, também antes da leitura | `target/bytes_in_a_log.rs`: `with_the_letters_of_a_log`, com o que conta como requisição em `REQUEST`. O que ela deixa numa linha do `nmap` é desfeito por `with_the_letters`, em `target/nmap_scripts.rs` |
| As linhas que o XML do `nmap` traz numa só, o que conta como regra do `http-robots.txt` dele e o acento que ele escreve como `\xE1`, também antes da leitura | `target/nmap_scripts.rs`: `with_the_scripts_of_nmap_in_lines`, com `lines_with_the_rules` |
| Que linha conta como palavra que ficou de fora da tela do `ffuf`, e o que o relato diz dela | `target/screens_of_tools.rs`: `is_a_word_in_ffuf`, e `bin/wlbr/target.rs`: `describe_screens_of_ffuf` |
| Que nome sai da lista por vir de um segredo, e em que aviso a linha entra | `target/secrets.rs`: `secrets_in`, com `kind_of_a_name` para o nome de uma senha ou de uma chave, e `target/multipart.rs`: `FormPart`, para o campo de um formulário. As linhas de uma chave ou de um certificado são achadas por `lines_of_keys`, em `target/pem.rs`, e não dão nome. A senha antes do `@` com um sinal como `)` é achada por `passwords_with_a_sign`, em `target/logins.rs`. Onde a senha de um campo acaba, e se a aspa depois do `=` abre um texto, está em `value_of_a_field`, em `target/field_values.rs`. O que vem depois de um `:` num caminho e não tem a forma de uma rota é achado por `passwords_in_paths`, em `target/passwords_in_paths.rs`, com o que conta como rota em `starts_with_a_route`, e a senha entre vírgulas, por `secrets_between_commas`, em `target/secrets.rs`, e a de um CSV sem endereço, por `secrets_without_an_address`, no mesmo arquivo. Um hash, a senha que vem depois dele e a que vem depois de `?:` são achados por `cracked_hashes_in`, em `target/cracked_hashes.rs`, e o login com a senha numa coluna só, por `logins_in_one_column`, em `target/secrets.rs`, com o que conta como login em `password_of_a_login`, em `target/logins_with_a_slash.rs`, para `usuário/senha`, e em `account_with_a_password`, em `target/windows_accounts.rs`, para `DOMÍNIO\usuário:senha`. A senha de uma linha de configuração na saída do `grep` é achada por `password_of_a_setting_found_by_grep`, em `target/settings_found_by_grep.rs`, e o que conta como arquivo de configuração está em `is_a_config_file`, em `target/grep.rs`. A senha de um usuário que é um número, tomado pelo da linha do `grep`, é achada por `password_of_a_numeric_user`, em `target/numeric_users.rs`. A que vem depois de `usuário:endereço:`, por `passwords_of_leading_users`, em `target/leading_users.rs`, a de um usuário escrito com sinais, por `passwords_of_signed_users`, em `target/signed_users.rs`, e a que vem depois de um endereço com uma query, por `passwords_of_logins_after_a_query`, em `target/logins_after_a_query.rs`, com o que não pode ser um parâmetro sem valor em `gives_a_name_that_is_not_a_word`. O `;nome=valor` de um caminho está em `PARAMETER_OF_A_PATH`, em `target/credentials.rs`. Em `target.rs`, `count_names` compara as duas leituras, e `what_a_secret_is` escolhe o aviso |
| Os tipos de aviso, e qual vale numa linha com mais de um | `target.rs`: `SensitiveData`, em que a ordem das variantes é a da gravidade, da menor para a maior |
| A ordem dos avisos na tela, as frases deles e quantas linhas aparecem | `bin/wlbr/target.rs`: `WARNINGS_IN_ORDER` e `describe_warning` |
| Que caminho entre aspas conta como perdido | `target/lost_paths.rs` |
| Que site aparece no relato, e qual só é contado | `target/sites_of_the_names.rs`. O programa só recebe o nome dos que podem aparecer |
| O que o `--host` aceita e o que conta como subdomínio | `target/sites.rs`: `Site` |
| Que nomes o `--max` tira | `target.rs`: `build_target_lists` |
| Que arquivos o `target` lê, e o que ele pula numa pasta | `bin/wlbr/target/sources.rs`: `visit_sources` |
| Onde o `target` pode gravar | `bin/wlbr/target.rs`: `choose_files` |
| A codificação do arquivo de URLs, e o que conta como texto | `text_decoding.rs`: `decode_file` e `looks_like_text` |
| Um argumento ou um texto de ajuda | `bin/wlbr/cli.rs`: `Cli` e `Command` |
| O código de saída, e as frases de um erro de leitura | `bin/wlbr/main.rs`, para o código, e `bin/wlbr/messages.rs`, para as frases. A de um erro de gravação está em `bin/wlbr/target.rs`: `write_new_file` |

Uma mudança no plural, nas variações, nas diretivas, na ordem, nas fontes ou no filtro de dado pessoal pode mudar uma
lista gerada. Refaça-as como em [listas](lists.md#o-que-é-escrito-à-mão-e-o-que-é-gerado). O plural e as variações mudam
também a lista do alvo.

## Camadas

A direção é uma só: o programa usa as regras, e uma regra não usa o programa, o disco nem a tela. O porquê, as travas e
a ordem da mudança estão no [ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md).

### Hoje

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Regras | A biblioteca de cada pacote, em `src/`: a regra de cada comando (`target`, no `wlbr`, e `generate`, `combine`, `verify` e `diff`, no `wlbr-lists`) e o que mais de um módulo usa: no `wlbr`, se o `target` também usa, e no `wlbr-lists`, se só os comandos das listas usam | A biblioteca padrão, sem disco, tela, rede, ambiente nem relógio, e as crates de dados (`regex`, `url`, `percent-encoding`, `unicode-normalization`) |
| Programa | `bin/wlbr/` e `bin/wlbr-lists/`: `main.rs` (o despacho), `cli.rs` (os argumentos) e um arquivo para cada comando, com o que ele lê, grava e diz. No `wlbr`, também `target/sources.rs` (ler os arquivos do teste) e `messages.rs` (as frases de um erro de leitura). No `wlbr-lists`, também `repository.rs` (onde cada lista fica) e `text_files.rs` (ler as pastas de listas, comparar, gravar e apagar uma lista, com as frases) | Tudo |

A biblioteca não consegue importar o programa, porque os dois são crates diferentes. O `wlbr-lists` depende do `wlbr`, e
o compilador recusa o contrário. E o `clippy` recusa o disco, a tela, a rede, o ambiente e o relógio nas duas
bibliotecas:

- Cada `lib.rs` liga cinco lints com `forbid`, e nenhum `#[allow]` da biblioteca os desliga. Dois leem a lista do
  `clippy.toml`, e três recusam `println!`, `eprintln!`, `dbg!` e parecidos.
- Quem recusa é o `just lint`, o hook de commit e o CI. O `cargo build` aceita.
- A lista é função por função: uma função nova da biblioteca padrão ou de uma crate passa até entrar nela. **Ao
  acrescentar uma linha,** use o que ela proíbe num arquivo da biblioteca e veja o `just lint` recusar. Um caminho escrito
  errado só gera um aviso, e o lint continua verde.
- Um `println!` dentro de uma `macro_rules!` da própria biblioteca também passa. Ela não tem nenhuma hoje.

A regra de um comando também não usa a de outro, e isso só a revisão confere. O que mais de um módulo usa fica num
módulo próprio: `pii`, `terms`, `variations` e `text_decoding`, no `wlbr`, e `directives` e `term_lines`, no
`wlbr-lists`.

As frases de abrir, procurar e ler, e a função `exists`, estão nos dois programas. A biblioteca não pode tê-las, porque
são a mensagem de um comando e uma leitura do disco, e quem pede para mudar a de um não é quem usa o outro.

### Para onde vai

Os cinco passos do ADR-0019 estão feitos. Falta dividir o resto do `target.rs`, sem data marcada: a leitura da linha já
está em `target/urls.rs`, o log em colunas, em `target/columns_of_a_log.rs`, a escolha do site, em `target/sites.rs`, a
credencial vazada, em `target/credentials.rs`, a linha de configuração, em `target/settings.rs`, a saída do `grep`, em
`target/grep.rs`, a URL depois de um `=`, em `target/values.rs`, a regra do `robots.txt`, em `target/robots.rs`, o `@`
que não é de uma conta, em `target/marks_after_an_at_sign.rs`, o código de um anúncio, em `target/codes_of_ads.rs`, a
letra que um log escreve em bytes, em `target/bytes_in_a_log.rs`, o caminho entre aspas que não deu nome, em
`target/lost_paths.rs`, os sites de onde vieram os nomes, em `target/sites_of_the_names.rs`, os códigos de cor do
terminal, em `target/terminal_codes.rs`, a tela das ferramentas, em `target/screens_of_tools.rs`, as mensagens do XML do
Burp, em `target/burp.rs`, com o `target/base64.rs`, o número da linha do arquivo num texto que ganhou linhas, em
`target/text_in_lines.rs`, os scripts do `nmap`, com o `robots.txt` e o XML, em `target/nmap_scripts.rs`, a variável no
lugar do site e o parâmetro escrito na rota, em `target/templates.rs`, a trava contra segredo, em `target/secrets.rs`,
`target/field_values.rs`, `target/numeric_users.rs`, `target/leading_users.rs`, `target/signed_users.rs`,
`target/passwords_in_paths.rs`, `target/cracked_hashes.rs`, `target/logins_after_a_query.rs`,
`target/logins_with_a_slash.rs`, `target/windows_accounts.rs`, `target/settings_found_by_grep.rs`,
`target/multipart.rs`, `target/pem.rs` e `target/logins.rs`, e faltam `names.rs` e `sensitive_data.rs`, com o
`url_terms.rs`. O pull request que mover algo corrige a tabela de ["quero mudar isto"](#quero-mudar-isto-abro-aquilo).

A regra nasce na biblioteca, mesmo que só o programa a chame. O disco e as mensagens ficam no arquivo do comando, em
`bin/wlbr/` ou em `bin/wlbr-lists/`. Um comando que só serve a quem mantém as listas entra no `wlbr-lists`: o `wlbr` só
tem o que se usa num teste, e um teste, em `crates/wlbr/tests/cli.rs`, recusa outro comando nele.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (este texto é dado pessoal, este termo passa nas regras de corte, esta lista
   está bem formada) é uma função pura, na biblioteca. Exemplos: `contains_personal_data`, `pluralize`.
2. **Um efeito** (disco, tela) fica no programa, no arquivo do comando, e chama essa função. Ele recebe como argumento
   aquilo de que depende, como a pasta raiz, para um teste trocar por uma pasta temporária.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para o próximo comando.

Dado de fora é validado na entrada e vira um tipo: uma URL do teste vira `Url`, e o resto do código confia nela. O
formato de uma linha de lista é conferido pelo `verify`.

## Onde fica o estado

É a escolha mais difícil de desfazer.

| O quê | Onde | No Git? |
| --- | --- | --- |
| Termos escritos à mão | `vocabulary/sectors/`, `vocabulary/seeds/` e `lists/frameworks/` | Sim. É a fonte da verdade |
| Listas de outros projetos | `third-party/`, com o hash em `SHA256SUMS` | Sim, sem alteração. Um teste compara o hash |
| As listas finais | `lists/content/`, `lists/parameters/` e `lists/combined/` | Sim, mas **geradas**: ninguém as edita |
| O que mudou | `docs/releases/` | Sim. O `CHANGELOG.md` é gerado a partir dela |

O que pode ser calculado a partir de outra coisa não é guardado à mão. As listas finais são derivadas, e o CI falha se
elas não batem com o que os comandos produziriam (`wlbr-lists generate --check` e `wlbr-lists combine --check`).

O `wlbr-lists` lê as listas do disco, e nenhum binário embute uma, para o código continuar MIT ao lado de uma lista GPL.
Um teste recusa `include_str!` e parecidos nos dois pacotes.

## Arquivos grandes

O maior arquivo é o `target.rs`, com a limpeza dos nomes e o aviso de dado sensível. O destino dele é
a pasta `target/`, como está [acima](#para-onde-vai).

- Comportamento novo nasce no seu próprio módulo, e quem já existe recebe a chamada.
- O `main.rs` só despacha: um comando novo ganha o arquivo dele.
- A divisão de um arquivo tem a issue dela. Não adiante um pedaço numa issue de outro assunto.
- Mova primeiro e mude depois, em commits separados ([testes](testing.md#refatorar-com-segurança)).
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. A biblioteca continua
sem entrada nem saída: se a regra nova precisa de um arquivo, quem o lê é o programa.
