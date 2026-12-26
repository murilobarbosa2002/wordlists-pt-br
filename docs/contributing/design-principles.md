# Princípios de desenho

A regra decide a partir de valores, e quem lê e grava é o programa. Este é o princípio que mais pesa aqui. Todos os
desta página só valem quando deixam uma mudança mais fácil de achar, de testar ou de rever.

Onde cada coisa fica está em [arquitetura](architecture.md). A forma do código está em [estilo](code-style.md), e as
soluções prontas, em [design patterns](design-patterns.md). Aqui está como julgar um caso.

**Hoje** é o código que está no repositório. **Destino** é o desenho já decidido e ainda não feito. A ordem da mudança
está no [ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md), e cada etapa
atualiza esta página no mesmo pull request.

## A regra da dependência

Uma dependência aponta só para dentro. Dentro ficam as regras do projeto, e elas não conhecem o programa: nem um caminho
de arquivo, nem um argumento do CLI, nem a tela. O formato de uma lista é regra do projeto, e por isso `to_file_content`
fica dentro. Que módulo está de cada lado, hoje e no destino, está em [arquitetura](architecture.md#camadas).

| O que se confere | Hoje | Destino |
| --- | --- | --- |
| A direção | O compilador só recusa a biblioteca que use o `main.rs`. O resto é com a revisão | O compilador recusa a que use qualquer parte do programa |
| A pureza | A revisão | O `clippy` recusa disco e tela na biblioteca, pelo `just lint` |

A biblioteca e o binário de um pacote já são duas crates, e só o binário enxerga a outra. Hoje parte do disco está do
lado da biblioteca, e por isso o compilador não ajuda.

O que nenhuma ferramenta vê, nem no destino, está no
[ADR-0019](../adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md#consequências). O caso mais
comum é uma regra escrita dentro de um comando: só a revisão pega.

## O núcleo puro

Uma função pura recebe valores e devolve valores. Um comando tem três passos: ler, decidir e agir. Só o do meio é
regra.

O modelo é `create_target_lists`, em `target_files.rs`. `choose_files` e `read_urls` falam com o disco,
`build_target_lists` decide a partir de um texto, e `write_new_file` grava. Os testes de `src/target.rs` não criam
nenhuma pasta.

O que ainda foge disso:

| Onde | O que está misturado | Destino |
| --- | --- | --- |
| `build_generated_files`, em `main.rs` | Lê as fontes e decide os cortes `-top1k` e `-top10k` | O corte em `src/generate.rs`, a leitura em `src/bin/wlbr/generate.rs` |
| `read_terms_in_folder`, em `diff.rs` | Lê o SecLists, tira as barras do começo, passa para minúsculas e descarta linha vazia ou com `#`. `compare` repete as barras e as minúsculas: até lá, mude as duas ou nenhuma | A troca em `src/diff.rs`, uma vez só. A busca nas pastas, comum ao `verify`, em `src/bin/wlbr/text_files.rs` |
| `decode_file`, em `target_files.rs` | Já é pura, mas mora no módulo de disco | `src/text_decoding.rs` |
| `COMBINED_LIST` e `SOURCES_IN_ORDER`, em `combine.rs` | São caminhos do repositório ao lado da regra `combine` | `src/bin/wlbr/combine.rs` |

Ao escrever ou rever, pergunte:

- **Este `if` decide uma regra do projeto ou olha para o mundo?** A regra vai para o núcleo. "O arquivo já existe?", em
  `refuse_existing`, e "a entrada é um terminal?", em `read_urls`, olham para o mundo e ficam no programa. Uma regra
  sobre o próprio disco também fica: `is_inside_the_repository` impede que a lista do alvo entre no repositório.
- **O teste desta regra precisa de uma pasta temporária?** Então ela está presa ao disco.
- **A função pura recebe outra que lê?** Passe o que já foi lido.

Não leia tudo de uma vez só para caber no molde. O SecLists é grande, e ler um arquivo por vez está certo. O que sai
de `read_terms_in_folder` é a regra, e não o laço.

## SOLID

São perguntas sobre quem muda o quê e quem depende de quem. O código não tem nenhuma `trait` própria, então o L e o I
aparecem nas funções recebidas como argumento, nos módulos e nas assinaturas.

**S, responsabilidade única.** Junte o que muda pelo mesmo motivo e separe o que muda por motivos diferentes. O motivo é
uma pessoa que pede a mudança. "Fazer uma coisa só" é outra regra, a das funções.

- Segue: `pii.rs` só muda com a regra de dado pessoal.
- Fere: `generate.rs` guarda a geração, as variações de um termo (`variations`) e o formato de uma lista
  (`to_file_content`). Por isso `target.rs` e `combine.rs` dependem dele. Destino: `variations.rs` e `terms.rs`.
- Confere: a revisão. Diga quem pediria cada mudança do arquivo.
- Não aplique a um arquivo comprido com um motivo só. Ele continua inteiro.

**O, aberto e fechado.** Acrescente comportamento sem mexer no código que já está certo.

- Segue: um setor novo é um arquivo em `sectors/`, e o gerador não muda.
- Aceito: um comando novo mexe no `enum Command` e no `match` de `run`, em `main.rs`.
- Confere: o compilador, enquanto o `match` não tiver `_`. Um caso esquecido não compila.
- Não crie um sistema de plugins para um conjunto pequeno e fechado, como os comandos. Ele é um `enum`.

**L, substituição de Liskov.** Quem usa uma interface não pode ser surpreendido por uma implementação dela. Vale para
qualquer contrato, e não só para herança.

- Segue: `has_number`, em `pii.rs`, entrega só dígitos à função que recebe. `is_valid_cpf`, `is_valid_cnpj` e
  `looks_like_brazilian_phone` aceitam isso. Uma função que esperasse a pontuação do CPF compilaria sem achar nada.
- Confere: o compilador, a assinatura. Os testes de `pii.rs`, o sentido.
- Não aplique onde não há o que trocar: sem `trait` e sem função recebida como argumento, a pergunta não existe.

**I, segregação de interfaces.** Mantenha a interface pequena, para ninguém depender do que não usa.

- Segue: `build_target_lists` recebe um texto, e não o caminho nem os argumentos.
- Fere: `generate.rs` usa `url_terms`, que lê URL, só para ter o `TermKind`. Destino: `terms.rs`.
- Confere: a revisão. O sinal é importar um módulo de outro assunto só por causa de um tipo.
- Não crie um arquivo por função nem uma `trait` por método.

**D, inversão de dependência.** A regra não depende do detalhe. A dependência aponta para a regra.

- Segue: `find_problems` recebe bytes e não sabe de onde vieram.
- Fere: metade da regra de comparação do `diff` está dentro da leitura, em `read_terms_in_folder`.
- Confere: hoje, a revisão. No destino, o compilador e o `clippy` recusam a regra que busca o disco. Uma regra escrita
  dentro de um comando, como a do exemplo, nenhum dos dois vê, e ela continua com a revisão.
- Inverta passando o dado já lido, e não com uma `trait`.

## Código limpo

### Dividir uma função

O número de linhas não decide. Extraia um trecho quando as três respostas forem sim:

1. **O nome diz mais do que o código?** `is_a_year` tem uma linha e vale a pena: sem o nome, ninguém sabe por que `19`
   e `20` importam.
2. **O trecho faz menos que a função de onde sai?** Senão, só mudou de lugar.
3. **Dá para entendê-lo sem voltar a quem o chama?** `find_sensitive_data` recebe uma URL e responde sozinha.

Divida também a função em que um booleano escolhe entre dois trabalhos. Hoje `run_generate` e `run_combine` conferem ou
gravam conforme o `check`, e cada uma pode virar duas, escolhidas no `match` do comando.

Um booleano que é um dado não pede divisão. O `true` de `variations(name, kind, true)`, em `derived_names`
(`target.rs`), vira um tipo com nome, porque ninguém o entende sem abrir a função.

Não divida:

- **O que só faz sentido junto.** O laço de `build_target_lists` atualiza o resultado, dois mapas de uso e os nomes de
  cada página. O corpo dele viraria uma função com quatro argumentos mutáveis, e quem lê teria de ir e voltar.
- **Regras em que a ordem importa.** Em `pluralize`, a primeira condição que casa vence. Em pedaços, a ordem some.

### O que o debate concluiu

Robert Martin e John Ousterhout discutiram isso entre setembro de 2024 e fevereiro de 2025. Os dois aceitam que dá para
dividir demais e que se deve evitar funções emaranhadas, em que é preciso ler uma para entender a outra. Discordam de
até onde ir: na dúvida, Martin divide, porque dá para juntar de novo, e Ousterhout acha a função inteira mais fácil de
ler do que as emaranhadas. Das três perguntas acima, as duas primeiras são o critério de Martin, e a terceira é a
objeção de Ousterhout.

Não cite *Clean Code* para defender um número de linhas. A segunda edição fala em "poucas linhas" e chama os princípios
de orientação, e não de lei. O limite de 100 linhas que o `just lint` cobra é do Clippy.

### Um nível de detalhe

A regra está em [estilo](code-style.md#funções). `create_target_lists` se lê como uma lista de passos: escolhe os
arquivos, monta as listas, grava e relata. `run_generate` compara textos, cria pastas, grava, conta linhas e escolhe o
código de saída no mesmo corpo.

Só a revisão confere isso, porque o `clippy` conta linhas e não níveis. Tente dizer os passos da função numa frase. Se a
frase precisa de um detalhe, como criar uma pasta, ele pede uma função. Uma função com um passo só não precisa disso.

### Nomes

As regras estão em [estilo](code-style.md#nomes), e só a revisão as confere. O princípio é um: o nome conta o que
surpreenderia quem chama. `write_new_file` avisa que grava e que o arquivo tem de ser novo, mas não que uma lista vazia
não cria arquivo. `read_terms_in_folder` não avisa que muda os termos, e `compare` só acerta por causa disso.

A regra de não ter comentários é deste projeto ([ADR-0003](../adr/0003-code-is-in-english-and-has-no-comments.md)).
Martin e Ousterhout aceitam comentários, então não cite *Clean Code* para defendê-la.

## Prática profissional

De *The Clean Coder* e dos textos de Martin sobre o mesmo tema, o que já tem regra aqui:

| O que o autor diz | A regra daqui | O que confere |
| --- | --- | --- |
| Dizer que terminou sabendo que não terminou é talvez o pior comportamento. "Pronto" precisa de uma definição que não dependa de quem fez | `just check` verde até o fim, e o relato diz o que não foi rodado ([testes](testing.md#rodando)) | O CI confere o `just check`. O relato, a revisão |
| Um profissional sabe que o próprio código funciona | O teste de um bug falha sem o conserto, e você o viu falhar ([testes](testing.md)) | A revisão |
| Não deixar defeito se acumular de caso pensado, no comportamento nem na estrutura | Um problema achado no meio de outra tarefa vira outra issue ([fluxo](issues-branches-and-pull-requests.md#a-issue)) | Nada. Uma issue parada só registra o defeito: a fila precisa andar |
| Entregar em partes pequenas e frequentes | Uma issue e um assunto por pull request. Mover e mudar em commits separados ([arquitetura](architecture.md)) | O `flow` confere a issue. O assunto, a revisão |

## O que estas ideias não pedem aqui

- **Uma `trait` com uma implementação só.** Quando ela se paga está em [design patterns](design-patterns.md).
- **Quatro camadas.** O próprio Martin diz que os círculos são um esquema e que o número pode ser outro. A direção é
  que não muda. Para menos de 1.500 linhas sem os testes, dois lados bastam.
- **Função de duas linhas.** Martin conta que as de 2 a 4 linhas do livro vinham de um programa de exemplo, e não de
  um limite.
- **Teste antes de todo código.** Para Martin, é o mínimo de um profissional. Aqui, o teste vem primeiro no
  conserto de um bug e antes de refatorar o que nenhum teste vê ([testes](testing.md#refatorar-com-segurança)).

## Fontes

Nenhum dos livros foi lido inteiro. O que está aqui vem de artigos e entrevistas dos autores, do debate e das amostras
que a editora publica. Antes de atribuir uma frase a um livro, ache-a num destes links, consultados em 2026-12-26.

- Robert C. Martin, no blog dele:
  [a regra da dependência](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html),
  [SRP](https://blog.cleancoder.com/uncle-bob/2014/05/08/SingleReponsibilityPrinciple.html),
  [OCP](https://blog.cleancoder.com/uncle-bob/2014/05/12/TheOpenClosedPrinciple.html),
  [as cinco letras](https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html) e
  [o juramento do programador](https://blog.cleancoder.com/uncle-bob/2015/11/18/TheProgrammersOath.html).
- *Clean Code*, segunda edição: [trecho do capítulo 3](https://www.informit.com/articles/article.aspx?p=3222335).
- *The Clean Coder*:
  [amostra com o capítulo 4](https://ptgmedia.pearsoncmg.com/images/9780137081073/samplepages/0137081073.pdf) e
  [entrevista](https://www.informit.com/articles/article.aspx?p=1711821).
- [O debate entre Ousterhout e Martin](https://github.com/johnousterhout/aposd-vs-clean-code/blob/main/README.md).
- Núcleo puro: [Gary Bernhardt](https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell)
  e Mark Seemann, sobre [os três passos](https://blog.ploeh.dk/2020/03/02/impureim-sandwich/) e sobre
  [não injetar o que lê](https://blog.ploeh.dk/2017/02/02/dependency-rejection/).
- Booleano que escolhe o trabalho: [Martin Fowler](https://refactoring.com/catalog/removeFlagArgument.html).
- Quando uma `trait` se paga: [matklad](https://matklad.github.io/2020/08/15/concrete-abstraction.html).
