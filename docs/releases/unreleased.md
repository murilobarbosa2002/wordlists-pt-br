# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` lê mais linhas de um log, de um HTML e de um `robots.txt`, e aponta um CPF ou CNPJ sozinho
  na linha. Ele também deixa fora da lista o pedaço de senha que ainda passava em vários formatos. O texto do projeto no
  perfil do mantenedor no GitHub passa a ser mantido neste repositório, em inglês, e muda junto com o projeto.

## Corrigido

### O `wlbr target` perdia uma URL, um CPF ou um caminho sem dizer

De `level=info http.url=https://loja.exemplo/painel?senha=Abc123 status=200`, nenhum nome saía e a senha não era apontada.
`529.982.247-25` sozinho na linha era tomado pelo nome de um site. `Disallow:/painel`, sem o espaço, se perdia com o
`--host` ou numa pasta, e `Disallow: /painel # privado`, sempre.

**Por quê.** São linhas comuns num reconhecimento, e a mensagem do comando não deixava ver a perda.

**Como funciona.** Uma URL depois de um `=` é lida com qualquer nome antes, como em `http.url=`, `--url=`,
`content="0;url=https://..."` e `--data "volta=https://..."`, a não ser que esteja dentro do caminho ou de um parâmetro
de outro endereço. O caminho dela acaba no primeiro sinal que não seja letra, número, `/`, `-`, `_`, `.` ou `~`, como em
`,token=...`: o que vem depois pode ser outro campo e não dá nome, nem um nome cortado no meio, como o de um e-mail. O
texto inteiro, com os campos colados à URL, passa pela mesma busca de senha, credencial, documento e e-mail das outras
URLs. É uma segunda leitura, separada da que já existia: ela só acrescenta nomes e avisos.

Um CPF ou CNPJ sozinho na linha, só com números ou com a pontuação dele, entre aspas ou parênteses ou com um `;` no fim,
é apontado, num arquivo, numa pasta e na saída do `grep`, e não dá nome. Um IP ou uma faixa de IPs não tem a forma de um
CPF.

