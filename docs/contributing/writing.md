# Escrita

Como se escreve o texto deste repositório: as páginas de `docs/`, o `README.md` e os outros arquivos da raiz, os ADRs, o
registro de bugs, o changelog, o que está em `.claude`, as issues, os pull requests e os commits. Vale para quem escreve
à mão e para quem usa IA. As mensagens que o programa mostra seguem também o [estilo de código](code-style.md#erros).

O leitor chega com uma pergunta e quer agir: usar uma lista, mudar o código, entender uma decisão. Um texto vago não
responde, e um modelo de IA tende a ele: troca o fato por uma frase genérica, positiva e solene. Trocar palavras não
resolve. O conserto é pôr o fato que falta ou cortar a frase.

## Princípios

1. **Um fato em cada frase.** Um comando, um arquivo, um número, uma data ou o que acontece. Uma descrição ou um elogio
   que serviria a qualquer projeto sai. Um aviso ou uma instrução geral fica, se alguém erraria sem ela.
2. **Nenhum fato inventado.** Confira no código, no comando ou na fonte antes de escrever. O que não foi verificado fica
   dito: "não testei no Linux" vale mais que "deve funcionar".
3. **A resposta primeiro.** Diga o que fazer ou o que foi decidido, e depois o motivo. Um ADR, um bug e um commit seguem
   o modelo deles, que abre pelo problema.
4. **Verbo em vez de substantivo.** "O `generate` apaga a versão antiga", e não "é realizada a remoção da versão
   antiga".
5. **Palavra curta e comum.** Usar, fazer, ter, para e com, no lugar de utilizar, realizar, possuir, visando e por meio
   de.
6. **Um nome para cada coisa.** Se é "lista combinada" numa página, é "lista combinada" em todas. Repetir a palavra
   certa é melhor que variar.
7. **Uma ideia por frase.** Uma frase longa, ligada por "e", vira duas. O tamanho varia com a ideia.
8. **Voz neutra e direta.** Sem humor, elogio ou entusiasmo. Um passo vai no imperativo: "rode", "leia", "confira".
9. **Parar quando acabou.** Sem parágrafo que resume o que já foi dito.

## O que cortar

| Padrão | Exemplo | O que fazer |
| --- | --- | --- |
| Importância declarada | "é importante notar", "vale ressaltar", "tem papel crucial" | Dizer o que acontece se a regra não for seguida |
| Adjetivo sem prova | robusto, poderoso, eficiente, moderno, completo | Pôr a medida, ou cortar |
| Análise pendurada no fim | ", garantindo a qualidade", ", permitindo mais agilidade" | Contar o efeito em outra frase, se ele for real |
| Contraste de efeito | "não é apenas uma lista, é uma ferramenta" | Dizer só o que é |
| Três itens por hábito | "simples, rápido e seguro" | Citar os que existem, sejam dois ou cinco |
| Suspense | "o resultado?", "aqui está o ponto", "a verdade é que" | Ir direto ao ponto |
| Autoridade vaga | "estudos mostram", "é considerado boa prática" | Citar a fonte com link, ou cortar |
| Ressalva genérica | "pode variar conforme o caso" | Dizer em que caso, ou que não se sabe |
| Fecho que resume | "em suma", "em resumo", "concluindo" | Cortar |
| Resto de conversa | "claro!", "espero ter ajudado", "conforme solicitado" | Cortar: [nada narra a conversa](#o-que-cada-texto-precisa-ter) |
| Pendência esquecida | `[seu nome]`, `XX`, "adicione aqui" | Preencher, ou abrir uma issue |

**O contraste que ensina fica.** "Compare com a tabela, e não com a memória" evita um erro que alguém cometeria. O que
sai é o contraste em que ninguém pensaria na primeira metade.

## Forma

- **Um título `#` por página,** e os outros sem pular nível. Só a primeira palavra e os nomes próprios têm maiúscula.
- **O negrito abre o item ou o parágrafo** e diz a regra ou o termo que alguém procura ao passar o olho. No meio de uma
  frase, só numa negação que evita um dano, como "apagar o arquivo **não** apaga o dado". Um campo que um script lê,
  como o `Resumo` de uma versão, fica como está.
- **Uma tabela compara** casos com as mesmas colunas. Uma sequência é uma lista numerada, e o resto é texto.
- **Comando, arquivo, opção e valor** vão entre crases. Um bloco de código tem a linguagem e funciona como está, menos
  um modelo e o que vai entre `<` e `>`.
- **O link descreve o destino,** com caminho relativo dentro do repositório. "Clique aqui" não diz nada.
- **Uma regra mora numa página só.** Um resumo em outro lugar, como no `CONTRIBUTING.md` e em `.claude/rules`, aponta
  para ela. Uma página pode abrir com uma frase que diz do que trata.
- **Sem emoji, seta, aspas curvas nem travessão.** Vírgula, dois-pontos, parênteses ou outra frase fazem o mesmo.
- **Linha de cerca de 120 colunas,** sem contar tabela e link, no `CLAUDE.md`, em `.claude`, no `docs/README.md` e nas
  pastas `adr`, `bugs`, `contributing` e `releases` de `docs/`. O `README.md`, o `CONTRIBUTING.md`, o `SECURITY.md`, o
  `CODE_OF_CONDUCT.md`, `docs/legal.md`, as páginas de fontes e as de `docs/guide` têm um parágrafo por linha. Siga o
  arquivo que você abriu.
- **Os exemplos são inventados:** `loja.exemplo`, `alvo.exemplo`. Nada vem de um cliente nem de um teste real
  ([privacidade](privacy.md)).

## O que cada texto precisa ter

| Texto | Quem lê | O que não pode faltar | Regra completa |
| --- | --- | --- | --- |
| `README.md` | Quem nunca viu o projeto | As duas coisas que ele entrega, como usar cada uma, um exemplo do que entra e do que sai, o que ele não faz, o que vem, o que ainda não foi medido e o aviso legal | Esta página |
| Página de `docs/guide` | Quem está num teste | O comando que funciona, o que conferir antes e o que ele não faz | Esta página |
| Página de `docs/contributing` | Quem vai mudar algo | A regra, o motivo e o que a confere, ou que nada a confere | Esta página |
| ADR | Quem quer saber por quê | O problema, a decisão, o que se perde e quando rever | [ADRs](../adr/README.md) |
| Registro de bug | Quem vai mexer no mesmo lugar | A causa raiz, como foi achado e como saber que não voltou | [Bugs](../bugs/README.md) |
| Changelog | Quem mantém e, na linha "Para quem usa", quem usa | O que muda, o motivo e os limites | [Versões](../releases/README.md) |
| Commit, issue e pull request | Quem revisa agora e quem procura o motivo depois | O que estava errado ou faltava, o que muda e por quê. No pull request, também o que não foi testado | [Commits](commits.md) e [fluxo](issues-branches-and-pull-requests.md) |
| `.claude` e `CLAUDE.md` | Um agente que não viu a conversa | A instrução, o caso em que ela vale e o link da página | Esta página |

Nenhum deles narra a conversa que o gerou. Escreva o problema e a decisão, e deixe de fora quem pediu o quê.

## O que não é defeito

- Gramática correta, vocabulário preciso e pontuação cuidada.
- Repetir um termo técnico, ou usar no sentido técnico uma palavra que em outro lugar seria enfeite.
- "Além disso" ou "portanto", quando a lógica pede.
- Um sinal isolado. O que pesa é a concentração deles e a falta de fato. Nenhum sinal prova quem escreveu.

Não ponha erro de propósito para o texto parecer humano.

## Revisar um texto

1. **Confira cada afirmação** com o código, o comando ou a fonte. Um fato errado é pior que uma frase ruim, e [já
   aconteceu](../bugs/workflow-and-process.md#os-guias-contradiziam-as-páginas-das-convenções): seis trechos dos guias
   contradiziam outras páginas.
2. **Corte** o que está na tabela acima. Se a frase só existia para soar bem, ela sai inteira.
3. **Compare com o original,** se reescreveu: nenhum fato, número, nome, data ou limite pode sumir ou mudar.
4. **Leia em voz alta.** Se você não diria aquilo a um colega, reescreva.
5. **Procure quem repete a regra** que mudou, com `git grep`, como pede [documentação em dia](documentation-upkeep.md).

**O que confere sozinho:** o hook `check-writing`, no commit e no CI, recusa um `.md` com emoji, seta, aspas curvas,
travessão ou uma das frases de estoque que ele conhece. Elas cobrem só parte da tabela. Passam, por exemplo, um adjetivo
sem prova, três itens por hábito e uma pendência esquecida. Ele pula `third-party/` e a página de uma versão fechada.
Ele ignora uma frase entre aspas e o que está em código. O resto é de quem revisa: o hook não vê fato errado, frase
vaga, contraste de efeito em outra forma nem o texto de uma issue ou de um pull request. Se ele recusar um texto certo,
corrija a lista em `scripts/writing/check_writing.py`, com um teste.

Um texto que já estava aqui só muda se a sua mudança passa por ele. No Claude Code, a skill `write-docs` segue estes
passos, e o agente `writing-reviewer` faz a segunda leitura.

## De onde vêm estas regras

- **Wikipedia,** [Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing): o catálogo de
  padrões, como importância declarada, análise rasa, contraste de efeito e regra de três. A página avisa que são sinais
  possíveis de um problema, e que nem todo texto com eles foi gerado.
- **Reinhart e outros,** [Do LLMs write like humans?](https://arxiv.org/abs/2410.16107): em inglês, o GPT-4o usa 5,3
  vezes mais orações com gerúndio no estilo de ", highlighting" e 2,1 vezes mais substantivos feitos de verbos.
- **Andrade, Silva e Pardo,** [PROPOR 2026](https://aclanthology.org/2026.propor-2.22.pdf): em português, o texto gerado
  tem palavras mais longas (2,39 sílabas, contra 2,17), e o tamanho das frases varia menos.
- **Antonio e Antonelli,** [Acta Scientiarum 2025](https://doi.org/10.4025/actascilangcult.v47i1.72030): 15 candidatos
  de um vestibular responderam logo na abertura, contra 6 de 15 textos do ChatGPT. Nenhum dos 15 textos trouxe
  justificativa ou evidência.

**Limites.** Os dois estudos em português tratam de notícia falsa e de vestibular, e o de inglês, de outros gêneros.
Nenhum mede documentação técnica. Para ela, estas regras são a prática do projeto. Os modelos mudam, e a tabela do que
cortar envelhece: reveja-a quando um texto vago passar por ela.
