# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O texto do projeto no perfil do mantenedor no GitHub passa a ser mantido neste repositório, em inglês, e
  muda junto com o projeto.

## Documentação

### O card do perfil

O card do perfil, `.github/profile-card.md`, é o texto, em inglês, que o README do perfil do mantenedor no GitHub mostra
sobre o projeto. Um workflow do perfil o lê na `main` todo dia e troca os marcadores, como o da versão publicada e o do
número de listas por tecnologia.

**Por quê.** O texto ficava guardado no repositório do perfil e atrasava a cada mudança daqui.

**Como funciona.** O ADR-0025 abre a exceção ao ADR-0002 e pede que o card mude no mesmo pull request da mudança que ele
descreve. A tabela de documentação em dia diz quando conferi-lo, e o card entrou na leitura de antes de fechar uma
versão. As tags do card citam só o que o projeto já faz, e uma versão publicada não tira o aviso de que ele está em
desenvolvimento.

**Onde está.** `.github/profile-card.md`, o ADR-0025, a emenda no ADR-0002,
[`docs/contributing/documentation-upkeep.md`](../contributing/documentation-upkeep.md#o-card-do-perfil) e o que fazer se
um dado [vazar pelo card](../contributing/privacy.md#se-um-dado-vazar).

**Limites.** Nenhuma ferramenta daqui confere se o card diz o mesmo que o `README.md`. O perfil só muda depois que o
workflow de lá abre um pull request e ele é aceito. Um marcador desconhecido, ou um padrão que não acha nenhum arquivo,
faz o workflow falhar, e o perfil fica como estava. Se o arquivo some ou muda de nome, o perfil volta ao texto guardado
lá, se ainda houver um, ou mantém o que já mostra, sem aviso.

**Referências.** [ADR-0025](../adr/0025-the-profile-card-is-in-english-and-changes-with-the-project.md).
