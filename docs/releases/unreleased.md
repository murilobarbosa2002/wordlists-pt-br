# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` deixa fora da lista a senha que passava, sem aviso, numa lista vazada em que o endereço tem
  uma query ou um `;jsessionid=`. Uma parte do ensaio com três sistemas instalados foi repetida com o programa publicado
  da `0.1.0-rc.5`, e as listas do repositório acharam as mesmas rotas. As releases da `0.1.0-rc.1` à `0.1.0-rc.4` saíram
  do GitHub, porque faltavam licenças nos pacotes.

## Corrigido

### O `wlbr target` punha na lista a senha depois de um endereço com query

De `https://loja.exemplo/entrar?id=10:ana.x:Abc&Xyz12`, uma linha de lista vazada, `Xyz12` ia para a lista de
parâmetros, sem aviso, também numa pasta. De `https://loja.exemplo/entrar?sair:Abc123`, ia a senha inteira, e de
`https://loja.exemplo/entrar;jsessionid=A1B2C3|ana.x|Abc1/xyz`, `xyz` ia para a lista de caminhos.

| De cada 100 senhas, passavam | Antes | Agora |
| --- | --- | --- |
| Depois de um endereço com query e um usuário, com `:`, `;`, `\|` ou `,` entre eles | 1 a 2 | Menos de 1 |
| Com o usuário antes de um endereço sem caminho ou sem o `https://`, como em `ana.x:https://loja.exemplo?id=10:` | 1 a 2 | Menos de 1 |
| Com um `;nome=valor` num endereço com o `https://` e o usuário antes dele, ou numa coluna separada por `\|` ou `,` | 1 a 3 | Menos de 1 |
| Depois de um parâmetro sem valor, como `?sair:` | 39 a 46 | 1 a 3 |

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele. O
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md) pede um conserto
quando passa 1 de cada 100 numa lista vazada ou no que uma ferramenta comum escreve, ou 1 de cada 10 em outra linha.

**Como funciona.** Quando o valor de um parâmetro tem um usuário entre dois sinais, como `:ana.x:`, ou a linha começa
por um usuário e o endereço, o que vem depois é tomado por uma senha se tem, depois de um `&`, um pedaço sem `=` que não
é uma palavra, um número nem uma versão. Uma hora, como `10:30:00`, e um endereço de placa de rede não contam como
usuário. Depois de um parâmetro sem valor e um `:`, sai o que não tem a forma de uma rota. Com valor, sai o nome com dois
`:` em que uma letra minúscula vem colada a um número, como em `?sair:ana.x:1abc=x`. O `;nome=valor` de um caminho, como
o `;jsessionid=` do Java, passa a ser parte do endereço, e não uma coluna. Nas linhas em volta que o `grep -C` mostra, o
usuário é achado também depois do nome do arquivo.

**Onde está.** `passwords_of_logins_after_a_query`, em `crates/wlbr/src/target/logins_after_a_query.rs`,
`PARAMETER_OF_A_PATH`, em `target/credentials.rs`, `has_columns`, em `target/leading_users.rs`, e `ADDRESS_IN_A_COLUMN` e
`ADDRESS_BEFORE_A_COMMA`, em `target/secrets.rs`.

**Limites.** Um parâmetro sem valor que junta letras e números sai da lista, com aviso, depois de um valor com dois
sinais, como o `utf8` de `?ordem=nome:cidade:asc&utf8`, e leva junto os outros sem valor ao lado dele. Saem também um
nome do JSF como `form:abas:item3d` e, sem valor, `form:j_idt45`. De `?sair:Abc123` sai também o `sair`. A senha que não
dava nome nesse lugar, como em `?id=10:ana.x:Abc123`, continua sem aviso. Com um usuário de até quatro números entre `;`,
`|` ou `,`, ela continua passando. As senhas que ainda passam estão em
[a lista do alvo](../guide/target-list.md#as-senhas-que-ainda-podem-ir-para-a-lista).

**Testes.** Unitários em `logins_after_a_query.rs`, `leading_users.rs` e `secrets.rs`, e 37 linhas novas em
`tests/reading`, sete delas dos limites. Uma cópia do código perdeu uma condição por vez, 43 ao todo, e um teste falhou
em cada uma. Nenhuma das 408 formas de senha medidas antes piorou. Em 1 milhão de linhas de código público e em 190 mil
endereços inventados com query, nada mudou. Em 54 mil com formas do JSF, do WordPress e de outros sistemas, 251 perdem o
`utf8`, às vezes com uma palavra ao lado, e em 120 mil, todos com um parâmetro sem valor como `utf8` e `oauth2`, 21 mil
perdem esse parâmetro. Em 80 mil linhas em colunas, parte delas com um `;nome=valor`, 502 perdem um nome, quase sempre
porque passam a ser lidas como a mesma linha sem ele.

**Para quem usa:** numa lista vazada em que o endereço tem algo como `?id=10`, `?sair` ou `;jsessionid=`, a senha ou um
pedaço dela podia ir para a lista sem aviso. Agora quase nenhuma vai, e a linha em que ela iria é apontada. Em troca, um
parâmetro sem valor com letras e números, como `utf8`, pode sair de um endereço comum: a linha também é apontada. Se você
montou uma lista a partir de uma lista dessas, refaça-a.

## Build e publicação

### As releases da `0.1.0-rc.1` à `0.1.0-rc.4` saíram do GitHub

As quatro foram apagadas em 2027-01-01, com os pacotes e os hashes. As tags, o código e as páginas de cada versão, nesta
pasta, continuam no ar. O `SECURITY.md` e os aspectos legais contam o que saiu e por quê.

**Por quê.** Os pacotes não traziam a licença do `compiler-builtins` nem, no Linux, a da `libunwind`, e o
[ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md) tira do GitHub a release
com um arquivo que uma licença não deixa distribuir. O `wlbr` dessas versões também põe na lista do alvo senhas que o da
`0.1.0-rc.5` tira.

**Limites.** Apagar a release não alcança a cópia que alguém já baixou.

## Documentação

### Uma parte do ensaio foi repetida com a `0.1.0-rc.5`

A página de usar as listas diz o que foi repetido com o programa publicado no MapOS, no SAPL e no i-Educar, o que mudou
e o que é só do primeiro ensaio.

**Por quê.** A versão final pede um ensaio com o programa do último pré-lançamento, e o primeiro usou o da `main`.

**Como funciona.** O pacote de Linux da release montou a lista do alvo a partir de uma navegação nova, com login. A
primeira passada, a `-top1k` sem as ações e a lista do alvo rodaram na raiz, com o `ffuf`, e nas pastas, com o mesmo
script do primeiro ensaio, com e sem login. As listas do repositório e o código do `wlbr` são os mesmos da primeira
medição.

**O que mudou.** Só o i-Educar: as turmas inventadas são de 2026, e a tela mostra as do ano atual. A navegação trouxe
107 URLs, e não 110, e 13 dos 500 nomes da lista do alvo são outros. Com login, essa lista achou 102 rotas, e não 104:
as duas que faltam vinham dos links de uma turma.

**Onde está.** [A repetição, em usar as listas](../guide/using-the-lists.md#a-repetição-com-a-010-rc5).

**Limites.** O resto dos números é só do primeiro ensaio, como os do `raft`, das rotas que respondem, da lista do
produto, do `-ac`, do `katana`, dos nomes de ação e dos sorteios. As 1.200 listas dos sorteios, montadas de novo com o
programa publicado e as URLs do primeiro ensaio, saíram idênticas. Na raiz, só a primeira passada foi a 3 pedidos por
segundo: as outras duas foram a 40.