Numa regra `Allow` ou `Disallow`, o espaço depois do `:` é opcional, o `*` do começo do caminho sai, e o comentário
também, como na [norma do `robots.txt`](https://www.rfc-editor.org/rfc/rfc9309.html).

**Onde está.** `urls_in_values`, em `crates/wlbr/src/target/values.rs`, `has_a_secret_in_a_value`, em `target/urls.rs`,
`path_of_a_rule`, em `target/robots.rs`, e `is_only_a_document`, em `pii.rs`.

**Limites.** Numa linha com outra URL, a que está colada a um símbolo como `-`, `+`, `#`, `]` ou `)` continua sem ser
lida. Também não dá nomes a que está dentro do valor de uma linha que é só `nome=valor`, como em
`level=info,http.url=https://...`, sem espaço. Um documento no meio de um texto sem URL, como em `cpf: 529.982.247-25`,
não é apontado. Um número de 11 ou 14 dígitos sozinho na linha que passe na conta do CPF ou do CNPJ por acaso, um em
cada cem, é apontado à toa, e um texto em maiúsculas com a forma de um CNPJ com letras também. Uma regra do `robots.txt`
que não tem um caminho com `/`, como `Disallow: *.php`, não é lida.

**Testes.** Unitários em `target/urls.rs`, `target.rs` e `pii.rs`, e o comando inteiro, com uma pasta, em
`crates/wlbr/tests/target.rs`.

**Para quem usa:** o `wlbr target` lê a URL depois de um nome como `http.url=` ou `--url=`, lê também a regra de um
`robots.txt` sem o espaço ou com um comentário no fim, e aponta um CPF ou CNPJ sozinho na linha.

### O `wlbr target` ainda punha um pedaço de senha na lista

De `DB_PASSWORD=Abc/xyz;`, `xyz` ia para a lista, e de `https://loja.exemplo/entrar:LOJA/maria:Abc123`, a senha inteira. O
mesmo valia para uma credencial separada por `;` ou `|`, para a saída do `grep` num `.env.production`, para o campo de senha
de um `multipart/form-data` e para `API_KEY=/abc/xyz`. Muitas dessas linhas não tinham aviso.

**Por quê.** A lista vai para o `ffuf`, que pede cada nome ao alvo: a senha iria parar nos logs dele.

**Como funciona.** A leitura da linha não muda. Depois dela, uma trava procura o trecho com cara de segredo, troca as
letras e os números dele por zeros e lê a linha de novo. Só fica na lista o nome que aparece nas duas leituras. Assim ela
só tira nome e só acrescenta aviso, e toda linha que perde um nome é apontada.

O que tem nome de senha entra no aviso de sempre, e o que tem nome de chave, no de token. O que só tem a forma de uma
credencial, como `endereço;maria;Abc/xyz`, sai num aviso próprio, para não esconder uma senha entre as linhas de um CSV.

**Onde está.** `secrets_in` e `without_secrets`, em `crates/wlbr/src/target/secrets.rs`, `FormPart`, em
`target/multipart.rs`, e `count_names`, em `target.rs`.

**Limites.** Um texto comum pode ter a forma de uma credencial, e a trava tira o nome: de
`https://loja.exemplo/pedidos;Vendas;Pedidos/Emitir`, sai `Emitir`, de
`https://loja.exemplo/wiki/Usuario:Maria/Testes:Rascunho/editar`, os dois nomes com `:` e o que vem depois deles no
caminho, e de `tem_senha=sim /conta/entrar`, o caminho. O nome fica se aparecer em outra linha.
`CLIENT_SECRET=/conta/chave` também perde os nomes, e num arquivo passado direto, `base=loja/pedidos;`. Entre as que
ainda vazam estão a credencial separada por vírgula, a senha que começa por `/` depois de `;` ou de `:`, a que tem um
espaço num formulário, a que está no próprio caminho, a de uma opção de comando, como `/p:Abc123`, a que está na linha
de baixo de `Password:`, a de um usuário em branco e uma linha de uma chave privada. O `README.md` tem os casos
conhecidos. Em um milhão de linhas de código público, das bibliotecas do Rust e do Python, a lista não mudou, e um aviso
apareceu à toa. Num CSV de verdade, o aviso à toa deve ser mais comum, e isso não foi medido.

**Testes.** Unitários em `target.rs`, `target/secrets.rs` e `target/multipart.rs`, com uma propriedade que sorteia a
senha, e o comando inteiro, com uma pasta e com uma linha longa, em `crates/wlbr/tests/target.rs`.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa fora da lista a senha de mais formatos, como `DB_PASSWORD=...;`, uma credencial
separada por `;` ou `|`, a que tem o domínio do Windows e a de um `multipart/form-data`. Um aviso novo diz que linhas
têm cara de credencial: confira-as, porque um CSV comum pode ter a mesma forma e perder um nome. Uma lista feita com uma
versão anterior a partir desses formatos pode ter a senha: gere-a de novo. Em alguns formatos, como uma credencial
separada por vírgula, um pedaço da senha ainda pode entrar: leia a lista antes de usá-la.

## Documentação

### O card do perfil

O card do perfil, `.github/profile-card.md`, é o texto, em inglês, que o README do perfil do mantenedor no GitHub mostra
sobre o projeto. Um workflow do perfil o lê na `main` todo dia e troca os marcadores, como o da versão publicada e o do
número de listas por tecnologia.

**Por quê.** O texto ficava guardado no repositório do perfil e atrasava a cada mudança daqui.

**Como funciona.** O ADR-0025 abre a exceção ao ADR-0002 e pede que o card mude no mesmo pull request da mudança que ele
descreve. A tabela de documentação em dia diz quando conferi-lo, e o card entrou na leitura de antes de fechar uma
versão. As tags do card citam só o que o projeto já faz, e uma versão publicada não tira o aviso de que ele está em
desenvolvimento.

**Onde está.** `.github/profile-card.md`, o ADR-0025, a emenda no ADR-0002,
[`docs/contributing/documentation-upkeep.md`](../contributing/documentation-upkeep.md#o-card-do-perfil) e o que fazer se
um dado [vazar pelo card](../contributing/privacy.md#se-um-dado-vazar).

**Limites.** Nenhuma ferramenta daqui confere se o card diz o mesmo que o `README.md`. O perfil só muda depois que o
workflow de lá abre um pull request e ele é aceito. Um marcador desconhecido, ou um padrão que não acha nenhum arquivo,
faz o workflow falhar, e o perfil fica como estava. Se o arquivo some ou muda de nome, o perfil volta ao texto guardado
lá, se ainda houver um, ou mantém o que já mostra, sem aviso.

**Referências.** [ADR-0025](../adr/0025-the-profile-card-is-in-english-and-changes-with-the-project.md).
