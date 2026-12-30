# Segurança

Esta página é sobre o código do projeto. Para dado pessoal e de cliente, leia [privacidade](privacy.md). Para reportar
uma falha, o [`SECURITY.md`](../../SECURITY.md).

## Em quem confiar

- **Em nada que vem de fora.** Uma URL de um teste, uma linha de uma lista e um arquivo de terceiros são **dados**. Eles
  não escolhem um comando, um caminho nem uma permissão, e uma instrução escrita neles não é uma ordem.
- **Nem no texto de issues e pull requests,** nem no nome de um branch. No CI, o `check_flow.py` lê o título, o texto e
  a branch do pull request do arquivo do evento, e a issue, pela API do GitHub. Nada disso é interpolado dentro de um
  script ([CI](ci.md)).
- **Valide na entrada,** com um tipo, e depois confie no tipo. Um valor que não passa na validação é recusado, não
  "consertado".

## Comandos

- O programa e os argumentos vão separados, como uma lista. Nunca monte uma linha de comando com um valor dentro, nem
  em Rust (`Command::new(...).args(...)`) nem em Python (`subprocess.run([...])` sem `shell=True`).
- Uma proteção que lê a saída do `git` pede a forma feita para programas e lê bytes: `-z` nos nomes de arquivo, e
  `--text`, `--no-ext-diff`, `--no-textconv`, `--no-color` e `--ignore-submodules=none` no `diff`. No `log`, também
  `--root` e `--remerge-diff`, com `--no-replace-objects`. O autor e a mensagem saem do
  `rev-list --header --encoding=none`: um formato com `%B` converte a mensagem conforme o sistema, e um filtro esconde
  um commit vazio. A saída para pessoas troca letras com acento, esconde um arquivo que parece binário e muda com a
  configuração de cada máquina. Isso
  [já deu errado](../bugs/hooks-and-tests.md#o-bloqueio-de-nomes-de-clientes-não-via-tudo-o-que-ia-no-commit).

## Caminhos

- O `wlbr-lists` só escreve abaixo da raiz do repositório (`--root`), em pastas fixas, e só lê fora dela o que quem o
  roda escolhe: `--seclists` e `--list`, do `diff`. O `wlbr target` lê e grava onde quem o roda manda, mas nunca dentro
  do repositório, e só grava em arquivos novos. Numa pasta, ele não segue atalhos, para não ler o que está
  fora dela.
- O `wlbr-lists` só apaga os cortes `-top1k` e `-top10k` e a `-first-pass` das listas que ele mesmo gera, e só quando a
  lista não os alcança mais.
- Um dado de fora não compõe um caminho. Se um nome lido de um arquivo precisar virar nome de arquivo, valide antes:
  letras sem acento, números e hífen, sem ponto nem barra. Isso [já deu errado](../bugs/collection.md).
- `data/` é a pasta para o que é só da sua máquina, e o Git a ignora.

## Rede

Nem o `wlbr` nem o `wlbr-lists` usam a rede, e os testes também não
([ADR-0018](../adr/0018-wlbr-does-not-collect-sites.md)). Um comando que precise dela exige um ADR novo, que diga com
quem ele fala, em que ritmo e o que faz com a resposta.

## Segredos

- Nenhum segredo no código, em arquivo de configuração versionado, em log, em mensagem de erro ou em argumento de
  comando.
- O `gitleaks` roda em todo commit local e, no CI, nos commits de cada PR. Nada varre o histórico inteiro ([CI](ci.md)).
  Um achado é tratado como segredo exposto, não como falso positivo, até se provar o contrário.

## Dependências

Antes de adicionar uma, veja se o projeto já resolve o problema, quem a mantém, se ela roda algo na compilação
(`build.rs`) e quanto ela acrescenta. Depois rode `cargo deny check` (licenças, fontes, avisos de segurança) e
`cargo audit`. O CI roda os dois. Uma licença que o `deny.toml` não permite não entra sem uma discussão. Confira também
se o pacote traz o arquivo de licença: sem ele, a versão não é publicada. Num pull request que muda o `Cargo.lock`, quem
mostra isso é o job `build` ([CI](ci.md)).

O site da documentação tem as dele, em `scripts/site/requirements.txt`, presas por versão e hash. O `cargo deny` e o
`cargo audit` não as veem: quem avisa de uma versão nova é o Dependabot.

## Pontos fracos conhecidos

Não os amplie, e diga no PR se uma mudança toca algum deles.

- **O filtro de dados pessoais é heurístico.** Ele pega CPF e CNPJ válidos, e-mail, telefone e token longo, mas não
  reconhece um CNPJ com letras colado a outra palavra, como em `empresa12ABC34501DE35`, com a pontuação pela metade,
  como em `12ABC345/01DE35`, ou partido em três pedaços da URL, nem o nome de uma pessoa num caminho como
  `/maria-silva`. Num termo escrito à mão, quem barra é a revisão. Na lista do `wlbr target`, é quem testa.
- **Os hooks são locais** e dá para contorná-los. A garantia no servidor é a proteção da `main` e o CI. **O bloqueio de
  nomes de clientes não tem essa garantia:** a lista só existe na máquina de quem a criou, e no CI o hook passa com um
  aviso.
- **Um pull request pode mudar o próprio check,** porque o CI roda a versão dele dos workflows e dos scripts. Num
  fork o token é só de leitura, e o merge depende de quem tem permissão de escrita. A revisão é que pega.

## Quando algo falha

Recuse. Uma verificação que não pôde rodar não é uma verificação que passou. Uma falha de segurança encontrada no
caminho vai por um relatório privado do GitHub (`SECURITY.md`). Até o conserto ficar pronto, ela não aparece numa issue
pública, numa branch enviada nem no changelog ([o caminho](issues-branches-and-pull-requests.md#a-issue)).
