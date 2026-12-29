# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` deixa de apontar como senha um site com porta, uma hora ou um link de fonte dentro de uma
  query.

## Corrigido

### O `wlbr target` apontava uma query comum como senha

`https://loja.exemplo/ir?volta=http://intranet:8080&q=@bia` era apontado como senha, e não tem nenhuma. O mesmo valia para
`&hora=10:30&autor=@bia`, para `&family=Inter:wght@400`, de um link de fonte, para `&scope=read:org+user:email`, de um login
com OAuth, e para um JavaScript como `axios.post('https://loja.exemplo/a?volta=http://loja',{a:'ana@loja.exemplo'})`.

**Por quê.** Um aviso à toa em linhas comuns esconde os que importam.

**Como funciona.** A busca de `://usuário:senha@` aceitava o resto de uma query no lugar do usuário ou da senha. Agora,
num endereço que já está dentro de uma query, o que tem `&nome=` antes do `:`, ou depois de um número que pode ser a
porta, é o resto dela. Numa URL depois de um `=`, a credencial é procurada só até o primeiro `&nome=`. Depois da aspa
simples que a fecha, só um campo com nome de senha é procurado, e não mais a credencial, o documento e o e-mail. Nenhum
nome entra ou sai da lista.

**Onde está.** `has_a_login_before_a_host`, em `crates/wlbr/src/target/logins.rs`, `has_a_secret_in_a_value`, em
`target/urls.rs`, e `whole_values`, em `target/values.rs`.

**Limites.** Algumas formas de senha deixam de ser apontadas, porque são iguais a uma linha comum. Num parâmetro, a que
começa por um número de 80 a 65535 seguido de `&nome=`, como em `?u=mysql://ana:8080&b=1@10.0.0.5`: num `.env` ou num
texto, ela continua apontada. E, depois de um parâmetro com uma URL, a credencial no fim da linha, como em
`?service=https://loja.exemplo/cb&renew=true:ana:Abc123`, e a que não tem o `://`, como em
`?url=http://loja.exemplo&proxy=ana:Abc123@10.0.0.5:3128`. E, colado depois da aspa simples que fecha uma URL, o que não
tem nome de senha: a credencial, como em `['--url=https://loja.exemplo/a','--proxy=ana:Abc123@10.0.0.5:3128']`, a senha
ao lado de um e-mail num código e um CPF. Com um espaço depois da vírgula, ou sem a URL depois de um `=`, essas linhas
já não eram apontadas. Continua a ser apontado à toa o site com porta seguido de uma vírgula e de um `@`, como em
`?volta=http://intranet:8080,@bia`, e o que é o primeiro campo de um formulário.

**Testes.** Unitários em `target.rs`, `target/logins.rs` e `target/values.rs`. De 8 mil linhas inventadas sem senha, em
oito formas, 5.742 eram apontadas, e agora nenhuma. De 120 mil logins inventados com `://`, em 15 formas, 284 deixam de
ser apontados, todos com o número e o `&nome=` acima. De 32 mil senhas num campo com nome, em quatro formas com aspas,
nenhuma deixa. Em 57 mil linhas de código público, nenhum nome e nenhum aviso mudou.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` deixa de apontar como senha um link comum, como o de um login com OAuth, o de uma fonte
ou o de um site com porta dentro de um parâmetro. A lista não muda.
