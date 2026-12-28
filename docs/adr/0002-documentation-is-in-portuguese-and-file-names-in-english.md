# ADR-0002: A documentação é em português, e os nomes de arquivo, em inglês

## Status

Aceito (2026-12-23). Emendado (2026-12-27): a ajuda e os erros de argumento do CLI têm partes em inglês. A decisão é a
mesma. Emendado (2026-12-28): o card do perfil, `.github/profile-card.md`, com o texto do projeto no perfil do
mantenedor, é em inglês
([ADR-0025](0025-the-profile-card-is-in-english-and-changes-with-the-project.md)). A regra para o resto é a mesma.

## Contexto

O projeto é sobre vocabulário brasileiro, e quem o usa e contribui com ele lê português. Já os nomes de arquivo aparecem
em comandos, links e scripts: em português eles trariam acentos, que alguns sistemas e ferramentas tratam mal, e
conviveriam com nomes que as ferramentas exigem em inglês, como `README.md` e `CONTRIBUTING.md`.

## Decisão

- **Em português:** a documentação, os ADRs, o que está em `.claude`, as issues, os pull requests, os commits
  ([ADR-0005](0005-commit-messages-are-in-portuguese-detailed-and-checked.md)) e as mensagens que o CLI mostra.
- **Em inglês:** todo nome de arquivo e de pasta. O texto do código segue o
  [ADR-0003](0003-code-is-in-english-and-has-no-comments.md).
- **Exceções:** os textos de licença ficam no idioma original, porque uma tradução pode mudar o sentido. O card do
  perfil, `.github/profile-card.md`, com o texto do projeto no perfil do mantenedor, é em inglês
  ([ADR-0025](0025-the-profile-card-is-in-english-and-changes-with-the-project.md)).
- Termos de uso corrente em inglês, como worktree, branch, commit e hook, não são traduzidos.

## Consequências

- Quem não lê português não consegue contribuir com facilidade.
- Os títulos da ajuda do `wlbr`, como "Usage" e "Options", e os erros de argumento saem em inglês: quem os escreve é a
  biblioteca `clap`. As descrições dos comandos e as outras mensagens são em português.
- Os nomes anteriores a esta decisão, como `setores/` e `conteudo/`, foram trocados de uma vez, antes da primeira
  versão, e deixaram de funcionar.
- Nenhuma ferramenta confere o idioma de uma página ou de um nome. Quem revisa confere.

## Rever quando

O projeto ganhar contribuidores ou usuários que não leem português.
