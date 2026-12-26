# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz, e como usar o CLI, está no
[`README.md`](../../README.md).

## O fluxo de dados

O `wlbr` tem dois caminhos, e nenhum usa a rede ([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)).

As listas públicas saem do que está no repositório. Cada comando lê e escreve arquivos, e um não conhece o outro:

```text
generate   content/ e parameters/    as listas finais, a partir de sectors/ e seeds/
combine    combined/directories.txt  content/directories.txt, o raft e a lista do SecLists, sem repetir
```

`verify` e `diff` leem as listas e não escrevem nada. `frameworks/` fica fora dessa linha: os arquivos são escritos à
mão e usados como estão, e só `verify`, `diff` e os testes os leem.

A lista de um alvo sai das URLs de quem testa. O `target` as lê e grava a lista fora do repositório
([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

## Quero mudar isto, abro aquilo

Os arquivos são os de hoje, em `crates/wlbr/src`. Os de `bin/wlbr/` são o programa, e um comando tem o mesmo nome da
regra dele: `bin/wlbr/generate.rs` e `generate.rs`. O teste de uma regra está no mesmo arquivo que ela. O programa e
`target_files.rs` são testados pelo comando inteiro, em `crates/wlbr/tests`.

| Quero mudar | Abro |
| --- | --- |
| O que conta como dado pessoal | `pii.rs`: `contains_personal_data`, e `is_personal_data_in_curated_list`, a versão com folga para nomes compridos. A lista combinada usa a primeira. O `verify` e o `target`, a segunda. O aviso de documento ou e-mail do `target` usa também `contains_document_or_email` |
| O plural e as palavras que não têm plural | `variations.rs`: `pluralize` |
| As variações (hífen, sublinhado, `camelCase`, acento) | `variations.rs`: `variations`. Vale também para a lista do alvo |
| O que conta como termo em `sectors/`, `seeds/` e no `--list` do `diff` | `terms.rs`: `parse_terms`. O `combine` e a leitura do SecLists, em `read_terms_in_folder`, têm cada um a sua regra |
| A quebra de linha de uma lista gravada | `terms.rs`: `to_file_content` |
| As diretivas `#! no-plural` e `#! literal` | `generate.rs`: `parse_handwritten` |
| A ordem das listas geradas | `generate.rs`: `build_list` |
| Os cortes `-top1k` e `-top10k` | `generate.rs`: `versions_by_suffix`, e os dois limites no começo do arquivo |
| Que pasta gera que lista | `bin/wlbr/generate.rs`: `build_generated_files` |
| As fontes da lista combinada e o que ela descarta | `combine.rs`: `SOURCES_IN_ORDER` e `combine` |
| O que o `verify` recusa, e as frases dele | `verify.rs`: `find_problems`, para o conteúdo de um arquivo, e `find_problems_in_folders`, para a pasta que falta ou não tem lista |
| As pastas que o `verify` confere | `bin/wlbr/verify.rs`: `run_verify` |
| Quando um termo conta como já presente no SecLists | `diff.rs`: `compare` e `read_terms_in_folder`. As duas normalizam o termo e têm de mudar juntas |
| Que nome entra na lista do alvo | `target.rs`: `clean_name` e os limites no começo do arquivo |
| A ordem da lista do alvo e as variações dela | `target.rs`: `to_list` e `derived_names` |
| Que linha de texto é lida como URL | `target.rs`: `find_url`. Os nomes de dentro da URL saem de `url_terms.rs`: `names_in` |
| Que URL o `target` manda conferir | `target.rs`: `find_sensitive_data`. O texto do aviso está em `target_files.rs`: `describe` |
| Onde o `target` pode ler e gravar | `target_files.rs`: `choose_files` e `read_urls` |
| A codificação do arquivo de URLs | `text_decoding.rs`: `decode_file` |
| Um argumento ou um texto de ajuda | `bin/wlbr/cli.rs`: `Cli` e `Command` |
| A mensagem de sucesso ou o código de saída dos outros comandos | A função `run_`, no arquivo do comando em `bin/wlbr/`. O código do `diff` e o `1` de todo erro estão em `bin/wlbr/main.rs`. A mensagem de um erro de leitura ou de gravação está na função que lê ou grava |

Uma mudança no plural, nas variações, nas diretivas, na ordem, nas fontes ou no filtro de dado pessoal pode mudar uma
lista gerada. Refaça-as como em [listas](lists.md#o-que-é-escrito-à-mão-e-o-que-é-gerado). O plural e as variações mudam
também a lista do alvo.

## Camadas

A direção é uma só: o programa usa as regras, e uma regra não usa o programa, o disco nem a tela. O porquê, as travas e
a ordem da mudança estão no [ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md).
O programa já tem a pasta dele, e a biblioteca ainda guarda parte do disco.

### Hoje

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Núcleo puro | `pii`, `terms`, `variations`, `text_decoding`, `url_terms`, `generate`, `target` e as funções `combine`, `find_problems` e `compare` | A biblioteca padrão, sem disco, tela, ambiente nem relógio, e as crates de dados (`regex`, `url`, `percent-encoding`, `unicode-normalization`) |
| Efeitos | O resto de `combine`, `verify`, `diff` e `target_files`, que lê e grava arquivos | O núcleo e `anyhow` |
| Programa | `bin/wlbr/`: `main.rs` (o despacho e o `target`), `cli.rs` (os argumentos) e um arquivo para cada um dos outros comandos, com as mensagens e, menos no `diff`, o código de saída. O do `generate` lê e grava as listas, e o do `diff` lê o `--list` | Tudo |

A biblioteca não consegue importar o programa, porque os dois são crates diferentes. Entre os módulos da biblioteca, o
compilador não impede nada. Quem revisa procura, num módulo puro ou numa função pura de um módulo de efeito: um `use` de
um módulo de efeito, `std::fs`, `println!` e `Path::exists`, que lê o disco sem citar `std::fs`.

A regra de um comando também não usa a de outro. O que mais de um módulo usa fica num módulo próprio: `pii`, `terms`,
`variations` e `text_decoding`.

### Para onde vai

O número é o do passo no ADR-0019. O pull request que faz o passo corrige esta tabela, a de cima e a de
["quero mudar isto"](#quero-mudar-isto-abro-aquilo).

| Passo | Sai de | Vai para |
| --- | --- | --- |
| 4 | `combine.rs` (`COMBINED_LIST`, `SOURCES_IN_ORDER`, `render`, `write_combined`, `is_in_sync`) e `target_files.rs` | `bin/wlbr/combine.rs` e `bin/wlbr/target.rs` |
| 4 | `verify.rs` (`find_problems_in_folders`) e `diff.rs` (`read_terms_in_folder`) | `bin/wlbr/verify.rs` e `bin/wlbr/diff.rs`, com a leitura das pastas, comum aos dois, em `bin/wlbr/text_files.rs`. A parte de `read_terms_in_folder` que normaliza o termo é regra e fica em `diff.rs`, na biblioteca |
| Sem passo marcado | `target.rs` e `url_terms.rs` | `target.rs` e a pasta `target/` (`urls.rs`, `names.rs` e `sensitive_data.rs`) |

Até lá, código novo já segue ["onde fica uma regra"](#onde-fica-uma-regra). A regra nasce pura na biblioteca, mesmo que
só o programa a chame. O disco e as mensagens ficam no arquivo do comando, em `bin/wlbr/`.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (este texto é dado pessoal, este termo passa nas regras de corte, esta lista
   está bem formada) é uma função pura no núcleo. Exemplos: `contains_personal_data`, `pluralize`.
2. **Um efeito** (disco) é um módulo que chama essa função. Ele recebe como argumento aquilo de que depende, como a
   pasta raiz, para um teste trocar por uma pasta temporária.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para o próximo comando.

Dado de fora é validado na entrada e vira um tipo: uma URL do teste vira `Url`, e o resto do código confia nela. O
formato de uma linha de lista é conferido pelo `verify`.

## Onde fica o estado

É a escolha mais difícil de desfazer.

| O quê | Onde | No Git? |
| --- | --- | --- |
| Termos escritos à mão | `sectors/`, `seeds/` e `frameworks/` | Sim. É a fonte da verdade |
| Listas de outros projetos | `third-party/`, com o hash em `SHA256SUMS` | Sim, sem alteração. Um teste compara o hash |
| As listas finais | `content/`, `parameters/` e `combined/` | Sim, mas **geradas**: ninguém as edita |
| O que mudou | `docs/releases/` | Sim. O `CHANGELOG.md` é gerado a partir dela |

O que pode ser calculado a partir de outra coisa não é guardado à mão. As listas finais são derivadas, e o CI falha se
elas não batem com o que os comandos produziriam (`wlbr generate --check` e `wlbr combine --check`).

O binário nunca embute uma lista: ele as lê do disco, para o código continuar MIT ao lado de uma lista GPL. Um teste
recusa `include_str!` e parecidos.

## Arquivos grandes

O maior arquivo é o `target.rs`, com a leitura da linha, a limpeza dos nomes e o aviso de dado sensível. O destino dele é
a pasta `target/`, na [tabela acima](#para-onde-vai).

- Comportamento novo nasce no seu próprio módulo, e quem já existe recebe a chamada.
- O `main.rs` só despacha: um comando novo ganha o arquivo dele.
- A divisão de um arquivo tem a issue dela. Não adiante um pedaço numa issue de outro assunto.
- Mova primeiro e mude depois, em commits separados ([testes](testing.md#refatorar-com-segurança)).
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. O núcleo continua
sem entrada nem saída: se o módulo novo precisa de disco, a parte de efeito fica em outro módulo.
