---
name: pr-self-review
description: Revisar a sua própria mudança neste repositório antes de dizer que ela está pronta, fazer o commit ou abrir um pull request. Passa pelo que o lint e os testes não veem.
---

# Revisar a sua própria mudança

Leia o diff inteiro, arquivos novos também: `git status` e `git diff $(git merge-base origin/main HEAD)`.

1. **Escopo.** Cada linha serve à issue da branch? Nada temporário ficou para trás? Algo que pertence a outra issue?
2. **Dados e clientes.** Nenhum nome, domínio, IP, rota ou termo que só exista por causa de um cliente ou de um teste
   real; nenhum dado pessoal; nenhum segredo. Se o diff toca listas, fixtures, testes, documentação ou configuração,
   chame o agente `privacy-reviewer`. Se toca listas, use também a skill `review-lists`.
3. **Regras e programa** (`docs/contributing/architecture.md`). A regra está numa função pura, na biblioteca, e o disco
   e as mensagens, em `src/bin/wlbr` ou `src/bin/wlbr-lists`? O `main.rs` só despacha? O filtro de dados pessoais vem
   antes de qualquer escrita?
4. **Estilo** (`docs/contributing/code-style.md`). Nomes por extenso e em inglês, nenhum comentário, nenhum `unwrap`
   fora de teste (menos num valor fixo num `LazyLock`, como uma regex), nenhum `unsafe`, nenhum `#[allow]` sem `reason`.
   Estados como `enum`, e todo limite, caminho, marca ou frase repetida com nome e num lugar só, menos nos testes, que
   os escrevem por extenso.
5. **Onde roda.** Windows e Linux: caminhos com `Path` e `PathBuf`, nunca com `\` escrito à mão, e com `/` só num
   caminho fixo do repositório; quebra de linha LF; nada que dependa do fuso horário ou da ordem de uma pasta.
6. **Segurança** (`docs/contributing/security.md`). Uma URL ou um arquivo de fora é dado: não escolhe comando nem
   caminho. Nenhum comando montado com um valor dentro. O `wlbr` não usa a rede.
7. **Testes** (`docs/contributing/testing.md`). Cada um falha sem a mudança, e você o viu falhar. Nenhum faz rede real.
8. **Verificações.** Rode `just check` e `just hooks` até o fim, `just site` se mudou uma página e `just audit` se mexeu
   em dependências. O `just hooks` roda os testes de `scripts/`. Uma falha que não é sua ainda tem de ser contada, com a
   causa dela. Com tudo verde, se o diff toca `crates/`, `scripts/`, um `Cargo.toml`, o `clippy.toml`, o `justfile`
   ou `.github/workflows/`, chame o agente `architecture-reviewer`.
9. **Registros.** Entrada em `docs/releases/unreleased.md` (`record-change`, e `just changelog-check` passando), a causa
   em `docs/bugs` se um bug foi corrigido, um ADR se algo foi decidido (`create-adr`), e o conserto de toda página que a
   mudança deixou errada, pelos passos de `docs/contributing/documentation-upkeep.md`. O texto novo segue
   `docs/contributing/writing.md`: cada afirmação foi conferida, e o que não foi verificado está dito. Se a página é
   nova, ou se muda uma regra, o `README.md` ou uma página de `docs/guide`, chame o agente `writing-reviewer`.
10. **Commit e PR.** Cabeçalho `tipo(escopo): descrição` em português, com até 72 caracteres, e corpo de pelo menos 100,
    sem assinatura de IA; o PR começa por `Closes #N` e tem o título no mesmo padrão, com até 110. Mostre a mensagem e
    espere o ok antes de qualquer `git commit`.

Corrija o que encontrar, e então relate: o que mudou e por quê, o que você rodou e o resultado, e o que não foi
verificado.
