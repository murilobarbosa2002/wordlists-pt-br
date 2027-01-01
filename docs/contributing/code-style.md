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
- Arquivos de configuração (workflows, TOML, `justfile`) podem ter um comentário curto com um porquê que não é óbvio,
  como a escolha de um runner do CI. No `justfile`, a última linha antes de uma receita diz o que ela faz, porque o
  `just --list` a mostra.

## Nomes

- Palavras inteiras: `workspace`, não `ws`; `error`, não `e`. Aceitos: siglas do domínio (`pii`, `cpf`, `cnpj`),
  `index` num laço curto e `n` numa contagem de uma linha.
- Um booleano se lê como uma afirmação: `is_valid`, `contains_personal_data`, `has_rules`.
- Uma função diz o que faz e o que devolve: `find_untranslated_terms`, não `process_data`.
- Uma unidade vai no nome: `pause_ms`, `size_bytes`.
- Arquivos têm o nome do que contêm. `helpers`, `utils`, `common` e `misc` não existem.

## Literais

Um valor que significa algo tem nome. Um número solto obriga quem lê a descobrir o que ele é, e um texto repetido muda
num lugar e fica velho no outro.

### Que forma o valor tem

| O valor | Vira | Neste código |
| --- | --- | --- |
| Diz em qual de poucos casos se está, e o código decide por ele | Um `enum`, com um `match` sem `_ =>` que engula um caso novo | `TermKind`, `SensitiveData` |
| É um limite, um tamanho, um nome ou um caminho | Uma `const` | `MAX_WORDS`, `RAFT_LIST` |
| É uma marca: um texto que um arquivo, outro ponto do código ou quem usa tem de reconhecer, como uma extensão ou um sufixo | Uma `const`, mesmo com um uso só | `COMMENT_MARK`, `LIST_EXTENSION` |
| São vários do mesmo tipo, e alguém percorre todos ou usa a ordem | Uma `const` com a lista ou a tabela | `PAGE_EXTENSIONS`, `CUTS` |
| É uma frase com um dado dentro, dita em mais de um lugar | Uma função que a monta | `describe_reading`, `describe_written` |
| Já tem nome na biblioteca padrão | O nome de lá | `ErrorKind::NotFound`, e `ExitCode::FAILURE` em vez de `ExitCode::from(1)` |
| É escolhido por quem usa | Uma opção do comando | `--root` |

**`enum` ou `const`?** Pergunte se o código toma outro caminho conforme o valor. Se toma, é um `enum`, porque um caso
novo não compila até cada `match` tratá-lo. Se o valor só é usado, é uma `const`: um `enum` que ninguém compara só
acrescenta um `match` para devolver o texto de volta.

O `clippy` recusa o `_`, e o nome que pega o resto, como `other`, no `match` direto de um `enum`. Só a revisão vê um
`==`, um `matches!`, um `if let` e um `_` num par de valores, num `Option` ou num `Result`, mesmo com um `enum` dentro.
Para separar um caso de um `enum` de fora com muitas variantes, use uma guarda, como a de `ErrorKind::NotFound` em
`is_in_sync`.

### Quando dar um nome

Basta um "sim":

1. **Quem lê precisa saber de fora o que ele é?** `11` só faz sentido para quem sabe quantos dígitos tem um CPF.
2. **Ele aparece em outro lugar, e os dois têm de mudar juntos?**
3. **Alguém pode querer mudá-lo sem mexer no resto?** Um limite e um caminho são assim.

Fica solto o que a linha já explica:

- `0`, `0.0`, `1` e `index + 1`, quando contam, somam, perguntam se está vazio ou pegam o primeiro.
- `windows(2)`, `to_digit(10)` e o `100.0` de uma porcentagem.
- Os números dentro da própria tabela, como os pesos em `CPF_WEIGHTS`. O nome é o da tabela.
- O valor de uma função de uma linha que só confere aquilo. `is_a_year` já dá nome ao `19` e ao `20`. Numa função com
  várias contas, como `has_valid_check_digits`, cada valor tem o seu.
- Uma mensagem ou um formato usado num lugar só, e um símbolo da própria sintaxe, como `'/'` e `'.'`.

**Dois valores iguais por motivos diferentes são duas constantes.** Em `pii.rs`, o tamanho de um celular com o DDD e o
divisor da conta do CPF são 11: juntar os dois faria um mudar quando só o outro deveria.

### Como se chama e onde mora

- **O nome diz o que o valor é, e não quanto é:** `SHORTEST_TOKEN`, e não `THIRTY_TWO`. Um limite diz de que lado está,
  como em `MAX_`, `MOST_` e `SHORTEST_`. Um tamanho exato termina em `_LENGTH`. Uma medida diz a unidade, menos quando é
  uma contagem de caracteres.
