# Changelog

Todas as mudanças relevantes ficam neste arquivo. O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado

- Estrutura inicial do repositório, licença MIT e documentos de comunidade.
- CLI `wlbr` em Rust com os subcomandos `coletar`, `normalizar`, `ranquear`, `gerar`, `verificar` e `diff`. O `benchmark` existe, mas ainda não está implementado.
- Filtro de dados pessoais (CPF e CNPJ com dígito verificador, e-mail, telefone e token longo) que roda antes de qualquer escrita em disco.
- Listas manuais iniciais em `setores/` e `sementes/parametros.txt` e as listas geradas `conteudo/diretorios.txt` e `parametros/parametros.txt`, com variações (sem acento, hífen, sublinhado, `camelCase`, plural em português). Sem coleta e sem medição de eficácia.
- `justfile` com `just check`, o mesmo comando local e no CI, e CI em Linux e Windows.
