# ADR-0016: As listas são escritas a partir de fontes públicas, sem coleta de sites

## Status

Substituído pelo [ADR-0018](0018-wlbr-does-not-collect-sites.md) em 2026-12-26: a coleta saiu do `wlbr`. Aceito em 2026-12-24.

## Contexto

O plano inicial era tirar as palavras das URLs que o Wayback Machine guardou de sites brasileiros. O `wlbr` sabe fazer
isso, mas nunca rodou contra o serviço real, e ainda não está pronto para rodar: a stoplist não tem nomes de pessoas, e
a amostra de domínios está vazia. Além disso, os termos do Internet Archive limitam o uso a estudo e pesquisa e proíbem
guardar dado pessoal.

O código público resolve parte do problema com menos risco. As rotas de 1.089 projetos brasileiros no GitHub mostram
quais palavras são comuns e em que ordem, sem tocar em nenhum site.

## Decisão

- As listas da primeira versão são escritas à mão a partir de documentação oficial, código público e conhecimento geral.
  De código público entram só palavras genéricas e nomes públicos de caminho e de parâmetro.
- Projetos públicos também servem para ordenar e medir as listas. Metade deles fica fora da escolha dos termos, para a
  medição não avaliar a si mesma.
- A coleta continua no `wlbr`, para depois. Ela só roda com um pedido expresso de quem mantém o repositório, e depois de
  a stoplist ter nomes de pessoas e de a amostra de domínios ter um critério registrado.
- Toda fonte, com a data da consulta, fica em [`sources.md`](../sources.md) ou em
  [`framework-sources.md`](../framework-sources.md).

## Consequências

- Nenhuma lista própria contém termos colhidos de sites, e a publicação não depende do filtro de dados pessoais.
- A ordem reflete o que os projetos públicos usam, e não o que está no ar. Muitos deles são pequenos, e sistemas
  fechados de bancos e do governo quase não aparecem.
- Parte do `wlbr` (`collect`, `normalize` e `rank`) existe, tem testes e ainda não produziu nada.

## Rever quando

As condições da coleta estiverem prontas, ou uma medição contra alvos de teste mostrar que as listas perdem termos que
só sites reais trariam.
