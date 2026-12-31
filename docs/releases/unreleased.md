# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` deixa fora da lista a senha de uma conta do Windows, como `LOJA\maria:senha`, numa coluna,
  e a de `.\maria:senha` sozinha na linha. Ele lê também o último nome de um caminho seguido de uma barra vertical sem
  espaço, que se perdia.

## Corrigido

### O `wlbr target` punha na lista a senha de uma conta do Windows depois de um caminho

De `/entrar;LOJA\maria:Abc123`, `maria:Abc123` ia para a lista em 36 de cada 100 senhas, sem aviso, também numa pasta. O
mesmo valia com `|` ou `,` no lugar do `;`, com outra coluna no meio, com um sinal ou um `login=` antes da conta, e com
`.\maria:Abc123` e `10.0.0.5\maria:Abc123`, as contas de uma máquina. Num arquivo passado direto, passava também a senha
das duas últimas sozinhas na linha, a de `200;LOJA\maria:Abc123` e a de `loja.exemplo/entrar;LOJA\maria:Abc123`.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele, com o nome da
conta.

**Como funciona.** Cada coluna da linha passa por mais uma pergunta: isto é um domínio, uma `\`, um usuário, um `:` e
uma senha? Se é, a conta e a senha saem da lista, e a linha é apontada, se delas saía um nome. O que vem depois do `:`
não é uma senha se é um número de linha, um método como `GET`, uma URL ou um `nome=/caminho`, como na saída do `rg` e do
`findstr`. Se o usuário pode ser um arquivo, como `svc.sql`, ou se há mais de uma `\`, como em
`App\Controller\Painel:index`, só sai o que não tem a forma de uma rota. A trava que já olhava a linha inteira continua,
e ainda tira essa classe quando ela está sozinha na linha.

**Onde está.** `account_with_a_password`, em `crates/wlbr/src/target/windows_accounts.rs`, chamada por
`windows_account_in`, em `target/secrets.rs`, para cada coluna que `logins_in_columns` separa.

**Limites.** Uma classe com um nível só, como `App\Kernel:boot`, tem a mesma forma de uma conta e sai, com aviso. Sai
também a rota depois de um arquivo com uma extensão que o comando não conhece, como em `/entrar;src\Painel.cs:pedidos`,
e, depois de qualquer arquivo, o nome da pasta, se o texto junta letras e números, como o `web` de
`/entrar;loja\web\painel.php:api2/pedidos`. Continua passando a senha que começa por `/`, a que é um número de até três
dígitos ou com cara de ano, a que tem a forma de uma rota, se o usuário parece um arquivo ou vem depois de duas `\`,
como em `/entrar;LOJA\svc.sql:flamengo`, e a que vem depois de uma `\`, como em `/entrar;maria.silva\Abc123`.

**Testes.** Unitários em `target/windows_accounts.rs` e `target/secrets.rs` e as linhas guardadas de `tests/reading`.
Com 2.000 senhas em cada uma de 24 formas de linha com uma conta do Windows, passam até 1,4 em cada 100, e menos de uma
na maioria. Nenhuma das 514 formas medidas antes piorou, nem as 71 gravadas de ferramentas. Nenhum nome se perde nos 38
mil termos das listas deste projeto, em 580 mil linhas de código público, em 185 mil da saída do `grep` em arquivos
públicos nem em 200 mil inventadas de log, de CSV e de URLs. De 60 mil linhas inventadas com caminhos do Windows e
classes em colunas, 95 perdem algum nome num arquivo passado direto, e 37 delas também numa pasta.

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de uma conta do Windows, como `LOJA\maria:senha`, numa
coluna, e a de `.\maria:senha` e `10.0.0.5\maria:senha` sozinhas na linha, e aponta a linha, se dela saía um nome. A
senha que começa por uma barra e a que é um número curto ainda podem entrar: leia a lista antes de usá-la. Uma lista
feita com uma versão anterior a partir de linhas assim pode ter senhas: gere-a de novo.

### O `wlbr target` perdia o nome que vem antes de uma barra vertical

De `/painel/entrar|200` e de `https://loja.exemplo/painel/entrar|200`, `entrar` não ia para a lista, e nada avisava. Com
`;` no lugar do `|`, com um espaço antes dele ou com uma query, ia.

**Por quê.** De um arquivo com o caminho e o código de resposta separados por `|`, a lista perdia a última pasta de cada
rota.

**Como funciona.** O primeiro `|` depois de um caminho ou de uma URL encerra o nome, como o `;`. Ele fica como estava
quando o que vem antes pode ser uma credencial: sem o `https://` e sem a `/` do começo, como em `maria/Abc123|200`, e
com um `:`, um `;` ou uma `,` no caminho. Numa query também.

**Onde está.** `with_a_semicolon_after_the_address` e `ends_with_a_name`, em `crates/wlbr/src/target/urls.rs`.

**Limites.** Por causa dessa trava, `entrar` continua fora em `loja.exemplo/painel/entrar|200`, e `itens`, em
`/api/:clienteId/itens|200`. Um log em que o caminho não é a primeira coluna, como `10.0.0.5|GET|/painel|200`, continua
sem dar nomes. Uma senha no lugar de uma pasta, como em `/conta/Abc123|200`, passa agora em 40 de cada 100, como já
passava em `/conta/Abc123`.

**Testes.** Unitários em `target/urls.rs` e as linhas guardadas de `tests/reading`. De 180 formas de linha com senha e
um `|`, um `;` ou nenhum dos dois, só passam mais as que têm a senha no lugar de uma pasta. As 514 formas medidas antes
e as 71 gravadas de ferramentas ficam iguais. Nenhum nome se perde nos 38 mil termos das listas deste projeto, em 580
mil linhas de código público nem em 200 mil inventadas de log, de CSV e de URLs, e em quase 2 mil destas volta algum.

**Para quem usa:** o `wlbr target` lê o nome que vem antes de uma barra vertical sem espaço, como o `entrar` de
`/painel/entrar|200`. Se você montou uma lista a partir de um arquivo assim, gere-a de novo: ela pode ter perdido rotas.
