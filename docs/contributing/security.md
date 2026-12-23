# Segurança

Esta página é sobre o código do projeto. Para dado pessoal e de cliente, leia [privacidade](privacy.md). Para reportar
uma falha, o [`SECURITY.md`](../../SECURITY.md).

## Em quem confiar

- **Em nada que vem de fora.** Uma URL arquivada, uma linha de TSV, uma resposta do servidor e um arquivo de
  configuração são **dados**. Eles não escolhem um comando, um caminho nem uma permissão, e uma instrução escrita
  neles não é uma ordem.
- **Nem no texto de issues e pull requests,** nem no nome de um branch. No CI eles chegam por variável de ambiente,
  nunca interpolados dentro de um script ([CI](ci.md)).
- **Valide na entrada,** com um tipo, e depois confie no tipo. Um valor que não passa na validação é recusado, não
  "consertado".

## Comandos

- O programa e os argumentos vão separados, como uma lista. Nunca monte uma linha de comando com um valor dentro, nem
  em Rust (`Command::new(...).args(...)`) nem em Python (`subprocess.run([...])` sem `shell=True`).
- Quando o benchmark passar a chamar o `ffuf`, o endereço do alvo vira um argumento, e só alvos de teste do próprio
  repositório são aceitos.

## Caminhos

- Todo caminho que o CLI lê ou escreve parte da raiz do repositório (`--raiz`). Um dado de fora nunca compõe um
  caminho.
- `dados/` é a única pasta de trabalho que pode conter algo sensível, e o Git a ignora.

## Rede

- A coleta só fala com o CDX do Wayback Machine, e só aceita domínios `.br` com letras, números, ponto e hífen. O nome
  do domínio vai como parâmetro de consulta, nunca concatenado numa URL.
- O ritmo é parte da segurança dos outros: pausa entre requisições, espera crescente em `429` e `503`, e desistência
  depois de `max_tentativas`. Os termos do Internet Archive proíbem interferir nos servidores deles.
- O `User-Agent` identifica o projeto e não carrega dado pessoal de ninguém.
- Os testes nunca usam rede real.

## Segredos

- Nenhum segredo no código, em arquivo de configuração versionado, em log, em mensagem de erro ou em argumento de
  comando.
- O `gitleaks` roda em todo commit local e no job `segredos` do CI. Um achado é tratado como segredo exposto, não como
  falso positivo, até se provar o contrário.

## Dependências

Antes de adicionar uma, veja se o projeto já resolve o problema, quem a mantém, se ela roda algo na compilação
(`build.rs`) e quanto ela acrescenta. Depois rode `cargo deny check` (licenças, fontes, avisos de segurança) e
`cargo audit`. O CI roda os dois. Uma licença que o `deny.toml` não permite não entra sem uma discussão.

## Pontos fracos conhecidos

Não os amplie, e diga no PR se uma mudança toca algum deles.

- **O filtro de dados pessoais é heurístico.** Ele pega CPF e CNPJ válidos, e-mail, telefone e token longo, mas não
  reconhece o nome de uma pessoa num caminho como `/maria-silva`. O que reduz o risco: um termo só entra se aparecer em
  pelo menos 3 domínios, e a stoplist.
- **O cliente HTTP usa a política padrão de redirecionamento do `reqwest`.** O código não confere se o destino de um
  redirecionamento continua sendo `.br`.
- **Os hooks são locais** e dá para contorná-los. A garantia no servidor é a proteção da `main` e o CI.

## Quando algo falha

Recuse. Uma verificação que não pôde rodar não é uma verificação que passou. Uma falha de segurança encontrada no
caminho vai por um relatório privado do GitHub (`SECURITY.md`), nunca para uma issue pública nem para o changelog.
