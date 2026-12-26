# Privacidade

O repositório é público e de segurança ofensiva. O risco que mais importa aqui é um **dado pessoal** ou um **dado de
cliente ou de teste real** chegar a ele: depois de público, não dá para desfazer. Esta página diz o que barra cada um e
o que fazer se vazar.

## Dado pessoal

- **A coleta descarta antes de gravar.** `wlbr collect` olha cada URL na memória; se ela tem CPF ou CNPJ numérico
  válidos (com dígito verificador), e-mail (também codificado), telefone brasileiro ou um token longo, a URL **inteira**
  é descartada. Na dúvida, ela sai: perder um termo útil custa pouco. Só nomes de caminho e de parâmetro chegam ao
  disco, nunca a URL e nunca um valor. Os termos do Internet Archive proíbem armazenar dado pessoal: por isso o filtro
  vem antes da escrita, e não depois.
- **`data/` nunca vai para o Git.** Ele está no `.gitignore` e um hook de pre-commit recusa qualquer arquivo dentro
  dele.
- **`wlbr verify` e o CI** recusam uma lista com cara de CPF, CNPJ, e-mail, telefone ou token longo. A regra do token
  tem uma folga que a coleta não tem: numa lista escrita à mão, um nome comprido passa se for feito de quatro ou mais
  palavras (com no máximo um código curto, como `g5`), porque plugins e integrações têm nomes assim. Uma chave separada
  em grupos do mesmo tamanho continua recusada.
- **As listas de terceiros** não passam pelo `verify`, porque ficam sem alteração. O `wlbr combine` tira delas o que
  tem cara de dado pessoal antes de escrever a combinada.
- **O `wlbr target` tira só o pedaço da URL** com cara de dado pessoal, de token longo ou de número de identificação, e
  aproveita os nomes em volta. Ele usa a mesma folga do `verify` para nomes compridos e recusa também uma conta sem
  domínio público, como `usuario@intranet`. Passam um número de até três dígitos ou com cara de ano (de 1900 a 2099) e um
  token sem 32 caracteres seguidos.
- O filtro é uma heurística e tem um ponto cego conhecido: o nome de uma pessoa num caminho. Veja
  [segurança](security.md#pontos-fracos-conhecidos).

## Dado de cliente e de testes reais

Não existe filtro automático que reconheça o nome de um cliente. A proteção é uma regra e um hook.

- **A regra:** nada que venha de um cliente ou de um teste real entra no repositório, nem anonimizado, nem como
  exemplo, nem em issue, pull request, commit, log ou mensagem de erro. Isso inclui nome, domínio, IP, rota e termo que
  só existe por causa de um cliente. O vocabulário vem de fonte pública ou do que se escreve aqui. **Não se abrem
  pastas de pentest para tirar termos.**
- **A lista do alvo:** o `wlbr target` monta uma lista com nomes do cliente e recusa gravá-la dentro do repositório ou de
  uma cópia dele. Ela fica com os dados do teste, e nada dela vira termo das listas públicas
  ([ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)).
- **O hook** `scripts/hooks/block_client_terms.py` recusa um commit cujo stage ou mensagem cite um nome de uma lista
  local.

### A lista local de nomes bloqueados

A lista fica em `.git/blocked-clients.txt`, **dentro** do `.git`: um arquivo versionado com os nomes dos clientes
exporia os próprios clientes. Um nome por linha, `#` para comentário. A comparação ignora caixa e acento e acha o nome
também no meio de outra palavra: um nome curto demais recusa commits sem motivo.

```bash
printf 'nome-do-cliente\n' >> "$(git rev-parse --git-common-dir)/blocked-clients.txt"
```

O hook lê o `.git` comum a todas as worktrees, então a lista vale em qualquer uma. Se o arquivo não existe, o hook
**avisa e não bloqueia**: quem clona o repositório não tem a lista, e quem mantém sabe que está sem proteção. Não copie
o arquivo para a pasta da worktree: ali ele não serve para nada e pode acabar num commit.

O nome antigo do arquivo, `.git/bloqueio-clientes.txt`, continua valendo: o hook lê os dois, para uma lista antiga não
deixar de proteger em silêncio.

Quando recusa, o hook mostra no terminal o nome encontrado. Não cole essa saída numa issue nem num PR.

Mantenha também o nome do domínio, do produto e do apelido interno do cliente. O hook não adivinha variações.

## Se um dado vazar

**Antes do push:** não faça o commit. Se já fez e ainda não enviou, desfaça o commit local (`git reset --soft HEAD~1`),
tire o dado, e faça de novo. Nada disso reescreve o que está no GitHub.

**Depois do push:** pare e avise quem mantém. Não tente consertar sozinho:

- Apagar o arquivo num commit novo **não** apaga o dado: ele continua no histórico.
- Limpar o histórico exige desligar a proteção da `main` e um force push, e o GitHub guarda referências dos PRs
  (`refs/pull/N/head`) e pode manter os commits visíveis por hash. Isso é decisão de quem mantém, e pode exigir um
  pedido ao suporte do GitHub.
- Um segredo (chave, token, senha) vazado se **troca**, mesmo depois de limpar o histórico: assuma que foi lido.

## Checklist do PR

- [ ] Nenhum nome, domínio, IP ou rota de um sistema real
- [ ] Nenhum dado pessoal, nem em exemplo ou teste
- [ ] Nenhum termo cuja única origem seja um teste real
- [ ] Fonte nova registrada em [`sources.md`](../sources.md) ou, para `frameworks/`, em
  [`framework-sources.md`](../framework-sources.md)
- [ ] O texto do PR e dos commits também não cita cliente algum
