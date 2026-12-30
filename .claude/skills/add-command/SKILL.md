---
name: add-command
description: Acrescentar um comando ou uma opção ao wlbr ou ao wlbr-lists, da regra ao teste e à documentação. Use quando a issue pede um subcomando novo ou uma opção que muda o que um comando faz.
---

# Acrescentar um comando

Leia antes `docs/contributing/architecture.md`, `docs/contributing/security.md` e `docs/contributing/testing.md`.

1. **Antes do código, responda e combine com o mantenedor:**
   - Uma opção num comando que já existe resolve?
   - Quem o usa? O que se usa num teste entra no `wlbr`, que se publica. O que serve a quem mantém as listas entra no
     `wlbr-lists`, que não se publica (ADR-0019).
   - Ele usa a rede? O ADR-0018 exige um ADR novo.
   - Ele lê ou grava dados de um alvo? Vale o ADR-0017: nada dentro do repositório, e só em arquivos novos.
   - Qual é o nome, em inglês, o que ele lê, o que escreve e quando sai com erro?
2. **Ponha cada parte no seu lugar.** Os caminhos são de `crates/wlbr`. No `wlbr-lists`, são os mesmos em
   `crates/wlbr-lists`, com `bin/wlbr-lists` no lugar de `bin/wlbr`:

   | Parte | Onde |
   | --- | --- |
   | A regra: texto entra, dado sai | `src/X.rs`, com `pub mod X` em `lib.rs` |
   | Argumentos e ajuda | `Command`, em `src/bin/wlbr/cli.rs` |
   | Ler, gravar, mensagens e código de saída | `src/bin/wlbr/X.rs`, com `mod X` em `main.rs` |

   Nada solto em `src/bin/`: ali cada arquivo vira outro binário. Ler uma pasta de listas, comparar, gravar e apagar uma
   lista já têm função, em `text_files.rs`, do `wlbr-lists`. O `clippy` recusa disco e tela na biblioteca.

   Um limite, um caminho ou uma marca nova ganha nome, e um valor pelo qual o código decide é um `enum`: veja
   "Literais", em `docs/contributing/code-style.md`.

3. **Escreva de dentro para fora:** a regra com o teste no mesmo arquivo, a leitura e a gravação, a variante em
   `Command` e o braço em `run`, que o compilador cobra. Por fim, o teste do comando inteiro.
4. **Siga a forma de `create_target_lists`:** confere o que pode impedir a gravação, lê, chama a regra (`count_names`,
   um texto por vez, e `build_target_lists`), grava e monta o relato. Se a regra precisa abrir um arquivo no meio,
   leia-o antes e passe o texto.
5. **Cumpra o contrato do CLI:**
   - Código de saída, stdout e stderr seguem `docs/contributing/code-style.md`, seção Erros. Um erro sobe com `?` e
     `with_context`.
   - O filtro de dado pessoal roda antes de gravar, e a mensagem dá o número da linha, nunca o dado.
   - A ajuda vai em `#[command(about = "...")]` e `#[arg(help = "...")]`, em português.
   - Um comando do `wlbr-lists` que escreve um arquivo versionado ganha `--check`, com uma função só dele, como
     `run_generate_check`, escolhida no `match` de `run`, que acusa a lista que falta, a que difere e, com
     `find_leftovers`, a que sobrou na pasta. Ganha também uma linha em `just lists` e a mesma chamada no hook
     `lists-in-sync`, do `.pre-commit-config.yaml`, que repete os comandos. Uma pasta nova de listas entra em
     `LIST_FOLDERS`, de `repository.rs`, e no modelo de issue citado em `docs/contributing/lists.md`.
6. **Teste o comando inteiro** na pasta `tests` do pacote, com `cargo_bin_cmd!`, numa pasta temporária e com dados
   inventados: o que ele grava, a mensagem, o código de saída, cada recusa sem deixar arquivo para trás e duas
   execuções seguidas. Tire o filtro ou a recusa e veja o teste falhar. No `wlbr`, acrescente o nome a
   `the_published_program_only_has_what_a_test_uses`.
7. **Atualize as páginas** da linha "Um comando, uma opção ou uma mensagem", na tabela de
   `docs/contributing/documentation-upkeep.md`. Um comando do `wlbr` ganha a página dele em `docs/guide`, como o
   `target`, e entra na seção "O CLI `wlbr`" do `README.md`. Em `testing.md`, é o número de casos que o
   `cli_snapshot.py` cobre.
8. **Feche** com um caso novo em `CASES`, de `scripts/refactoring/cli_snapshot.py`, e com `record-change` e
   `pr-self-review`.

Não crie `trait` nem `struct` por comando, camada que só repassa a chamada nem arquivo `utils`. O `match` de `run` já é
a lista dos comandos.