- **Mora no começo do arquivo que o usa, sem `pub`.** Se só uma função o usa, pode ficar dentro dela, como `LONGEST_CODE`.
- **Quando um segundo arquivo precisa dele,** vai para o módulo do assunto, e os dois o importam de lá: `SHORTEST_TOKEN`
  fica em `pii.rs`, e as pastas das listas, em `bin/wlbr-lists/repository.rs`. Não existe um `constants.rs`: ele junta
  valores que não têm nada em comum, e todos os arquivos passam a depender dele.
- **O que se calcula a partir de outro não é escrito de novo.** Vale também para uma regex que repete um limite: monte-a
  com a constante, como em `LONG_TOKEN`.
- Um limite e uma marca escrita dentro de uma lista são regra e ficam na biblioteca. Um caminho do repositório, com o
  nome e a extensão do arquivo, e a mensagem de um comando ficam no programa ([arquitetura](architecture.md#camadas)). A
  frase que descreve um problema de uma lista é da regra que o acha, em `verify.rs`. Se outra regra também a diz, ela
  fica no módulo do assunto, como a de uma diretiva desconhecida, em `directives.rs`.

### Nos testes

O valor esperado e a entrada que testa um limite são escritos por extenso. Um teste que importa a constante muda junto com
ela e não acusa nada. Por isso `a_cut_exists_only_above_its_limit` escreve `1_000` e `10_000`, e não usa `CUTS`.

### Textos para pessoas

Um texto que o programa mostra a uma pessoa vem de um lugar só, e nenhuma decisão é tomada comparando-o. Se uma função ou
o teste de uma regra precisa saber qual problema aconteceu, o problema é um `enum`, e a frase sai dele, como em `Problem`,
de `verify.rs`. O teste do comando inteiro confere a mensagem, porque é o que a pessoa lê.

O `clippy` não tem lint para número nem para texto solto. Quem confere é a revisão.

## Tipos

- Nada de `unsafe`: o lint do workspace o proíbe.
- Nada de `unwrap` nem `expect` fora dos testes. Um erro sobe com `?` e `anyhow::Context`. A única exceção é montar
  um valor fixo dentro de um `LazyLock`, como uma regex: ele só falha se o código estiver errado, e o primeiro teste que
  passa por ele mostra. Nenhum lint confere isso: quem revisa olha.
- Não use `as` para calar o compilador. Uma conversão que pode perder valor usa `try_from`; quando não há como
  evitar, o `#[allow]` carrega o `reason`.
- Uma forma tem uma declaração. Importe-a; não a escreva de novo.
- Estados que se excluem são um `enum` com dados, não um conjunto de campos `Option`.

## Funções

- Um nível de detalhe por função. Saia cedo em vez de aninhar.
- Mais de quatro parâmetros viram uma `struct` com nomes.
- Um booleano que escolhe entre dois trabalhos vira duas funções. Se ele é um dado, vira um `enum`, porque um `true`
  solto na chamada não diz o que liga ([princípios](design-principles.md#dividir-uma-função)). O `clippy` recusa um `bool`
  num parâmetro e num campo de `struct`. Numa variante de `enum` ele passa: é assim que o `clap` entrega o `--check`. Uma
  opção global, que o `clap` põe numa `struct`, é o caso para um `#[allow]` com `reason`.
- Ler e mudar são funções separadas. Uma função pura não imprime, não lê variável de ambiente e não olha o relógio.

## Compartilhar

- **A mesma função, com o mesmo significado,** vai para o lugar compartilhado quando um segundo módulo precisa dela. A
  exceção é a mensagem ou a leitura do disco que o `wlbr` e o `wlbr-lists` têm igual: fica uma em cada programa
  ([arquitetura](architecture.md#hoje)).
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

O Python fica só nos scripts de apoio: os hooks, o changelog, o empacotamento, a conferência dos textos, o site e a
comparação da saída do CLI. Tudo o que mexe com listas é em Rust: do `wlbr-lists`, para as do
repositório, e do `wlbr`, para a de um alvo ([arquitetura](architecture.md)).

Valem as mesmas regras de idioma, de comentários, de [literais](#literais) e de erros. Uma constante fica em maiúsculas no
começo do arquivo, um conjunto fechado pelo qual o código decide é um `Enum`, e um código HTTP vem de `http.HTTPStatus`.

Um script sai com `os.EX_OK`, com `PROBLEMS_FOUND` quando achou um problema ou recusou um valor, ou com `2` quando foi
chamado errado. Em `scripts/hooks`, o `2` é o `WRONG_USAGE`, e os dois nomes ficam em `exit_codes.py`. Nas outras
pastas, quem sai com `2` é o `argparse`, e cada pasta declara o seu `PROBLEMS_FOUND`, porque roda sozinha e não importa
nada de outra. Um subcomando do `argparse` diz a função dele com `set_defaults(run=...)`, e o `main` a chama sem
comparar o nome.

Use anotações de tipo, `pathlib` em vez de concatenar caminhos, e passe argumentos de processo como lista
(`subprocess.run([...])`), nunca como uma string para o shell.
