# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A página da lista do alvo fica só com os passos e os cuidados. O que o `wlbr` lê e aponta e o que foi
  medido ganham cada um a sua página. O programa e as listas não mudam.

## Documentação

### A página da lista do alvo vira três

[A lista do alvo](../guide/target-list.md) traz só os passos: montar a lista, conferir, tirar as ações e rodar, com um
resumo de quanto ela acha e do que pode passar. O resto foi para duas páginas novas. Antes, uma página de 10 mil
palavras tinha tudo, e a de agora tem 1.600.

**Por quê.** Quem quer montar e rodar uma lista não precisa da maior parte daquele texto, e os avisos que mudam o que a
pessoa faz num teste se perdiam no meio dos casos raros.

**Como funciona.** [O que o `wlbr` lê e aponta](../guide/target-list-reference.md) é a referência: os arquivos e os
formatos, o que vai para a lista e o que cada aviso quer dizer. [O que foi medido na lista do
alvo](../guide/target-list-measurements.md) tem as rotas que ela achou, quantas senhas, de cada 100, ainda passam e cada
forma conhecida em que isso acontece. Os textos mudaram de lugar sem perder caso nem número.

**O que é novo no texto.** O resumo traz uma tabela com as cinco formas comuns em que mais senhas passam. A página das
medidas ganha uma delas, que o guia não citava: num login com uma `/` no caminho, num log ou numa URL, como em
`GET /login/maria/Abc123`, passam 47 de cada 100 senhas, também numa pasta. Os passos dizem agora que saem duas listas,
que um log de vários sites precisa ser separado antes e que a especificação OpenAPI fica fora da pasta: os três avisos
estavam longe do comando.

**Onde está.** As três páginas, o menu do site, em `mkdocs.yml`, o [mapa da documentação](../README.md) e a tabela de
[documentação em dia](../contributing/documentation-upkeep.md#o-que-abrir-para-cada-mudança), que diz qual delas abrir.

**Limites.** O nome do arquivo `target-list.md` não muda, porque o endereço dele está na ajuda dos programas já
publicados, e dois títulos dele também não, porque as páginas de versões fechadas apontam para eles
([o site](../contributing/documentation-site.md#publicação)). Um link de fora para uma seção que mudou de página abre o
começo de A lista do alvo, que aponta para as outras duas.

**Referências.** [ADR-0006](../adr/0006-every-fixed-bug-is-recorded-with-its-root-cause.md) e
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md), emendados para dizer
onde os limites ficam.
