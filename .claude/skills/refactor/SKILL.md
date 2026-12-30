---
name: refactor
description: Mudar a estrutura do código do wlbr ou do wlbr-lists sem mudar o que ele faz, com prova a cada passo. Use para mover uma função, dividir um arquivo ou trocar um tipo.
---

# Refatorar sem mudar o comportamento

Refatorar muda a forma e deixa igual tudo o que se vê de fora: os arquivos gerados byte a byte, o texto em stdout e em
stderr e o código de saída. Se algum deles muda, não é refatoração: é outra issue.

Leia antes `docs/contributing/architecture.md`, `docs/contributing/testing.md` e, se o código vai mudar de arquivo,
`docs/adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md`.

1. **Escreva numa frase o que a forma atual atrapalha,** com um caso. "Mudar que URL o `target` manda conferir exige
   abrir o arquivo que também limpa os nomes" serve. "O arquivo está grande" não serve. Sem a frase,
   pare aqui. Mostre o plano ao mantenedor antes de editar.
2. **Siga os passos de "Refatorar com segurança",** em `docs/contributing/testing.md`: gravar a saída com
   `scripts/refactoring/cli_snapshot.py`, completar o teste que falta, mover antes de mudar e comparar a cada passo.
3. **Feche.** Procure com `git grep` cada função movida e o caminho antigo, inclusive em `docs` e `.claude`, e corrija
   as páginas que os citam, a começar pelas tabelas "quero mudar isto" e "Camadas" de `architecture.md`. Siga com
   `record-change` e `pr-self-review`.

Um defeito achado no caminho vira uma issue, e a saída errada continua igual até lá. A exceção é dado pessoal ou de
cliente: pare e avise o mantenedor.

## O que parece igual e não é

- **`generate --check` e `combine --check`:** os dois comparam uma lista e acusam uma que sobrou do mesmo jeito, mas só o
  primeiro tem cortes, e as mensagens de fora de sincronia diferem: a do primeiro mostra o caminho com o separador do
  sistema, e a do segundo, sempre com `/`. A frase de uma lista que sobrou usa o separador do sistema nos dois.
- **As três leituras de pasta, em `text_files.rs`, do `wlbr-lists`:** todas usam `entries_in`, que para num link que não
  consegue seguir. Uma regra mudada ali vale para o `generate`, o `verify`, o `diff` e o `combine --check`. O resto
  difere: `text_files_in` recusa uma subpasta e ordena, `visit_text_files` entra nela, não ordena e lê um arquivo por
  vez, e `entries_outside` só olha o primeiro nível. A frase de uma pasta que não abre também muda: a do `diff` é outra.
- **O `diff` aceita um arquivo que não é UTF-8,** com `from_utf8_lossy`, em `read_seclists_terms`. Uma leitura comum com
  `read_to_string` o faria falhar nele.
- **Dois valores iguais:** só junte numa constante os que mudam pelo mesmo motivo. O 4 de `MAX_DIGITS` e o do ano, em
  `target.rs`, são assuntos diferentes, e o 11 do tamanho de um celular e o da conta do CPF, em `pii.rs`, também.
- **A ordem do `verify` é a do texto:** "linha 10" vem antes de "linha 2", porque o comando ordena pelas frases. Ordenar
  pelo `Problem` muda a saída.
- **A ordem de `build_list` é o produto.** Um termo que muda de lugar muda as listas publicadas.
- **Dois arquivos com o mesmo nome:** `src/generate.rs` é a regra, e `src/bin/wlbr-lists/generate.rs`, o comando. Ao
  citar um deles, escreva a pasta do segundo.
- **As frases de abrir, procurar e ler, em `messages.rs`, do `wlbr`, e em `text_files.rs`, do `wlbr-lists`:** são
  iguais hoje, mas uma é lida por quem testa, e a outra, por quem mantém as listas. Não as junte.
- **A pasta `crates/wlbr` não muda de nome:** `is_inside_the_repository` reconhece o repositório por ela.
