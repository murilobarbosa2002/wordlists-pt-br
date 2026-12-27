# ADR-0012: Dados de clientes e de testes reais nunca entram no repositório

## Status

Aceito (2026-12-23). Emendado (2026-12-26): a referência à origem dos termos passa ao
[ADR-0018](0018-wlbr-does-not-collect-sites.md). A decisão é a mesma.

## Contexto

Um projeto de listas para testes de invasão atrai, de quem contribui, palavras vistas em sistemas de clientes. Mas o
repositório é público, e um nome, uma rota ou um termo que só existe num cliente pode identificá-lo, mesmo sem o nome da
empresa ao lado. O sigilo de um teste não termina quando ele acaba, e o que chega ao GitHub não se apaga de verdade:
fica no histórico, nas referências dos pull requests e nas cópias.

## Decisão

- Nada que venha de um cliente ou de um teste real entra em arquivo, issue, pull request, commit ou mensagem de erro,
  **nem anonimizado**. Isso inclui nome, domínio, IP, rota e termo.
- Pastas de trabalho de clientes não são abertas para tirar vocabulário. Os termos vêm de fonte pública ou de
  conhecimento geral ([ADR-0018](0018-wlbr-does-not-collect-sites.md)).
- O hook `scripts/hooks/block_client_terms.py` recusa um commit que cite um nome da lista local
  `.git/blocked-clients.txt`, que nunca é versionada.
- Se um dado desses aparecer, o trabalho para e quem mantém o repositório é avisado.

O que fazer em cada caso está em [privacidade](../contributing/privacy.md).

## Consequências

- As listas podem ficar sem termos úteis que só aparecem em sistemas fechados. Na dúvida, o termo sai.
- O hook lê também o nome antigo da lista, `.git/bloqueio-clientes.txt`, para ela não deixar de valer em silêncio.
- O hook só conhece os nomes que alguém escreveu na lista, e ela só existe na máquina de quem a criou. O resto depende
  de revisão.

## Rever quando

A regra não tem condição de revisão. O que pode mudar são as ferramentas que a garantem.
