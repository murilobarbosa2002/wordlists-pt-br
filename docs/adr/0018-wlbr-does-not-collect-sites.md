# ADR-0018: O wlbr não coleta sites, e as listas vêm de fontes públicas

## Status

Aceito (2026-12-26). Substitui o [ADR-0016](0016-lists-are-written-from-public-sources-without-collecting-sites.md).
Emendado (2026-12-26): o `clippy` passa a recusar a rede na biblioteca. Emendado (2026-12-27): o texto lembra que
`lists/frameworks/` exige fonte pública. Emendado (2026-12-30): a regra da rede vale também para o `wlbr-lists`, para
onde foram os comandos que cuidam das listas
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma.

## Contexto

O plano inicial era tirar as palavras das URLs que o Wayback Machine guardou de sites brasileiros. O `wlbr` ganhou
`collect`, `normalize` e `rank` para isso, e o [ADR-0016](0016-lists-are-written-from-public-sources-without-collecting-sites.md)
os deixou para depois.

Eles nunca rodaram contra o serviço real. Faltavam a amostra de domínios e uma lista de nomes de pessoas, e os termos do
Internet Archive limitam o uso a estudo e pesquisa. Enquanto isso, eram um terço do código (cerca de 650 das 1.908 linhas
de produção) e traziam metade dos pacotes de terceiros: o `Cargo.lock` passou de 240 para 122.

O projeto é para quem testa, e a coleta não ajuda num teste. Quem precisa dos nomes de um alvo usa o `wlbr target`, com as
URLs que já tem ([ADR-0017](0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

## Decisão

- **`collect`, `normalize` e `rank` saem do `wlbr`,** com a pasta `config/` e as dependências que só eles usavam. O
  `benchmark`, que só respondia não estar implementado, sai junto.
- **Nem o `wlbr` nem o `wlbr-lists` usam a rede.** Um comando que precise dela exige um ADR novo.
- **As listas são escritas à mão,** a partir de documentação oficial, código público e conhecimento geral. De código
  público entram só palavras genéricas e nomes públicos de caminho e de parâmetro. Em `lists/frameworks/`, um caminho
  novo precisa de fonte pública
  ([ADR-0014](0014-frameworks-has-one-list-per-technology-and-accepts-seclists-overlap.md)).
- Projetos públicos também servem para ordenar e medir as listas. Metade deles fica fora da escolha dos termos, para a
  medição não avaliar a si mesma.
- Toda fonte, com a data da consulta, fica em [`sources.md`](../sources.md) ou em
  [`framework-sources.md`](../framework-sources.md).

## Consequências

- O programa fica menor, compila mais rápido e não tem código assíncrono nem superfície de rede.
- O `clippy` recusa o uso da rede na biblioteca, pela lista do `clippy.toml`. No programa e numa dependência nova,
  nenhuma ferramenta recusa: quem revisa confere.
- A ordem das listas reflete o que os projetos públicos usam, e não o que está no ar. Muitos deles são pequenos, e sistemas
  fechados de bancos e do governo quase não aparecem.
- Quem quiser a coleta de volta a encontra no histórico, até o commit `fb25d9db`, e terá de adaptá-la.

## Rever quando

Uma medição contra alvos de teste mostrar que as listas perdem termos que só sites reais trariam.
