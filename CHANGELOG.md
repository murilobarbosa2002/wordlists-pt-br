# Changelog

Todas as mudanças relevantes ficam neste arquivo. O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado

- Estrutura inicial do repositório, licença MIT e documentos de comunidade.
- CLI `wlbr` em Rust com os subcomandos `coletar`, `normalizar`, `ranquear`, `gerar`, `verificar` e `diff`. O `benchmark` existe, mas ainda não está implementado.
- Filtro de dados pessoais (CPF e CNPJ com dígito verificador, e-mail, telefone e token longo) que roda antes de qualquer escrita em disco.
- Listas em `setores/` e `sementes/parametros.txt`: um núcleo comum a todo sistema, oito setores, ações e nomes de parâmetro. As listas geradas `conteudo/diretorios.txt`, `conteudo/diretorios-top1k.txt` e `parametros/parametros.txt` trazem as variações (sem acento, hífen, sublinhado, `camelCase`, plural em português). Sem coleta de sites; a medição de eficácia ainda é preliminar.
- Lista combinada em `combined/directories.txt`, gerada por `wlbr combine`: a lista do projeto, o `raft` e a lista em português do SecLists, sem repetições. Ela é GPL-3.0 ou posterior; o código e as listas do projeto continuam MIT.
- `justfile` com `just check`, o mesmo comando local e no CI, e CI em Linux e Windows.
