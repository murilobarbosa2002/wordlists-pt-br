# Como o changelog funciona

O projeto tem **um** histórico, o técnico, feito para quem desenvolve e mantém o `wlbr` e as listas.

| | |
| --- | --- |
| Onde | Esta pasta, com um índice em [`CHANGELOG.md`](../../CHANGELOG.md) |
| O que diz | Tudo: o motivo, como funciona, os arquivos, os contratos, os limites, as falhas de segurança e o que não foi verificado |
| Para quem usa | Cada entrada traz uma linha `**Para quem usa:**`, que vira o texto da GitHub Release |

`CHANGELOG.md` é **só a tabela de índice**. Ele é gerado a partir das páginas desta pasta, então não pode discordar
delas, e a conferência recusa uma edição à mão.

Toda mudança é registrada no mesmo trabalho que a fez, no `unreleased.md`. Uma versão lançada nunca é editada: o que
mudou depois vai para o `unreleased.md` e sai na próxima.

## Os arquivos

| Arquivo | O que é |
| --- | --- |
| [`unreleased.md`](unreleased.md) | Tudo o que mudou desde a última versão e ainda não saiu |
| `X.Y.Z.md` | Uma página por versão fechada, como `0.1.0.md`. Um pré-lançamento leva um sufixo: `0.1.0-rc.0.md` |
| `README.md` | Este guia |

## Registrar uma mudança

1. Escreva em [`unreleased.md`](unreleased.md), na seção certa: **Adicionado**, **Alterado**, **Corrigido**,
   **Removido**, **Segurança**, **Build e publicação**, **Testes** ou **Documentação**, **nessa ordem**.
2. Nas cinco primeiras seções, toda entrada precisa da linha `**Para quem usa:**`, com o que muda para quem usa as
   listas ou o CLI, ou o motivo de não aparecer ("não aparece, porque é uma regra interna"). Build, Testes e
   Documentação não precisam dela.
3. Se a mudança corrige um bug, registre-o também em [`docs/bugs`](../bugs/README.md), com a causa raiz.
4. Rode `just changelog-index` e `just changelog-check`. O `just check` também confere.

Descreva a mudança em relação à última versão lançada, não passo a passo. Um trabalho que continua outro já registrado
atualiza a mesma entrada. Um defeito que nasceu e morreu antes do lançamento não é correção para quem usa.

### Uma entrada

```md
### Título que diz o que mudou

O que muda, em um parágrafo, e como era antes.

**Por quê.** O problema que motivou.

**Como funciona.** As regras que alguém precisa conhecer antes de mexer.

**Onde está.** Os arquivos por onde começar.

**Limites.** O que não funciona e o que não foi verificado.

**Testes.** O que cobre a mudança.

**Referências.** ADR, documentos e commits.

**Para quem usa:** o que a pessoa percebe, em palavras simples.
```

Use só os campos que têm o que dizer. **Limites** não é opcional quando existe algo que não foi verificado: diga que não
foi, em vez de omitir.

A entrada que vai para a GitHub Release não leva nada interno: caminhos, nomes de código, commits, endereços ou
detalhes de segurança que não sejam públicos.

### O cabeçalho do `unreleased.md`

```md
# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Duas ou três frases com o que esta versão traz.
```

O `Resumo` vira o resumo da página da versão e a primeira linha da GitHub Release. `Nenhuma mudança ainda.` é o valor
de um `unreleased.md` vazio, e impede fechar a versão.

## Fechar uma versão

```bash
just release 0.1.0
```

O comando:

1. roda a conferência e se recusa a continuar se ela reprovar;
2. recusa se não houver mudanças, se o `Resumo` ainda for `Nenhuma mudança ainda.`, se a versão já existir ou se ela não
   for maior que a última;
3. cria `docs/releases/0.1.0.md` com data, situação (`Lançada`, ou `Pré-lançamento` se a versão tem sufixo), resumo, a
   base (a versão anterior) e todas as seções do `unreleased.md`;
4. zera o `unreleased.md`;
5. muda a versão do workspace em `Cargo.toml` e a do `wlbr` em `Cargo.lock`;
6. refaz o `CHANGELOG.md`.

Revise o resultado, faça o commit **numa branch de uma issue** (`chore(release): fecha a versão 0.1.0`) e abra o pull
request. Nada escreve direto na `main`.

O workflow que publica a tag, os binários e os checksums a partir da página da versão é outro trabalho: este guia só
cobre o que fica no repositório.
