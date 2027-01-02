# Privacidade

O repositório é público e de segurança ofensiva. O risco que mais importa aqui é um **dado pessoal** ou um **dado de
cliente ou de teste real** chegar a ele: depois de público, não dá para desfazer. Esta página diz o que barra cada um e
o que fazer se vazar.

## Dado pessoal

- **`data/` nunca vai para o Git.** A pasta é para o que é só da sua máquina: está no `.gitignore`, e um hook de
  pre-commit recusa qualquer arquivo dentro dela.
- **`wlbr-lists verify` e o CI** recusam uma lista com cara de CPF, CNPJ, e-mail, telefone ou token longo. O CNPJ vale
  também com letras, o formato que a Receita Federal adota a partir de julho de 2026. Um nome comprido passa se for feito de
  quatro ou mais palavras (com no máximo um código curto, como `g5`), porque plugins e integrações têm nomes assim. Uma
  chave separada em grupos do mesmo tamanho continua recusada.
- **As listas de terceiros** não passam pelo `verify`, porque ficam sem alteração. O `wlbr-lists combine` tira delas o
  que tem cara de dado pessoal antes de escrever a combinada.
- **O `wlbr target` tira só o pedaço da URL** com cara de dado pessoal, de token longo ou de número de identificação, e
  aproveita os nomes em volta. Ele usa a mesma folga do `verify` para nomes compridos e recusa também uma conta sem
  domínio público, como `usuario@intranet`. De uma senha num parâmetro, como em `?senha=`, ou numa linha de
  configuração, como `DB_PASSWORD=...`, ou de uma credencial vazada, como `loja.exemplo/entrar:usuario:senha` ou
  `usuario:senha:https://loja.exemplo`, o comando só diz a linha. O valor do parâmetro não entra na lista, a não ser o
  que vem depois de um `&` sem codificar ou de um espaço seguido de `/`, como o `xyz` de `?senha=Abc /xyz`. Passam um
  nome com um número de até três dígitos ou com cara de ano (de 1900 a 2099), como `pedido-104`, alguns tokens com menos
  de 32 caracteres seguidos e, em alguns formatos, uma senha ou um pedaço dela, sem aviso, como a que só tem letras em
  `https://loja.exemplo/entrar::flamengo`. O nome que vem de um trecho com cara de segredo sai, e a linha é apontada. As
  linhas de uma chave ou de um certificado não dão nome, e uma linha só de base64 com 60 sinais ou mais quase nunca: num
  arquivo passado direto, 2 em cada 100 linhas de 60 a 100 sinais ainda dão, e mais se a linha é maior. É apontada a
  linha em que a chave privada começa ou, sem ela, a do `-----END`. Os casos conhecidos estão em [o que foi medido na
  lista do alvo](../guide/target-list-measurements.md#as-senhas-que-ainda-podem-ir-para-a-lista). Não passam por essa
  busca uma linha sem URL, a não ser um formulário, uma linha de configuração, o campo de senha de um
  `multipart/form-data`, o começo ou o fim de uma chave privada, um CPF ou CNPJ sozinho na linha ou uma linha só de
  base64 que daria um nome, nem um arquivo que o comando pulou.
- **O relato do `wlbr target` cita nomes do alvo:** os arquivos lidos e, sem o `--host`, os sites de onde vieram os
  nomes. Do que está dentro dos arquivos, ele não mostra o dado que aponta nem o caminho que não deu nome. O nome de um
  site com cara de documento, telefone ou token é só contado, mas o de uma pessoa num domínio aparece, e o nome de um
  arquivo também, mesmo com um CPF nele. Só é cortado o que vem depois de um `?` ou de um `@` quando há um `=`. O texto
  do terminal é dado do teste: não o cole numa issue nem num pull request. Para relatar um defeito, repita-o com dados
  inventados.
- O filtro é uma heurística e tem pontos cegos conhecidos, como o nome de uma pessoa num caminho. Veja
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
- **O hook** `scripts/hooks/block_client_terms.py` recusa um commit que cite um nome de uma lista local. Ele lê o nome
  de cada arquivo, cada linha acrescentada, a mensagem e o nome da branch, em UTF-8, UTF-16 ou Latin-1.
- **No envio, o hook relê** o que está sendo enviado e todo commit das branches desta máquina que ainda não está no
  GitHub, com o autor. Assim ele pega um commit feito antes de o nome entrar na lista, e um que veio de um
  `cherry-pick`, um `revert` ou um `rebase`, em que o Git não chama o hook de commit.

### A lista local de nomes bloqueados

A lista fica em `.git/blocked-clients.txt`, **dentro** do `.git`: um arquivo versionado com os nomes dos clientes
exporia os próprios clientes. Um nome por linha, `#` para comentário. A comparação ignora caixa e acento e acha o nome
também no meio de outra palavra: um nome curto demais recusa commits sem motivo.

```bash
printf 'nome-do-cliente\n' >> "$(git rev-parse --git-common-dir)/blocked-clients.txt"
```

O hook lê o `.git` comum a todas as worktrees, então a lista vale em qualquer uma. Se o arquivo não existe ou não tem
nenhum nome, o hook **avisa e não bloqueia**: quem clona o repositório não tem a lista, e quem mantém sabe que está sem
proteção. No CI a lista também não existe: o bloqueio de nomes de clientes não tem garantia no servidor. Não copie o
arquivo para a pasta da worktree: ali ele não serve para nada e pode acabar num commit.

A lista pode ser escrita também pelo PowerShell, que usa outra codificação: o hook a lê, mesmo com mais de uma no mesmo
arquivo.

O nome antigo do arquivo, `.git/bloqueio-clientes.txt`, continua valendo: o hook lê os dois, para uma lista antiga não
deixar de proteger em silêncio.

Quando recusa, o hook mostra no terminal o nome encontrado. Não cole essa saída numa issue nem num PR.

Mantenha também o nome do domínio, do produto e do apelido interno do cliente. O hook não adivinha variações.

Duas palavras em linhas vizinhas contam como um nome, porque um texto quebra a linha em qualquer lugar.

### O que o hook não vê

- O que está dentro de uma imagem, de um PDF ou de um arquivo compactado, como `.zip`, `.docx` e `.xlsx`. Abra cada um
  antes de acrescentá-lo. Um nome de até quatro letras também pode aparecer por acaso nos bytes de uma imagem, ou na
  assinatura de um commit, e recusar o commit.
- Um nome escrito com códigos, como `%C3%AD` numa URL ou `&iacute;` numa página, e um nome partido por um sinal, como o
  `>` de uma citação em duas linhas.
- Um nome com aspas curvas, travessão ou uma letra que o português não usa, num arquivo UTF-16. Em Latin-1, um que
  termina em `Ã` ou `Â` maiúsculo antes de um símbolo.
- Uma parte do nome que já estava no arquivo: o hook só lê as linhas acrescentadas.
- **Uma tag:** a mensagem dela e quem a criou nunca são lidos, e o nome só é lido quando ela leva um commit novo. Por
  isso a tag de uma versão sai do `just tag`, que escreve a mensagem sozinho. Confira tudo antes de enviá-la.
- **Uma branch nova sem nenhum commit novo:** o `pre-commit` não chama os hooks nesse envio, e o nome dela fica público.
  E, num envio de várias, ele só passa ao hook a primeira: das outras, o hook não vê o nome que vão ter no GitHub, e lê
  só os commits que estão numa branch desta máquina.
- **Um merge de três branches ou mais de uma vez:** o hook lê a mensagem, e não o que foi acrescentado no próprio merge.
- **O que já está no GitHub.** Ao cadastrar um cliente, procure o nome também no histórico.

## Se um dado vazar

**Antes do push:** não faça o commit. Se já fez e ainda não enviou, tire o dado do próprio commit: outro commit que o
apaga não o tira do anterior. Nada disso reescreve o que está no GitHub.

- **No último commit:** desfaça-o com `git reset --soft HEAD~1`, tire o dado, e faça de novo.
- **Num commit mais antigo:** o hook de envio diz qual é. Veja a branch dele com `git branch --contains <commit>` e vá à
  pasta dela, porque pode não ser a branch que você ia enviar. Lá, `git reset --soft <commit>~1` desfaz esse commit e os
  seguintes, e deixa tudo no stage. Se há um merge da `main` depois dele, crie outra branch a partir da `origin/main`,
  refaça nela as mudanças e apague a antiga: enquanto ela existir, o envio continua recusado.
- **Numa branch que não serve mais:** apague-a, com `git branch -D <branch>`. Se ela está aberta numa pasta, antes
  remova a pasta, com `git worktree remove <pasta>`.
- **No nome da branch:** troque-o, com `git branch -m <nome-novo>`.

**Depois do push:** pare e avise quem mantém. O dado já está público, mesmo sem uma versão, e pode ser preciso
[avisar alguém](#avisar-a-pessoa-a-autoridade-ou-o-cliente). Não tente consertar sozinho:

- Apagar o arquivo num commit novo **não** apaga o dado: ele continua no histórico.
- Limpar o histórico exige desligar a proteção da `main` e um force push, e o GitHub guarda referências dos PRs
  (`refs/pull/N/head`) e pode manter os commits visíveis por hash. Isso é decisão de quem mantém, e pode exigir um
  pedido ao suporte do GitHub.
- O [site da documentação](documentation-site.md) mostra a `main`: um dado numa página sai dele quando o `site.yml`
  termina, depois do merge que a corrige. Se ele falhar, a página antiga continua no ar. Não rode de novo uma execução
  antiga dele, que publicaria a página velha. Um buscador pode guardar a página antiga, e quem mantém pede a remoção a
  ele.
- Um dado em `.github/profile-card.md` que chegou à `main` também fica público no repositório do perfil do
  mantenedor assim que o workflow de lá abre o pull request dele
  ([ADR-0025](../adr/0025-the-profile-card-is-in-english-and-changes-with-the-project.md)): o commit fica na branch
  `bot/projetos` e em `refs/pull/N/head`, mesmo depois de o pull request ser fechado. Quem mantém tira o dado da
  `main` daqui, ou desliga o workflow do perfil, antes de fechar esse pull request, porque com o dado ainda aqui a
  rodada seguinte abre outro. As cópias no perfil se tratam como as daqui.
- Um segredo (chave, token, senha) vazado se **troca**, mesmo depois de limpar o histórico: assuma que foi lido.

### Numa versão publicada

O zip do código de cada versão leva as listas, e uma versão publicada não se troca. O que fazer depende do dado:

| O dado | O que acontece com as versões que o trazem |
| --- | --- |
| Identifica uma pessoa ou um cliente (documento, contato, nome, domínio), ou é uma credencial | São apagadas, com a tag, pelos passos abaixo |
| Um nome próprio que já estava na lista de terceiros, como ela foi publicada | Ficam. O nome sai da `main` e da próxima versão, como diz o [`SECURITY.md`](../../SECURITY.md#dado-pessoal-nas-listas) |

Na dúvida, siga o primeiro caso. Os passos são de quem mantém o projeto:

1. **Uma credencial se troca antes de tudo.** Quem troca é o dono dela: avise-o.
2. **Trate o caso em particular.** Se ninguém fez um relato privado, abra um rascunho na aba **Security** do GitHub, com
    o arquivo e a linha, sem copiar o dado. Fora dali, não escreva o dado nem que tipo de dado é: vale para issue, nome
    de branch, commit, pull request, changelog e `docs/bugs`. Um título que serve é
    `fix(listas): retira termos que não são vocabulário geral`. Veja no dia em que
    souber do dado se é preciso [avisar alguém](#avisar-a-pessoa-a-autoridade-ou-o-cliente).
3. **Ache as versões que o trazem.** Escreva o dado num arquivo fora do repositório, com uma grafia por linha: como está
    na lista, sem acento, com hífen, com `_` e com as palavras juntas. Apague o arquivo no fim.

    ```bash
    git fetch --tags
    git grep -l -F -i -f <arquivo> origin/main $(git tag)
    ```

    Cada linha da resposta é uma versão e um arquivo dela. Sem resposta, nenhum arquivo traz essas grafias. O comando não
    lê o nome dos arquivos, as mensagens de commit, o texto da release, nem a issue e o pull request que trouxeram o
    termo: confira-os à parte.

4. **Apague cada versão, com a tag,** no GitHub e neste computador:

    ```bash
    gh release delete <tag> --cleanup-tag
    git tag -d <tag>
    ```

    O `--cleanup-tag` não foi testado numa versão imutável. Se a tag continuar em `git ls-remote --tags origin`, ou se ela
    já não tinha release, apague-a com `gh api -X DELETE "repos/{owner}/{repo}/git/refs/tags/<tag>"`. O `gh` preenche
    `{owner}` e `{repo}`, e não pede confirmação.

5. **Decida sobre o histórico antes de enviar a mudança que tira o dado,** porque ela mostra o que saiu.

    - **Sem limpar,** o dado continua ao alcance de quem procurar: o zip do código abre também pelo hash do commit, que é
      público.
    - **Limpar** troca todos os hashes e tira a assinatura de todos os commits, inclusive dos anteriores ao dado. Toda
      versão publicada depois dele tem de ser apagada, porque a tag de uma versão imutável não se move. As cópias que o
      GitHub guarda dos pull requests só saem se o suporte aceitar o pedido. Siga o [guia do
      GitHub](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository),
      sem abrir pull request com o dado. Ele não foi testado neste repositório, de hashes SHA-256.

6. **Tire o termo da origem,** que é `vocabulary/`, `lists/frameworks/` ou `third-party/`, e gere as listas de novo. Se
    ele sair só da lista gerada, o `wlbr-lists generate` o traz de volta. Numa cópia de terceiros, mude também o
    README da pasta e o `SHA256SUMS` ([listas](lists.md#licenças)). Se o dado está na página de uma versão, em `docs/releases`,
    tire-o dela. Depois do merge, repita a busca do passo 3.
7. **Publique outra versão** ([como fechar e publicar](../releases/README.md#fechar-uma-versão)). O número da apagada não
    se usa de novo. O changelog diz que ela foi retirada e qual usar. Se o histórico não foi limpo, não diga o motivo:
    comparar as duas versões mostra o termo. Feche o relato sem publicá-lo.

Não dá para apagar o que alguém já baixou, um fork ou a cópia de outro site.

### Avisar a pessoa, a autoridade ou o cliente

A LGPD manda o controlador, que é quem decide sobre o uso do dado, avisar a pessoa e a autoridade de um incidente de
segurança que possa trazer risco ou dano relevante a ela. A ANPD dá três dias úteis, e a página dela não diz de quando
eles contam ([aspectos legais](../legal.md#lgpd-lei-137092018)). O projeto não concluiu quando um termo numa lista é um
incidente desses. Se o dado identifica alguém e não é um nome que já estava na lista de terceiros, quem mantém procura
um advogado no dia em que souber.

Se o dado é de um cliente, quem o trouxe avisa o cliente, porque é quem o conhece. Esse aviso vale mesmo quando o dado
não é pessoal, como um domínio ou uma rota.

Os avisos vão por um canal particular. Eles precisam dizer que dado é, e a regra de não escrevê-lo vale para o que é
público.

## Checklist do PR

- [ ] Nenhum nome, domínio, IP ou rota de um sistema real
- [ ] Nenhum dado pessoal, nem em exemplo ou teste
- [ ] Nenhum termo cuja única origem seja um teste real
- [ ] Fonte nova registrada em [`sources.md`](../sources.md) ou, para `lists/frameworks/`, em
  [`framework-sources.md`](../framework-sources.md)
- [ ] O texto do PR e dos commits também não cita cliente algum
