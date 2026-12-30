# ADR-0024: Toda mudança entra com a documentação dela em dia

## Status

Aceito (2026-12-27). Emendado (2026-12-30): a leitura antes de fechar uma versão inclui as páginas de `docs/guide`, para
onde foi parte do `README.md`. A decisão é a mesma.

## Contexto

A documentação técnica cita o código pelo nome. Em 2026-12-27, as páginas de `docs/contributing`, as de `.claude` e as
da raiz citavam funções, tipos e constantes mais de 150 vezes, e arquivos, mais de 400. Uma função que muda de nome
deixa uma página errada sem quebrar nenhum teste.

A regra existia em partes, cada uma sobre um assunto: uma convenção, um índice, o changelog, um bug, uma função movida.
O índice de `docs/contributing` pedia o conserto só das páginas da pasta. A lista de páginas a abrir só existia para um
comando ou uma opção, na skill `add-command`, que quem não usa o Claude Code não vê.

Uma revisão de toda a documentação, de tempos em tempos, corrige o que se acumulou, e a de 2026-12-27 fez isso. Entre
uma e outra, quem lê o repositório ou o site segue um texto errado.

## Decisão

- Toda mudança traz, no mesmo pull request, o conserto de toda página que ela deixou errada. Vale para todo texto do
  projeto.
- O pull request diz, na seção "Documentação", que páginas mudaram ou por que nenhuma precisou mudar.
- [Documentação em dia](../contributing/documentation-upkeep.md) diz como procurar e que páginas abrir para cada tipo de
  mudança. As outras páginas apontam para ela.
- Antes de fechar uma versão, o `README.md`, o `CONTRIBUTING.md` e as páginas de `docs/guide` e de `docs/contributing`
  são lidos contra o código.

## Consequências

- Uma mudança pequena no código pode pedir a leitura de várias páginas.
- Nenhuma ferramenta sabe se um texto ainda é verdade. A seção do pull request mostra que alguém olhou, e a revisão
  confere.
- A página de uma versão fechada, o registro antigo de um bug e o contexto de um ADR continuam contando o que valia na
  data deles.

## Rever quando

Uma página errada chegar à `main` por uma mudança que preencheu a seção "Documentação". Aí vale medir se um script
consegue achar o nome citado que sumiu do código.
