# Changelog

Todas as mudanças relevantes ficam neste arquivo. O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado

- Estrutura inicial do repositório, licença MIT e documentos de comunidade.
- CLI `wlbr` em Rust com os subcomandos `coletar`, `normalizar`, `ranquear`, `gerar`, `verificar` e `diff`. O `benchmark` existe, mas ainda não está implementado.
- Filtro de dados pessoais (CPF e CNPJ com dígito verificador, e-mail, telefone e token longo) que roda antes de qualquer escrita em disco.
- Listas em `setores/` e `sementes/parametros.txt`: um núcleo comum a todo sistema, oito setores, ações e nomes de parâmetro. As listas geradas `conteudo/diretorios.txt`, `conteudo/diretorios-top1k.txt` e `parametros/parametros.txt` trazem as variações (sem acento, hífen, sublinhado, `camelCase`, plural em português). Sem coleta de sites.
- Lista combinada em `combined/directories.txt`, gerada por `wlbr combine`: a lista do projeto, o `raft` e a lista em português do SecLists, sem repetições. Ela é GPL-3.0 ou posterior; o código e as listas do projeto continuam MIT.
- Uma lista por tecnologia em `frameworks/`: 263 arquivos com os caminhos de frameworks, produtos e plataformas, 79 deles de sistemas e integrações do Brasil (TOTVS, SEI, PJe, NFS-e, Pix, VTEX e outros). O índice e os cuidados de uso estão em `frameworks/README.md`.
- Nomes comuns em inglês e em português na lista de caminhos, que passa a começar pelos termos mais usados em projetos brasileiros, caminhos que revelam a tecnologia do alvo, como `wp-json` e `_next/static`, e mais marcas de integração. Na medição com projetos públicos, as primeiras 500 linhas passam de 33,6% para 55,7% das rotas de cada projeto.
- Mais de mil nomes na lista de parâmetros, com os de produtos e integrações.
- Diretiva `#! literal` nos arquivos manuais, para caminhos exatos que não aceitam variação nem minúsculas.
- `justfile` com `just check`, o mesmo comando local e no CI, e CI em Linux e Windows.
