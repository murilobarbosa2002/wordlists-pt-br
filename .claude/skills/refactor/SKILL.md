---
name: refactor
description: Mudar a estrutura do código do wlbr sem mudar o que ele faz, com prova a cada passo. Use para mover uma função, dividir um arquivo, trocar um tipo ou fazer um dos passos 4 e 5 do ADR-0019.
---

# Refatorar sem mudar o comportamento

Refatorar muda a forma e deixa igual tudo o que se vê de fora: os arquivos gerados byte a byte, o texto em stdout e em
stderr e o código de saída. Se algum deles muda, não é refatoração: é outra issue.

Leia antes `docs/contributing/architecture.md`, `docs/contributing/testing.md` e, se o código vai mudar de arquivo,
`docs/adr/0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md`.

1. **Escreva numa frase o que a forma atual atrapalha,** com um caso. "Mudar a mensagem de erro ao gravar a lista do
   `combine` exige abrir a biblioteca, que só devia ter regras" serve. "O arquivo está grande" não serve. Sem a frase,
   pare aqui. Mostre o plano ao mantenedor antes de editar.
2. **Siga os passos de "Refatorar com segurança",** em `docs/contributing/testing.md`: gravar a saída com
   `scripts/refactoring/cli_snapshot.py`, completar o teste que falta, mover antes de mudar e comparar a cada passo.
3. **Feche.** Procure com `git grep` cada função movida e o caminho antigo, inclusive em `docs` e `.claude`, e corrija
   as páginas que os citam, a começar pelas três tabelas de `architecture.md`. Siga com `record-change` e
   `pr-self-review`.

Um defeito achado no caminho vira uma issue, e a saída errada continua igual até lá. A exceção é dado pessoal ou de
cliente: pare e avise o mantenedor.

## O que parece igual e não é

- **`generate --check` e `combine --check`:** os dois decidem igual o que está fora de sincronia, mas não escrevem igual.
  O primeiro mostra o caminho com o separador do sistema, e o segundo, sempre com `/`. Juntar as mensagens muda a saída.
- **As três leituras de pasta:** `text_files_in` não entra em subpastas e ordena. `find_problems_in_folders` e
  `read_terms_in_folder` entram, e param num link que não conseguem seguir. Antes de juntar duas, compare o que cada uma
  faz com uma pasta ausente ou vazia.
- **`read_terms_in_folder` aceita um arquivo que não é UTF-8,** com `from_utf8_lossy`. Uma leitura comum com
  `read_to_string` faria o `diff` falhar nele.
- **A mesma regra em dois lugares:** `read_terms_in_folder` e `compare` tiram a barra e passam para minúsculas, cada
  uma por sua conta. Mude as duas ou nenhuma.
- **A ordem do `verify` é a do texto:** "linha 10" vem antes de "linha 2". Trocar a frase por um tipo muda a saída.
- **A ordem de `build_list` é o produto.** Um termo que muda de lugar muda as listas publicadas.
- **Dois arquivos com o mesmo nome:** `src/generate.rs` é a regra, e `src/bin/wlbr/generate.rs`, o comando. Ao citar um
  deles, escreva a pasta do segundo.
- **A pasta `crates/wlbr` não muda de nome:** `is_inside_the_repository` reconhece o repositório por ela.
