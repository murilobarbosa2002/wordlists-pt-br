# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz, e como usar o CLI, está no
[`README.md`](../../README.md).

## O fluxo de dados

O `wlbr` tem dois caminhos, e nenhum usa a rede ([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)).

As listas públicas saem do que está no repositório. Cada comando lê arquivos e escreve arquivos, e um não conhece o outro:

```text
generate   content/ e parameters/    as listas finais, a partir de sectors/ e seeds/
combine    combined/directories.txt  content/directories.txt, o raft e a lista do SecLists, sem repetir
```

`verify` e `diff` leem as listas e não escrevem nada. `frameworks/` fica fora dessa linha: os arquivos são escritos à mão
e usados como estão, e só `verify`, `diff` e os testes os leem.

A lista de um alvo sai das URLs de quem testa. O `target` as lê e grava a lista fora do repositório
([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

## Camadas

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Núcleo puro | `pii`, `url_terms`, `generate`, `target` e a função `combine` | A biblioteca padrão e as crates de dados (`regex`, `url`, `percent-encoding`, `unicode-normalization`) |
| Efeitos | `verify`, `diff`, `target_files` e o resto de `combine` (disco), e a leitura e a escrita de arquivos que ainda estão no `main.rs` | O núcleo |
| Ponto de entrada | `main.rs`: lê os argumentos, chama e responde | Tudo |

A direção é uma só: o núcleo nunca usa um efeito, e um efeito nunca usa o ponto de entrada. O compilador não impede um
`use` errado, então a revisão olha isso.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (este texto é dado pessoal, este termo passa nas regras de corte, esta lista
   está bem formada) é uma função pura no núcleo. Exemplos: `contains_personal_data`, `pluralize`.
2. **Um efeito** (disco) é um módulo que chama essa função. Ele recebe como argumento aquilo de que depende, como a pasta
   raiz, para um teste trocar por uma pasta temporária.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para o próximo comando.

Dado de fora é validado na entrada e vira um tipo: uma URL do teste vira `Url`, e o resto do código confia nela. O formato
de uma linha de lista é conferido pelo `verify`.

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

O `main.rs` guarda hoje a implementação de cada comando, além da leitura dos argumentos, e só diminui.

- Comportamento novo nasce no seu próprio módulo, e o `main.rs` recebe a chamada.
- Mexer num comando é a chance de tirar a implementação dele do `main.rs`, se um teste a cobre. Mova primeiro e mude
  depois, em commits separados.
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. O núcleo continua
sem entrada nem saída: se o módulo novo precisa de disco ou rede, a parte de efeito fica em outro módulo.
