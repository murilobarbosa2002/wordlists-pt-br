# Lista combinada

`directories.txt` junta três listas de caminhos num arquivo só, sem repetições, nesta ordem:

1. a lista deste projeto, [`lists/content/directories.txt`](../content/directories.txt) (MIT, Copyright (c) 2026 Murilo
   Barbosa);
2. [`raft-medium-directories.txt`](../../third-party/raft/README.md) (GPL-3.0 ou posterior, Copyright (c) 2011-2013 RAFT
   Team);
3. [`common_pt-br.txt`](../../third-party/seclists/README.md) (MIT, Copyright (c) 2018 Daniel Miessler, enviada ao
   SecLists por SQU4NCH).

## Licença

**`directories.txt` é distribuída sob a GPL-3.0 ou posterior**, porque inclui o `raft`. Ela é distribuída **sem nenhuma
garantia**. Usá-la num teste, sem redistribuir, não traz nenhuma obrigação de licença.

Quem a redistribuir precisa manter essa licença, este aviso e os créditos acima, e incluir três textos:

- o da GPL, em [`GPL-3.0-or-later.txt`](../../LICENSES/GPL-3.0-or-later.txt);
- o da MIT deste projeto, em [`LICENSE`](../../LICENSE);
- o da MIT do SecLists, em [`third-party/seclists/LICENSE`](../../third-party/seclists/LICENSE).

Os dois últimos são necessários porque a MIT pede que o aviso e a permissão acompanhem as partes que vieram dela. Os três
textos, as listas de origem e o programa que as junta estão em <https://github.com/murilobarbosa2002/wordlists-pt-br>.

No `REUSE.toml` a licença aparece como `GPL-3.0-or-later AND MIT`: o conjunto é GPL e os avisos MIT das partes continuam
valendo. Não é uma escolha entre as duas.

Quem precisa de uma lista sob MIT usa `lists/content/directories.txt`, que não contém nenhuma das outras.

## O que foi modificado

Modificada por este projeto desde 2026-12-23: as listas foram unidas na ordem acima, termos repetidos foram mantidos só
na primeira posição, as barras das pontas foram retiradas, e saíram os termos com espaço ou caractere invisível no nome
ou com cara de dado pessoal. A data de cada mudança seguinte está no histórico do arquivo, [na pasta de
agora](https://github.com/murilobarbosa2002/wordlists-pt-br/commits/main/lists/combined/directories.txt) e [na
anterior](https://github.com/murilobarbosa2002/wordlists-pt-br/commits/1c092d2128cb5b0750848e254a907c0c2451ce93016ac1774fd697b4eef0e728/combined/directories.txt),
`combined/`. As cópias sem alteração estão em [`third-party/`](../../third-party/README.md).

O arquivo é gerado por `wlbr-lists combine`. Não o edite à mão: o CI compara o que está no repositório com o que seria gerado.
