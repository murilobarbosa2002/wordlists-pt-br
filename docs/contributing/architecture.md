# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz, e como usar o CLI, está no
[`README.md`](../../README.md).

## O fluxo de dados

O `wlbr` é uma linha de montagem. Cada etapa lê arquivos e escreve arquivos, e uma etapa não conhece a seguinte:

```text
collect    data/raw/<setor>.tsv      domínio, tipo, termo (nunca a URL, nunca um valor)
normalize  data/normalized.tsv       o mesmo formato, já filtrado pelas regras de corte e pela stoplist
rank       ranking/ranking.tsv       tipo, termo, ocorrências, domínios (só agregados)
generate   content/ e parameters/    as listas finais, a partir de sectors/, seeds/ e do ranking
combine    combined/directories.txt  content/directories.txt, o raft e a lista do SecLists, sem repetir
```

`verify` e `diff` leem as listas e não escrevem nada. As regras da coleta, da normalização e do ranking vêm de
`config/`. Duas coisas ficam fora da linha:

- `frameworks/`: os arquivos são escritos à mão e usados como estão, e só `verify`, `diff` e os testes os leem;
- `target`: lê as URLs de um teste e grava a lista do alvo fora do repositório
  ([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

## Camadas

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Núcleo puro | `pii`, `url_terms`, `normalize`, `rank`, `generate`, `target` e a função `combine` | A biblioteca padrão, as crates de dados (`regex`, `url`, `percent-encoding`, `unicode-normalization`) e os tipos dos formatos (`Rules`, `Stoplist`, `Record`), nunca a leitura deles |
| Formatos | `config` (TOML e stoplist, com a leitura dos arquivos) e `record` (uma linha do TSV intermediário) | O núcleo |
| Efeitos | `collect` (rede), `verify`, `diff`, `target_files` e o resto de `combine` (disco), e a leitura e a escrita de arquivos que ainda estão no `main.rs` | O núcleo e os formatos |
| Ponto de entrada | `main.rs`: lê os argumentos, chama e responde | Tudo |

A direção é uma só: o núcleo nunca usa um efeito, e um efeito nunca usa o ponto de entrada. O compilador não impede um
`use` errado, então a revisão olha isso.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (este texto é dado pessoal, este termo passa nas regras de corte, esta lista
   está bem formada) é uma função pura no núcleo. Exemplos: `contains_personal_data`, `normalize_term`.
2. **Um efeito** (rede, disco) é um módulo que chama essa função. Ele recebe como argumento aquilo de que depende,
   como o endereço do servidor (`Options.base_url`), para um teste trocar por um servidor simulado.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para o próximo comando.

Dado de fora (URL arquivada, linha de TSV, arquivo de configuração) é validado na entrada e vira um tipo (`Record`,
`Rules`, `TermKind`); depois disso o resto do código confia no tipo.

## Onde fica o estado

É a escolha mais difícil de desfazer.

| O quê | Onde | No Git? |
| --- | --- | --- |
| Termos escritos à mão | `sectors/`, `seeds/` e `frameworks/` | Sim. É a fonte da verdade |
| Listas de outros projetos | `third-party/`, com o hash em `SHA256SUMS` | Sim, sem alteração. Um teste compara o hash |
| O que a coleta trouxe, antes do filtro final | `data/` | **Nunca.** Pode ter dado pessoal; o Git ignora e um hook barra |
| A contagem agregada dos termos | `ranking/ranking.tsv` | Sim, quando houver coleta. Só termo, tipo e contagens |
| Regras de corte, amostra de domínios, stoplist | `config/` | Sim |
| As listas finais | `content/`, `parameters/` e `combined/` | Sim, mas **geradas**: ninguém as edita |
| O que mudou | `docs/releases/` | Sim. O `CHANGELOG.md` é gerado a partir dela |

O que pode ser calculado a partir de outra coisa não é guardado à mão. As listas finais são derivadas, e o CI falha se
elas não batem com o que os comandos produziriam (`wlbr generate --check` e `wlbr combine --check`).

O binário nunca embute uma lista: ele as lê do disco, para o código continuar MIT ao lado de uma lista GPL. Um teste
recusa `include_str!` e parecidos.

## Arquivos grandes

O `main.rs` guarda hoje a implementação de cada comando, além da leitura dos argumentos, e tem cerca de 400 linhas. Ele
só diminui.

- Comportamento novo nasce no seu próprio módulo, e o `main.rs` recebe a chamada.
- Mexer num comando é a chance de tirar a implementação dele do `main.rs`, se um teste a cobre. Mova primeiro e mude
  depois, em commits separados.
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. O núcleo continua
sem entrada nem saída: se o módulo novo precisa de disco ou rede, a parte de efeito fica em outro módulo.
