# O site da documentação

O site fica em <https://murilobarbosa2002.github.io/wordlists-pt-br/> e é montado a partir dos arquivos deste
repositório. Não edite o site: mude a página aqui, e ele muda no próximo merge na `main`. O porquê está no
[ADR-0022](../adr/0022-the-documentation-site-is-built-from-docs-with-zensical.md).

## Montar na sua máquina

```bash
python -m pip install --require-hashes --only-binary=:all: -r scripts/site/requirements.txt
just site
python -m http.server --bind 127.0.0.1 --directory target/site/html
```

O último comando mostra o site em `http://localhost:8000`. No Ubuntu, ative antes o ambiente virtual de [montar a
máquina](setup.md#o-python-no-ubuntu): sem ele, o `pip` recusa. Em outro sistema, crie um se não quer essas dependências
no seu Python.

## O que entra

- **Toda página de `docs/`,** no mesmo caminho, menos o `docs/README.md`, que vira `map.md`.
- **As páginas de fora de `docs/`** que estão em `PAGES_WITH_ANOTHER_PATH`, em `scripts/site/prepare_pages.py`: o
  `README.md` da raiz é a capa, e o `SECURITY.md`, o `CONTRIBUTING.md` e os guias das listas ganham um endereço.
- **Um trecho só para o GitHub** fica entre as linhas `<!-- só no GitHub -->` e `<!-- fim -->`, e não aparece no site.
- **Não entram** o `CLAUDE.md` e o que está em `.claude`, que são instruções para o Claude Code.

## O menu

O menu está em `nav`, no `mkdocs.yml`. As pastas `adr/`, `bugs/`, `contributing/` e `releases/` entram inteiras, na
ordem do nome do arquivo, e o título de cada página é o `#` dela. As de `guide/` são postas uma a uma, na ordem em que
alguém precisa delas. Uma página nova em outro lugar só aparece no menu se for acrescentada ali. Dê sempre um título à
pasta, como em `Decisões: adr/`: sem ele, o menu mostra "None", e um teste recusa.

## Links

Escreva o link como sempre, com o caminho relativo dentro do repositório. A montagem o acerta:

| O link leva a | No site, ele abre |
| --- | --- |
| Uma página que está no site | A página do site |
| Outro arquivo ou pasta do repositório | O arquivo no GitHub |
| Um arquivo que não existe | Nada: a montagem falha e diz a página e o link |

Uma âncora mantém os acentos, como no GitHub. Não aponte para um título que se repete na página, porque o número da
âncora pode ser outro. Use só o que os dois mostram: um recurso próprio do Zensical, como um quadro de aviso, sai como
texto estranho no GitHub. Um link para outro site não é conferido. Dentro de um item de lista, recue com 4 espaços um
bloco de código ou uma lista, e deixe uma linha em branco antes do próximo item: sem isso, o GitHub mostra certo e o
site quebra. A montagem recusa isso, um link que começa por barra ou tem título, e uma imagem do repositório, que ainda
não tem lugar no site.

No código de uma tabela, escreva a `|` como `\|`: sem a barra invertida, o GitHub parte a coluna ali. A montagem tira a
barra, porque o Zensical a mostraria. Nada confere se ela faltou: o site sai certo, e só o GitHub quebra.

## Publicação

O workflow `site.yml` monta o site em todo pull request e publica quando a `main` muda
([CI](ci.md#o-que-cada-job-roda)). O endereço antigo de uma página que mudou de nome para de funcionar. O de [a lista do
alvo](../guide/target-list.md) vai na ajuda do `wlbr target` das versões publicadas depois da `0.1.0-rc.3`: não mude o
nome desse arquivo. As páginas da `0.1.0-rc.6` e da `0.1.0`, que não se editam mais, apontam para dois títulos dele:
mantenha "O que pode passar" e "As senhas que ainda podem ir para a lista". O Pages é ligado uma vez, por quem mantém,
em Settings, Pages, com a origem "GitHub Actions". Quem impede uma branch de publicar é a regra do ambiente
`github-pages`, em Settings, Environments: só a `main` pode estar nela.

## Atualizar o Zensical

O Dependabot está configurado para abrir o pull request, e o check `site` monta tudo com a versão nova. Isso ainda não
aconteceu: confira se o `requirements.txt` dele manteve os hashes de todos os pacotes. Para atualizar à mão, mude
`scripts/site/requirements.in`, instale o `uv`, com `python -m pip install uv`, e rode o comando que está no começo do
`requirements.txt`. Se a montagem disser que o código da busca mudou, veja se a busca já ignora acentos: procure
"parametro" e confira se "parâmetro" aparece. Se sim, apague `make_search_ignore_accents`. Se não, acerte o trecho que
ela troca.
