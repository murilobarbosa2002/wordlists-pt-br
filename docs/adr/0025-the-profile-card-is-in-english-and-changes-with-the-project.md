# ADR-0025: O card do perfil é em inglês e muda junto com o projeto

## Status

Aceito (2026-12-28)

## Contexto

O README do perfil do mantenedor no GitHub
([`murilobarbosa2002/murilobarbosa2002`](https://github.com/murilobarbosa2002/murilobarbosa2002)), em inglês, mostra
este projeto em destaque. Um workflow de lá roda todo dia, lê `.github/profile-card.md` na `main` e copia o texto. Na
cópia, `{{release}}` vira o nome da tag da última versão publicada, inclusive de um pré-lançamento, como
`v0.1.0-rc.2`, e `{{count:padrão}}`, o número de arquivos que batem com o padrão.

Com o texto guardado só no perfil, cada mudança daqui exigia lembrar de editar o outro repositório. O
[ADR-0002](0002-documentation-is-in-portuguese-and-file-names-in-english.md) põe toda a documentação em português, mas
um texto em português ficaria sozinho no meio do perfil.

## Decisão

- O card do perfil, `.github/profile-card.md`, é o texto do projeto no perfil e é escrito em inglês. É uma exceção ao
  ADR-0002, como os textos de licença. O caminho é o único que o workflow do perfil lê, e fica fora de `docs/`, que vira
  o [site da documentação](../contributing/documentation-site.md).
- Os marcadores aceitos são `{{release}}`, `{{#release}}...{{/release}}`, `{{^release}}...{{/release}}` e
  `{{count:padrão}}`. Qualquer outro faz o workflow do perfil falhar sem mudar nada.
- Um pull request que muda o que o card descreve muda o card no mesmo trabalho. O card diz o mesmo que o `README.md`:
  nada planejado aparece como pronto. Quando conferi-lo está em
  [documentação em dia](../contributing/documentation-upkeep.md#o-card-do-perfil).

## Consequências

- O perfil acompanha o projeto sem commit à mão no outro repositório. O número de listas por tecnologia e o de ADRs
  saem de `{{count:padrão}}` e mudam sozinhos.
- Passa a existir um texto em inglês para manter em dia. Nenhuma ferramenta daqui confere se ele bate com o
  `README.md`: quem revisa confere.
- O perfil só muda depois que o workflow de lá roda, todo dia ou à mão, e o pull request que ele abre no perfil é
  aceito.
- Um marcador desconhecido, ou um padrão que não acha nenhum arquivo, faz o workflow falhar, e o perfil inteiro fica
  como estava, com o card dos outros projetos. Mover a pasta que um `{{count:padrão}}` conta tem esse efeito até o card
  mudar.
- Se o arquivo some ou muda de nome, o workflow não falha: o perfil volta ao texto guardado lá, se ainda houver um, ou
  mantém o que já mostra, e nada avisa.

## Rever quando

O perfil deixar de mostrar o projeto, ou a documentação passar a ser em inglês.
