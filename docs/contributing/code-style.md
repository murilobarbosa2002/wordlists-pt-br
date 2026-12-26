# Estilo de código

O `rustfmt` e o `clippy` (nível `pedantic`, sem avisos) cuidam da forma. Esta página trata do que eles não veem. Ela
é para código novo: não reescreva uma linha que ninguém pediu para mudar só para segui-la.

## Idioma

- **Nomes de arquivo, pasta, módulo, função, tipo e variável em inglês.** O que o usuário lê (mensagens do CLI,
  documentação, commits, issues, pull requests) é em português.
- **O código não tem comentários.** Nem `//`, nem `///`, nem `//!`, nem `#` ou docstring no Python. O nome e o teste
  explicam. Se um trecho precisa de um comentário para ser entendido, mude o nome ou separe a função. O motivo de um
  `#[allow]` vai no próprio atributo:
  `#[allow(clippy::cast_precision_loss, reason = "contagens pequenas cabem em f64")]`.
- **A ajuda do CLI vai no atributo do `clap`,** e não em `///`: `#[command(about = "...")]` e `#[arg(help = "...")]`,
  como no comando `combine`.
- Arquivos de configuração (workflows, TOML, `justfile`) podem ter uma linha explicando um porquê que não é óbvio, como
  a escolha de um runner do CI.

## Nomes

- Palavras inteiras: `workspace`, não `ws`; `error`, não `e`. Aceitos: siglas do domínio (`pii`, `cpf`, `cnpj`),
  `index` num laço curto e `n` numa contagem de uma linha.
- Um booleano se lê como uma afirmação: `is_valid`, `contains_personal_data`, `has_rules`.
- Uma função diz o que faz e o que devolve: `find_untranslated_terms`, não `process_data`.
- Uma unidade vai no nome: `pause_ms`, `size_bytes`.
- Arquivos têm o nome do que contêm. `helpers`, `utils`, `common` e `misc` não existem.

## Literais

- Um valor com significado tem nome e lugar: `const MAX_WORDS: usize = 5`. Os que o usuário ajusta são uma opção do
  comando.
- Estados e tipos são um `enum`, não uma string solta. Um `match` cobre todos os casos, sem `_ =>` que engula um estado
  novo.
- Um texto que uma pessoa lê vem de um lugar só e nenhuma decisão é tomada comparando-o.

## Tipos

- Nada de `unsafe`: o lint do workspace o proíbe.
- Nada de `unwrap` nem `expect` fora dos testes. Um erro sobe com `?` e `anyhow::Context`. A única exceção é compilar
  uma regex fixa dentro de um `LazyLock`: ela só falha se o código estiver errado, e qualquer teste mostra.
- Não use `as` para calar o compilador. Uma conversão que pode perder valor usa `try_from`; quando não há como
  evitar, o `#[allow]` carrega o `reason`.
- Uma forma tem uma declaração. Importe-a; não a escreva de novo.
- Estados que se excluem são um `enum` com dados, não um conjunto de campos `Option`.

## Funções

- Um nível de detalhe por função. Saia cedo em vez de aninhar.
- Mais de quatro parâmetros viram uma `struct` com nomes.
- Um booleano que escolhe entre dois trabalhos vira duas funções. Se ele é um dado, vira um `enum`, porque um `true`
  solto na chamada não diz o que liga ([princípios](design-principles.md#dividir-uma-função)).
- Ler e mudar são funções separadas. Uma função pura não imprime, não lê variável de ambiente e não olha o relógio.

## Compartilhar

- **A mesma função, com o mesmo significado,** vai para o lugar compartilhado quando um segundo módulo precisa dela.
- **Uma abstração nova,** com parâmetros que juntam casos que diferem, espera pela terceira ocorrência. Uma abstração
  errada custa mais que uma cópia.

## Erros

- Trate um erro onde algo pode ser feito a respeito. Senão, deixe-o subir com contexto:
  `.with_context(|| format!("lendo {}", path.display()))`. O erro do `std::fs` não traz o caminho: com um `?` sozinho,
  quem usa lê só "Acesso negado" ([já aconteceu](../bugs/lists.md#o-verify-e-o-generate-não-diziam-qual-arquivo-falhou)).
- Nunca ignore um `Result` em silêncio: nem `let _ =`, nem `.ok()` para esconder uma falha. Se ignorar é certo, o
  nome da função ou do teste diz por quê.
- "Não consegui descobrir" não é "não existe": uma leitura que falhou não vira uma lista vazia. `Path::exists` e
  `Path::is_dir` respondem "não" nos dois casos. Use `try_exists` ou `fs::metadata`, que devolvem o erro.
- A mensagem que uma pessoa lê diz o que aconteceu e o que fazer, em português. O detalhe técnico vem do contexto do
  erro, sem dado pessoal nem segredo.
- Em stdout vai só o resultado que alguém redireciona, como a tabela do `diff`. O resto vai para stderr.
- Quem chama o CLI distingue sucesso de falha pelo código de saída, nunca pelo texto da mensagem. Os códigos que
  existem: `0` sucesso, `1` falha ou checagem reprovada, e `2` argumentos inválidos (o `clap` usa esse código).

## Python (`scripts/`)

O Python fica só nos scripts de apoio: os hooks, o changelog e a comparação da saída do CLI. Tudo o que mexe com listas
é do `wlbr`.

Valem as mesmas regras de idioma, de comentários e de erros. Use anotações de tipo, `pathlib` em vez de concatenar
caminhos, e passe argumentos de processo como lista (`subprocess.run([...])`), nunca como uma string para o shell.
