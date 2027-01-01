# ADR-0026: O projeto entrega listas e um programa, e os nomes dos dois ficam

## Status

Aceito (2027-01-01)

## Contexto

O repositório nasceu como `wordlists-pt-br`, e o `wlbr` era o programa que gerava e conferia as listas. Hoje ele é outra
coisa: lê o que alguém juntou num teste, monta a lista daquele alvo e aponta as linhas com senha, chave e documento. Da
`0.1.0-rc.0` até o commit `55bdeb4c`, sem contar os merges, 52 dos 130 commits mexem em `crates/wlbr`, e 7, nas listas ou
no vocabulário.

O nome do repositório fala só das listas, e os textos de abertura também falavam: o `README.md`, que é a capa do site,
explicava o programa na linha 65. Trocar o nome do repositório, o do programa ou os dois foi pesado:

- **O site muda de endereço e o antigo para de funcionar.** O GitHub redireciona a página do repositório e os comandos do
  `git`, e não redireciona o site
  ([a documentação](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository)).
- **O endereço do site está na ajuda do programa publicado,** que não se troca
  ([ADR-0021](0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)).
- **O atestado de um pacote guarda o nome do repositório no dia da compilação.** O `gh attestation verify --repo` com
  outro nome recusa o pacote da `0.1.0-rc.5`. Com o repositório já renomeado, não foi testado.
- **O nome do programa está em mais de 90 arquivos,** sem contar os que só citam o `wlbr-lists`, e o
  `crates/wlbr/Cargo.toml` é a marca que impede gravar a lista de um alvo dentro do repositório ([ADR-0017](0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).

O que se carrega no `ffuf` continua sendo uma lista de palavras, pronta ou montada para um alvo, e o relato do `wlbr` é
sobre o material de que ela sai. O nome está incompleto, e não errado, e um nome novo com os mesmos textos deixaria a
mesma dúvida.

## Decisão

- O repositório continua `wordlists-pt-br`, e o programa, `wlbr`.
- O projeto se apresenta como duas coisas, com o mesmo peso. O título do `README.md` e o nome do site são
  "wordlists-pt-br e wlbr", e a abertura do `README.md` diz o que é cada uma.
- A descrição do site, a do repositório no GitHub e o card do perfil dizem o mesmo. A ajuda do `wlbr` diz o que o
  programa faz: monta a lista do alvo e aponta o que reconhece no material dela.
- O `README.md` diz também o que o projeto não faz e o que vem. "O que vem" só cita issues abertas, sem data nem ordem.

O que abrir quando uma dessas coisas muda está em
[documentação em dia](../contributing/documentation-upkeep.md#o-que-abrir-para-cada-mudança).

## Consequências

- Nenhum link, atestado nem comando publicado deixa de funcionar.
- Quem lê só o nome do repositório ainda não sabe que há um programa.
- O repositório divide o nome com outros dois do GitHub, de listas de nomes e sobrenomes.
- "O que vem" fica velho se ninguém o acertar ao abrir e fechar uma issue, e nenhum teste confere isso. O `README.md` é
  lido antes de [fechar cada versão](../releases/README.md#fechar-uma-versão).
- Trocar o nome depois da versão final custa mais: o endereço do site e o atestado dela ficam com o nome antigo.

## Rever quando

O `wlbr` passar a fazer algo além de montar listas e apontar o que há no material delas, ou o site ganhar um domínio
próprio, que tira o nome do repositório do endereço.
