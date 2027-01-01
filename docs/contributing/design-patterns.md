# Design patterns

Parta do problema. Se nenhuma linha desta página descreve o seu, escreva a função simples.

O nome de um padrão ajuda a conversar, mas não justifica código. O
[catálogo de padrões do Rust](https://rust-unofficial.github.io/patterns/patterns/index.html) avisa que os recursos da
linguagem dispensam muitos deles, e que padrão demais só acrescenta complexidade.

Os arquivos citados são os de hoje. O destino do `target.rs` está em [arquitetura](architecture.md), e quem move uma
função corrige o caminho aqui no mesmo pull request.

## Por problema

| Problema | Padrão | Neste código |
| --- | --- | --- |
| Uma decisão que não precisa de disco nem de tela | Função pura | `contains_personal_data`, `pluralize`, `build_target_lists` |
| Um processamento em etapas | Linha de montagem: cada etapa lê e escreve arquivos | `generate` e `combine` |
| Dado que pode ser calculado | Derivado: calculado, nunca guardado à mão | As listas em `lists/content/`, `lists/parameters/` e `lists/combined/`, e o `CHANGELOG.md` |
| Garantir que o derivado está em dia | Comparar o que está no Git com o que seria gerado | `wlbr-lists generate --check`, `wlbr-lists combine --check` e `just changelog-check`, no CI |
| Uma entrada que pode conter dado pessoal | Filtro antes de qualquer escrita. Na lista combinada, sai a linha inteira. Na do alvo, só o pedaço | `contains_personal_data` no `combine`, e `clean_name` no `target` |
| Um texto de fora que o resto do código vai usar | [Analise, não valide](#analise-não-valide): a entrada vira um tipo | `parse_url` devolve `Option<Url>`, e `names_in` só aceita `&Url` |
| Uma propriedade que vale para qualquer entrada | Teste de propriedades | Todo CPF válido é detectado, e todo caminho da lista do alvo cabe numa URL (`proptest`) |
| Um comportamento por arquivo de dados | Uma linha de diretiva no próprio arquivo | `#! no-plural` e `#! literal` nas listas manuais |
| Um arquivo de terceiros que não pode mudar | O hash gravado ao lado, comparado por um teste | `third-party/SHA256SUMS` e `tests/third_party.rs` |
| Um índice escrito à mão que precisa citar todos os arquivos | Um teste compara o índice com a pasta | `tests/frameworks.rs`, com `lists/frameworks/README.md` e `docs/framework-sources.md` |
| Uma lista em que a ordem importa | Uma função só decide a ordem: primeiro o que foi escrito ou lido, depois as variações | `build_list`, em `generate.rs`, e `to_list`, em `target.rs` |

## Antes de criar uma `trait`

Fique com a primeira opção que resolve:

1. **Uma função pura.**
2. **Um `enum` com `match`,** quando os casos são conhecidos. Com um caso novo, o código [não
   compila](https://doc.rust-lang.org/book/ch06-02-match.html) até cada `match` tratá-lo. Um `==` e uma tabela não
   avisam: ao mexer em `TermKind`, procure também `clean_name`, `clean_names_in`, `derived_names`,
   `is_a_split_document` e `build_target_lists`, em `target.rs`, `names_of_a_path`, em `target/lost_paths.rs`, e
   `build_generated_lists`, em `bin/wlbr-lists/generate.rs`. Ao mexer em `SensitiveData`, procure `WARNINGS_IN_ORDER`,
   em `bin/wlbr/target.rs`, e a lista de avisos de `tests/reading.rs`: sem elas, um tipo novo é achado e nunca aparece.
3. **Um passo recebido como parâmetro,** com `impl Fn`, como em `has_number`, em `pii.rs`.
4. **Uma `trait` da biblioteca padrão,** como `Iterator`, `TryFrom` ou `Display`.
5. **Uma `trait` nossa,** só com duas implementações reais e uma função genérica que receba as duas. Sem essa função, a
   `trait` [não faz nada que um método comum não faça](https://matklad.github.io/2020/08/15/concrete-abstraction.html).
   Com ela, não é preciso esperar a terceira ocorrência que o [estilo](code-style.md#compartilhar) pede. Hoje não há
   nenhuma.

## Analise, não valide

Uma função que confere e devolve `bool` joga fora o que descobriu, e quem vem depois confere de novo ou confia. Uma
função que devolve um tipo guarda a prova
([Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/)).

- **Converta uma vez, na entrada.** `parse_url`, em `url_terms.rs`, devolve `Option<Url>`. Depois dela, `names_in`,
  `page_key` e `find_sensitive_data` recebem `&Url` e nenhuma confere o endereço de novo.
- **Confira tudo antes de agir.** `create_target_lists`, em `bin/wlbr/target.rs`, recusa o destino ruim e a entrada sem
  nomes antes de gravar o primeiro arquivo.
- **Não dê um tipo a um palpite.** `contains_personal_data` continua devolvendo `bool`. O filtro
  [erra](security.md#pontos-fracos-conhecidos), e um tipo "texto limpo" prometeria uma certeza que ele não tem.

### Newtype

Um newtype é uma `struct` com um campo só, privado, criada por uma função que garante a regra. Ele
[não custa nada na execução](https://rust-unofficial.github.io/patterns/patterns/behavioural/newtype.html).

- **Crie um** quando o valor tem uma regra que o tipo de baixo não mostra.
- **Não crie** para um termo de lista, que é só texto: sobrariam métodos de repasse.
- **Dê acesso por um método com nome,** como `as_str` ou `contains`, e não por
  [`Deref`](https://rust-unofficial.github.io/patterns/anti_patterns/deref.html), que abre todos os métodos do tipo de
  dentro.

Hoje o código tem um: `Site`, em `target/sites.rs`, um domínio ou IP que `Site::parse` já conferiu. O `compare` ganharia
com outro, mas é só uma sugestão:

| Hoje | O que passa sem aviso | O tipo que resolve |
| --- | --- | --- |
| `compare`, em `diff.rs`, recebe um `HashSet<String>` | Um conjunto que não veio de `seclists_terms`, com maiúsculas ou com `/` no começo, e a contagem sai errada | Um newtype do conjunto inteiro, criado por uma função que normaliza cada termo |

Um argumento ou um campo que diz um entre poucos casos é um `enum`, e não um `bool`, que o `clippy` recusa nos dois:

- **`Plural`, em `variations.rs`:** `variations(name, kind, Plural::Add)` diz o que um `true` esconderia.
- **`Expansion`, em `generate.rs`:** um termo escrito à mão é literal, ou ganha variações com ou sem plural. Dois `bool`
  dariam uma quarta combinação, a do literal com plural, que não quer dizer nada.

## Os padrões clássicos

São os do livro *Design Patterns*, conhecido como GoF. A maioria já vem pronta na linguagem: use a forma da segunda
coluna, sem criar uma `struct` ou uma `trait` com o nome do padrão. O link explica a forma em Rust. Em Decorator, Chain
of Responsibility e Factory Method, a ligação com o nome do padrão é nossa, e não do link.

| Padrão | O que vira em Rust | Neste código |
| --- | --- | --- |
| Strategy | [Uma função ou closure como parâmetro](https://rust-unofficial.github.io/patterns/patterns/behavioural/strategy.html). Com casos fixos, um `match` | `has_number`, em `pii.rs`, recebe a regra que aplica a cada número. `variations`, em `variations.rs`, escolhe pelo `TermKind` |
| Command | [Um `enum` de subcomandos e um `match`](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) | `Command`, em `cli.rs`, e `run`, em `main.rs`. Um comando novo é uma variante, um braço do `match` e um arquivo. Sem `trait` com `execute`: o `wlbr` não enfileira nem desfaz nada |
| Iterator | [Adaptadores em cadeia](https://doc.rust-lang.org/book/ch13-02-iterators.html) | `combine`, em `combine.rs`. Com vários acumuladores, o `for` se lê melhor, como em `count_names` |
| Decorator | [Um adaptador em volta de outro iterador](https://doc.rust-lang.org/std/iter/index.html) | Cada `.filter(...)` de `combine`. Um filtro a mais é uma linha a mais, com uma função que tem nome |
| Adapter | Uma função pura que converte o formato de fora no nosso | `decode_file`, em `text_decoding.rs`: UTF-8, UTF-16 e Latin-1 viram `String`, e a regra só conhece texto |
| Facade | O que o módulo deixa `pub` | `target.rs` só expõe `count_names`, `build_target_lists`, os tipos que elas usam e os módulos `sites`, `lost_paths` e `sites_of_the_names`. Não use `pub use` para isso: num código que não é publicado como biblioteca, ele só [cria dois caminhos para o mesmo item](https://rust-analyzer.github.io/book/contributing/style.html) |
| Chain of Responsibility | Uma sequência de `if` com saída cedo, ou [`find_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) | `pluralize`, em `variations.rs`: a primeira regra que serve responde. Uma regra nova tem de entrar na ordem certa |
| Factory Method | [Uma função associada ao tipo](https://rust-lang.github.io/api-guidelines/predictability.html#c-ctor), como `new`, ou `TryFrom` quando a conversão pode falhar | `Site::parse`, em `target/sites.rs`. A função livre `parse_handwritten`, em `generate.rs`, faz o mesmo papel: cria os `HandwrittenTerm` a partir do texto |
| State | Um `enum` com os estados e uma função que devolve o próximo. O livro do Rust mostra também [um tipo por estado](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html) | `FormPart`, em `target/multipart.rs`: `next` recebe a linha e diz em que parte do formulário a leitura está. Só serve a um formato que ocupa várias linhas |
| Singleton | [`LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html), só para uma constante | As regex de `pii.rs`, de `target.rs` e, em `target/`, as de `burp.rs`, `bytes_in_a_log.rs`, `codes_of_ads.rs`, `cracked_hashes.rs`, `field_values.rs`, `grep.rs`, `leading_users.rs`, `logins.rs`, `logins_after_a_query.rs`, `logins_with_a_slash.rs`, `lost_paths.rs`, `marks_after_an_at_sign.rs`, `multipart.rs`, `nmap_scripts.rs`, `numeric_users.rs`, `passwords_in_paths.rs`, `pem.rs`, `robots.rs`, `screens_of_tools.rs`, `secrets.rs`, `settings.rs`, `settings_found_by_grep.rs`, `signed_users.rs`, `templates.rs`, `terminal_codes.rs`, `urls.rs`, `values.rs` e `windows_accounts.rs`. A pasta raiz é um argumento (`root: &Path`), nunca um `static` |

Estes dois não entram hoje:

| Padrão | Por que não | O que fazer se o problema aparecer |
| --- | --- | --- |
| Builder | Nossas `struct` têm poucos campos. Basta o literal com os nomes, como em `TargetLists`, ou o `Default`, como em `TextReport`. O que usamos é o da biblioteca padrão: `OpenOptions`, em `write_new_file` | Criar um só com [muitos campos opcionais ou uma construção com efeito](https://rust-lang.github.io/api-guidelines/type-safety.html) |
| Template Method | [Rust não tem herança de `struct`](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html) | Uma função para a parte comum, que recebe pronto o que varia. Não uma `trait` com método padrão só para dividir código |

Os comandos `generate` e `combine`, em `bin/wlbr-lists/`, parecem pedir um Template Method, porque os dois geram,
comparam ou gravam e avisam. O que têm em comum coube em `text_files.rs`: `is_in_sync` compara uma lista com o texto
esperado, `write_list` a grava, com a pasta dela, `find_leftovers` acha a que sobrou, e as mensagens iguais saem de
`describe_written`, `describe_outdated` e `describe_leftovers`. O resto é de cada um.

## Quando não usar

- **Estado global mutável:** esconde uma dependência e vaza entre testes. Uma regex compilada uma vez (`LazyLock`) é
  constante, não estado, e pode ficar. O lint `unsafe_code` barra o uso de um `static mut`, mas não um `static` com
  `Mutex`: quem pega é a revisão.
- **Um cache:** só com uma medição, e com a regra que o esvazia no mesmo lugar.
- **`async` onde não há espera:** o `wlbr` não usa a rede, então todo o código é comum.
- **Uma opção de linha de comando para cada detalhe:** um corte que ninguém pediu para mudar é uma constante com nome,
  como `CUTS`.

Um padrão que não está aqui e que vai limitar o código seguinte, ou um segundo para um problema desta página, precisa de
um [ADR](../adr/README.md).
