# Issues, branches e pull requests

Toda mudança começa numa issue, ganha uma branch com o número dela e entra na `main` por um pull request que a fecha. O
porquê está no [ADR-0004](../adr/0004-every-change-starts-as-an-issue-and-reaches-main-through-a-pull-request.md).

## O caminho de uma mudança

1. **Abra a issue** com o modelo que couber e o título no padrão. Antes de uma mudança grande, espere a resposta.
2. **Crie a branch da issue** a partir da `main` atualizada, numa pasta própria:
   [uma worktree por issue](setup.md#uma-worktree-por-issue). Sem permissão de escrita, comece por um
   [fork](setup.md#a-partir-de-um-fork).
3. **Faça os commits** como diz a página de [commits](commits.md), com os testes, a entrada em
   [`unreleased.md`](../releases/README.md#registrar-uma-mudança) e o conserto das páginas que a mudança deixou erradas
   ([documentação em dia](documentation-upkeep.md)).
4. **Rode `just check` e `just hooks`,** e revise o diff. Se você mudou uma página, rode também o `just site`, que acusa
   um link quebrado e pede [as dependências do site](documentation-site.md#montar-na-sua-máquina).
5. **Envie a branch:** `git push -u origin fix/42-plural-errado`.
6. **Abra o pull request** com `gh pr create`. A primeira linha do texto é `Closes #42`.
7. **Com o CI verde e as conversas da revisão resolvidas, quem abriu faz o merge,** se tem permissão de escrita, com
   "Create a merge commit", o único tipo habilitado. O de um fork é feito por quem mantém. O GitHub fecha a issue. Um
   pull request de listas espera antes o ok de quem mantém ([listas](lists.md#revisão)).

## A issue

- **Uma issue, um assunto.** Um problema achado no meio de outra tarefa vira outra issue.
- **O título tem a forma do cabeçalho de um commit:** `tipo(escopo): descrição`, em português, como
  `fix(listas): o plural de cupom sai errado`. Os tipos estão em [commits](commits.md). O escopo é opcional, com letras
  minúsculas sem acento, números e hífens. O limite é de 110 caracteres, e não de 72, porque o título não vira commit.
- **O texto diz o problema e o que se espera.** Nada de dado pessoal, nome de cliente ou endereço de sistema real, nem
  num comando colado ([privacidade](privacy.md)).
- **Uma falha de segurança começa num relatório privado,** e não numa issue: veja o [`SECURITY.md`](../../SECURITY.md).
  O conserto fica só na sua máquina até estar pronto e revisado. Aí, em seguida: abra a issue, porque o `flow` a exige,
  ponha o número dela no nome da branch, envie e abra o pull request.

## A branch

`tipo/N-descricao`: o tipo, o número da issue e a descrição em português, em minúsculas, sem acento e com hífens, como
`docs/63-guia-de-setup`.

- Escolha o nome antes do primeiro envio. Renomear a branch de um pull request aberto
  [fecha o pull request](../bugs/ci-and-github.md#renomear-a-branch-de-um-pr-aberto-fechou-o-pr).
- **O que já foi enviado não se reescreve:** nada de `rebase`, `commit --amend` ou `push --force`. Para trazer a `main`,
  faça o merge dela na branch: `git fetch origin` e `git merge origin/main`.

## O pull request

- **O título** segue o mesmo padrão da issue, com até 110 caracteres.
- **O texto começa por `Closes #N`,** com o número da issue da branch. `Closes` fica em inglês porque é a palavra que o
  GitHub entende para fechar a issue. O resto segue o modelo.
- **A seção "Documentação"** diz que páginas mudaram ou por que nenhuma precisou mudar.
- **Sem assinatura de IA,** como nos commits.

## O que confere cada regra

| Regra | Na sua máquina | No GitHub |
| --- | --- | --- |
| Nenhum commit direto na `main` | Hook de commit | A proteção da `main` recusa o envio dele |
| Nenhum envio para a `main` | Hook de push | A proteção da `main` recusa |
| Nome da branch | Hook de push | Check `flow` |
| Mensagem de commit | Hook de mensagem | Check `commits` |
| Título, `Closes #N` e assinatura de IA no pull request | Nada | Check `flow` |
| A issue existe, está aberta, é a da branch e tem o título no padrão | Nada | Check `flow` |

As regras do `flow` e do hook de push que confere a branch estão em `scripts/hooks/check_flow.py`. O `flow` roda de novo
quando o título ou o texto do pull request muda, mas **não quando a issue muda:** depois de corrigir o título dela ou de
reabri-la, rode o job de novo. Se ele não consegue ler a issue, falha e pede o mesmo.

**O que nada confere,** e quem revisa olha:

- o idioma, se a issue tem um assunto só e se o texto explica a mudança;
- um segundo `Closes #M` no texto;
- a entrada que faltou em `docs/releases/unreleased.md` ou em `docs/bugs`, a página que ficou errada e a seção
  "Documentação" vazia;
- uma atribuição de IA que não seja `Co-Authored-By` nem as marcas do Claude;
- **uma mudança no próprio check.** O pull request roda a versão dele do workflow e do script, então um que mexe em
  `.github/` ou em `scripts/hooks/` pode se aprovar sozinho. Vale para todos os checks.

**O hook de push tem dois pontos cegos,** que são do `pre-commit`: ele não roda quando a branch não tem commit novo e,
num envio de várias branches, só vê a primeira. O `flow` pega o nome errado quando o pull request é aberto. O bloqueio
de nomes de clientes tem os mesmos dois limites para o nome da branch, mas lê os commits de todas as branches locais
([privacidade](privacy.md#o-que-o-hook-não-vê)).

## Exceções

- **Os pull requests do Dependabot** não têm issue, e o `flow` passa sem conferir nada, mesmo se outra pessoa enviar um
  commit para a branch dele. Ele os reconhece pelo autor, e não pelo nome da branch, que qualquer um pode escolher.
  Quem conserta a documentação deles está em
  [documentação em dia](documentation-upkeep.md#quem-conserta-num-pull-request-de-fora).
- **Num pull request vindo de um fork,** o nome da branch errado é só um aviso, porque trocá-lo fecharia o pull request.
  O título, o `Closes #N` e a issue continuam obrigatórios. Se o erro está no título de uma issue que não é sua, peça a
  quem mantém para corrigi-lo.
- **O botão "Revert" do GitHub** cria uma branch fora do padrão, e o `flow` a recusa. Para desfazer algo, abra uma issue
  e use `git revert` na branch dela.

## Depois do merge

O GitHub apaga sozinho a branch do pull request, se ela está neste repositório. A de um fork é apagada por quem cuida
dele. Falta remover a pasta e a branch local, como em [montar a máquina](setup.md#uma-worktree-por-issue).

**Para apagar do GitHub uma branch que não foi mergeada,** use a página de branches do repositório ou este comando:

```bash
gh api -X DELETE "repos/{owner}/{repo}/git/refs/heads/fix/42-plural-errado"
```

O `gh` preenche `{owner}` e `{repo}` com o repositório da pasta em que você está. O comando não pede confirmação, e
apagar a branch de um pull request aberto o fecha: confira o nome antes.

**Com os hooks instalados, `git push origin --delete` falha** com `CalledProcessError` e `Invalid revision range`. O
`git` indica uma branch apagada com um hash só de zeros, e o `pre-commit` só reconhece o de 40 dígitos, e não o de 64 do
formato SHA-256 ([relato no `pre-commit`](https://github.com/pre-commit/pre-commit/issues/3664),
[ADR-0009](../adr/0009-the-repository-uses-sha-256-objects.md)). Pelo mesmo motivo, o primeiro envio de uma branch
mostra `fatal: Not a valid object name 000…`. Nesse caso é só um aviso, que não muda o que os hooks fazem nem impede o
envio.
