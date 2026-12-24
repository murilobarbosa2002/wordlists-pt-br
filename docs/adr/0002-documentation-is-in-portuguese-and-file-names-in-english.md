# ADR-0002: A documentação é em português, e os nomes de arquivo, em inglês

## Status

Aceito (2026-12-23)

## Contexto

O projeto é sobre vocabulário brasileiro, e quem o usa e contribui com ele lê português. Já os nomes de arquivo aparecem
em comandos, links e scripts: em português eles trariam acentos, que alguns sistemas e ferramentas tratam mal, e
conviveriam com nomes que as ferramentas exigem em inglês, como `README.md` e `CONTRIBUTING.md`.

## Decisão

- **Em português:** a documentação, os ADRs, o que está em `.claude`, as issues, os pull requests, os commits
  ([ADR-0005](0005-commit-messages-are-in-portuguese-detailed-and-checked.md)) e as mensagens que o CLI mostra.
- **Em inglês:** todo nome de arquivo e de pasta. O texto do código segue o
  [ADR-0003](0003-code-is-in-english-and-has-no-comments.md).
- **Exceção:** os textos de licença ficam no idioma original, porque uma tradução pode mudar o sentido.
- Termos de uso corrente em inglês, como worktree, branch, commit e hook, não são traduzidos.

## Consequências

- Quem não lê português não consegue contribuir com facilidade.
- Os nomes anteriores a esta decisão ainda estão em português: as pastas `setores/`, `sementes/`, `conteudo/` e
  `parametros/`, e arquivos do `wlbr`, de `config/`, dos hooks e dos modelos de issue. A issue #14 os renomeia, e isso
  muda o caminho que as pessoas usam nos comandos.
- Nenhuma ferramenta confere o idioma de uma página ou de um nome. Quem revisa confere.

## Rever quando

O projeto ganhar contribuidores ou usuários que não leem português.
