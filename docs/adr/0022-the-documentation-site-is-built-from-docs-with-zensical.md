# ADR-0022: O site da documentação é montado a partir de docs/, com o Zensical, no GitHub Pages

## Status

Aceito (2026-12-27)

## Contexto

A documentação só existia como arquivos no repositório, sem menu e sem busca. Quem queria usar as listas abria um
`README.md` de cerca de 2.000 palavras.

Um site traz três riscos. O texto pode passar a existir em dois lugares e divergir. O endereço pode sair do ar, ou passar
a custar. E a ferramenta que o monta roda no CI, com permissão de publicar.

Quatro ferramentas foram comparadas em 2026-12-27:

- **Material for MkDocs:** a mais madura, em fim de vida: só recebe correções, e até maio de 2027.
- **Zensical:** dos mesmos autores, em Python, lê a configuração do Material. Ainda é beta, e a caixa de busca só existe
  em inglês.
- **mdBook:** um programa só, em Rust, com a busca feita para inglês.
- **Starlight:** exige Node, e o projeto não tem uma terceira linguagem
  ([ADR-0008](0008-the-cli-is-in-rust-and-repository-tools-are-in-python.md)).

## Decisão

- **O site sai dos arquivos que já existem:** `docs/`, o `README.md` e as outras páginas da raiz e das listas. Nenhum
  texto é escrito só para ele.
- **O Zensical monta o site,** com a configuração no formato do MkDocs, em `mkdocs.yml`, o que facilita trocar de
  ferramenta. A troca não foi testada.
- **`scripts/site/build_site.py` faz tudo,** aqui e no CI: acerta os links que mudam de lugar, chama o Zensical e faz a
  busca ignorar acentos. Um link quebrado reprova o pull request.
- **O GitHub Pages hospeda,** em `murilobarbosa2002.github.io/wordlists-pt-br`. Só a `main` publica. É de graça para um
  repositório público, com até 1 GB por site e 100 GB de tráfego por mês, em dezembro de 2026.
- **As dependências do site são presas por versão e hash,** em `scripts/site/requirements.txt`. O job que publica não roda
  o código do repositório.
- **O site não tem análise de acesso** nem busca nada em outro serviço. O que o GitHub registra de quem o visita não foi
  conferido.

O guia está em [o site da documentação](../contributing/documentation-site.md).

## Consequências

- Uma página nova em `adr/`, `bugs/`, `contributing/` ou `releases/` entra no site e no menu sem mudar a configuração.
- O site mostra a `main`, e não a última versão publicada. Um texto sobre algo que ainda não saiu aparece antes.
- A busca só ignora acentos porque uma linha do Zensical é trocada depois da montagem. Se o código dele mudar, a montagem
  falha e diz o que olhar.
- Um dado que não devia ser público passa a ter mais um lugar de onde sair
  ([privacidade](../contributing/privacy.md#se-um-dado-vazar)).
- Os scripts do repositório continuam só com a biblioteca padrão. O Zensical é um programa à parte, como o `pre-commit`.

## Rever quando

O Zensical ficar sem manutenção, o GitHub Pages mudar as regras do plano gratuito, ou o projeto precisar mostrar a
documentação de mais de uma versão.
