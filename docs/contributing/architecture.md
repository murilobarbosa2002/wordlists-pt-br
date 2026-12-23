# Convenções de arquitetura

Esta página diz onde entra o código novo. O que o projeto faz, e como usar o CLI, está no [`README.md`](../../README.md).

## O fluxo de dados

O `wlbr` é uma linha de montagem. Cada etapa lê arquivos e escreve arquivos, e uma etapa não conhece a seguinte:

```text
coletar      dados/brutos/<setor>.tsv        dominio, tipo, termo (nunca a URL, nunca um valor)
normalizar   dados/normalizados.tsv          o mesmo formato, já filtrado pelas regras de corte e pela stoplist
ranquear     ranking/ranking.tsv             tipo, termo, ocorrências, domínios (só agregados)
gerar        conteudo/ e parametros/         as listas finais, a partir das fontes manuais e do ranking
```

`verificar` e `diff` leem as listas e não escrevem nada. As regras de cada etapa vêm de `config/`.

## Camadas

| Camada | Guarda | Pode usar |
| --- | --- | --- |
| Núcleo puro | `pii`, `url_termos`, `normalizar`, `ranquear` e a parte de `gerar` que monta listas | Só a biblioteca padrão e as crates de dados (`regex`, `url`, `unicode-normalization`) |
| Formatos | `config` (TOML e stoplist) e `dados` (o TSV intermediário) | O núcleo |
| Efeitos | `coletar` (rede), `verificar` e `diff` (disco), e a leitura e a escrita de arquivos de cada comando | O núcleo e os formatos |
| Ponto de entrada | `main.rs`: lê os argumentos, chama e responde | Tudo |

A direção é uma só: o núcleo nunca usa um efeito, e um efeito nunca usa o ponto de entrada. O compilador não impede um
`use` errado, então a revisão olha isso.

## Onde fica uma regra

1. **Uma decisão sem entrada nem saída** (este texto é dado pessoal, este termo passa nas regras de corte, esta lista
   está bem formada) é uma função pura no núcleo. Exemplos: `contem_dado_pessoal`, `normalizar_termo`.
2. **Um efeito** (rede, disco) é um módulo que chama essa função. Ele recebe como argumento aquilo de que depende,
   como o endereço do servidor (`Opcoes.base_url`), para um teste trocar por um servidor simulado.
3. **Um ponto de entrada** valida os argumentos, chama e responde. Uma regra de negócio ali teria de ser escrita de
   novo para o próximo comando.

Dado de fora (URL arquivada, linha de TSV, arquivo de configuração) é validado na entrada e vira um tipo
(`Registro`, `Regras`, `Tipo`); depois disso o resto do código confia no tipo.

## Onde fica o estado

É a escolha mais difícil de desfazer.

| O quê | Onde | No Git? |
| --- | --- | --- |
| Termos escritos à mão | `setores/` e `sementes/` | Sim. É a fonte da verdade |
| O que a coleta trouxe, antes do filtro final | `dados/` | **Nunca.** Pode ter dado pessoal; o Git ignora e um hook barra |
| A contagem agregada dos termos | `ranking/ranking.tsv` | Sim. Só termo, tipo e contagens |
| Regras de corte, amostra de domínios, stoplist | `config/` | Sim |
| As listas finais | `conteudo/` e `parametros/` | Sim, mas **geradas**: ninguém as edita |

O que pode ser calculado a partir de outra coisa não é guardado à mão. As listas finais são derivadas, e o CI falha se
elas não batem com o que `wlbr gerar` produziria (`wlbr gerar --verificar`).

## Arquivos grandes

O `main.rs` guarda hoje a implementação de cada comando, além da leitura dos argumentos, e tem cerca de 400 linhas. Ele só
diminui.

- Comportamento novo nasce no seu próprio módulo, e o `main.rs` recebe a chamada.
- Mexer num comando é a chance de tirar a implementação dele do `main.rs`, se um teste a cobre. Mova primeiro e mude
  depois, em commits separados.
- Não abra uma refatoração de um arquivo grande junto com uma correção.

## Módulo novo

Um módulo novo tem um motivo para mudar, descrito pelo nome. Se o nome precisa de "e", são dois. O núcleo continua
sem entrada nem saída: se o módulo novo precisa de disco ou rede, a parte de efeito fica em outro módulo.
