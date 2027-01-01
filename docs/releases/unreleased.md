# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Uma parte do ensaio com três sistemas instalados foi repetida com o programa publicado da `0.1.0-rc.5`, e
  as listas do repositório acharam as mesmas rotas.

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
