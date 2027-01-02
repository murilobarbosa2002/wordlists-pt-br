# Como o changelog funciona

O projeto tem **um** histórico, o técnico, feito para quem desenvolve e mantém o `wlbr` e as listas.

| | |
| --- | --- |
| Onde | Esta pasta, com um índice em [`CHANGELOG.md`](../../CHANGELOG.md) |
| O que diz | Tudo: o motivo, como funciona, os arquivos, os contratos, os limites, as falhas de segurança e o que não foi verificado |
| Para quem usa | Cada entrada das cinco primeiras seções traz uma linha `**Para quem usa:**`, que vira o texto da GitHub Release |

`CHANGELOG.md` é **só a tabela de índice**. Ele é gerado a partir das páginas desta pasta, então não pode discordar
delas, e a conferência recusa uma edição à mão.

Toda mudança é registrada no mesmo trabalho que a fez, no `unreleased.md`. Uma versão lançada nunca é editada: o que
mudou depois vai para o `unreleased.md` e sai na próxima. A exceção é tirar da página [um dado que não devia estar
nela](../contributing/privacy.md#numa-versão-publicada).

## Os arquivos

| Arquivo | O que é |
| --- | --- |
| [`unreleased.md`](unreleased.md) | Tudo o que mudou desde a última versão e ainda não saiu |
| `X.Y.Z.md` | Uma página por versão fechada, como `0.1.0.md`. Um pré-lançamento leva um sufixo: `0.1.0-rc.0.md` |
| `README.md` | Este guia |

## Registrar uma mudança

1. Escreva em [`unreleased.md`](unreleased.md), na seção certa: **Adicionado**, **Alterado**, **Corrigido**,
   **Removido**, **Segurança**, **Build e publicação**, **Testes** ou **Documentação**, **nessa ordem**.
2. Nas cinco primeiras seções, toda entrada precisa da linha `**Para quem usa:**`, com o que muda para quem usa as
   listas ou o CLI. Se não muda nada para eles, comece por "não aparece, porque" e diga o motivo: a linha fica fora da
   GitHub Release. Ela é um parágrafo só, sem lista, porque o texto da release para na primeira linha em branco. Build,
   Testes e Documentação não precisam dela.
3. Se a mudança corrige um bug, registre-o também em [`docs/bugs`](../bugs/README.md), com a causa raiz.
4. Rode `just changelog-index` e `just changelog-check`. O `just check` também confere.

Descreva a mudança em relação à última versão lançada, não passo a passo. Um trabalho que continua outro já registrado
atualiza a mesma entrada. Um defeito que nasceu e morreu antes do lançamento não é correção para quem usa.

### Uma entrada

```md
### Título que diz o que mudou

O que muda, em um parágrafo, e como era antes.

**Por quê.** O problema que motivou.

**Como funciona.** As regras que alguém precisa conhecer antes de mexer.

**Onde está.** Os arquivos por onde começar.

**Limites.** O que não funciona e o que não foi verificado.

**Testes.** O que cobre a mudança.

**Referências.** ADR, documentos e commits.

**Para quem usa:** o que a pessoa percebe, em palavras simples.
```

Use só os campos que têm o que dizer. **Limites** não é opcional quando existe algo que não foi verificado: diga que não
foi, em vez de omitir.

A linha `**Para quem usa:**` vai para a GitHub Release e não leva nada interno: caminhos, nomes de código, commits,
endereços ou detalhes de segurança que não sejam públicos.

### O cabeçalho do `unreleased.md`

```md
# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Duas ou três frases com o que esta versão traz.
```

O `Resumo` vira o resumo da página da versão e a primeira linha da GitHub Release. `Nenhuma mudança ainda.` é o valor de
um `unreleased.md` vazio, e impede fechar a versão.

## Antes da versão final

Uma versão sem sufixo, como a `0.1.0`, é a que alguém usa num teste sem ler os avisos de um pré-lançamento. Ela só fecha
quando:

- nenhuma issue aberta é de um defeito alto ou crítico, pela [tabela de severidade](../bugs/README.md#severidade);
- nenhuma forma de senha que [as medições da lista do alvo](../guide/target-list-measurements.md) citam como
  limite vira issue pela tabela do
  [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue);
- o ensaio foi feito com o programa do último pré-lançamento e as listas da `main`, contra sistemas de código aberto na
  própria máquina, e o `README.md` diz o que foi medido e o que não foi;
- tudo o que está em "O que vem", no `README.md`, tem uma issue aberta, e toda issue aberta com a etiqueta `feat` está lá:
  `gh issue list --label feat`;
- o código é o do último pré-lançamento;
- o `unreleased.md` tem [o texto dela](#o-texto-da-versão-final), e cada frase foi conferida contra o programa.

Para o do código, com a tag do último pré-lançamento no lugar da `v0.1.0-rc.3`, este comando só pode mostrar o número
da versão:

```bash
git diff v0.1.0-rc.3 HEAD -- crates/wlbr/src crates/wlbr/Cargo.toml Cargo.toml Cargo.lock
```

Um conserto no código depois do último pré-lançamento pede outro, e o ensaio de novo. Nada confere esta lista: quem
fecha a versão responde a cada item no pull request.

### O texto da versão final

O texto da versão final é escrito para ela: nada é copiado dos pré-lançamentos. As linhas deles contam consertos de
defeitos que nenhuma versão final teve, e o que uma dizia pode ter deixado de ser verdade na seguinte. No
`unreleased.md`:

- **O `Resumo` apresenta o projeto** a quem nunca o viu: o que são as listas, o que o `wlbr` faz e o que ainda não foi
  medido. Ele não conta o que mudou desde o último pré-lançamento.
- **Uma entrada em Adicionado para cada coisa que a versão traz,** com a linha `**Para quem usa:**`. Numa versão que vem
  depois de outra final, conte também em Alterado, Corrigido, Removido e Segurança o que mudou desde ela, com os
  pré-lançamentos como rascunho.
- **Uma entrada que já estava lá,** de uma mudança feita depois do último pré-lançamento, só aparece se interessa a quem
  nunca usou um. Se não, comece a linha dela por "não aparece, porque".
- **Confira cada limite contra o programa,** e não contra a página de um pré-lançamento: rode o caso com o `wlbr` do
  último.

O `just release` recusa a versão final sem nenhuma linha que apareça na release. Recusa também, na primeira versão final,
uma linha que apareça em Alterado, Corrigido ou Removido, porque não há outra antes com que comparar. Ele não sabe se o
`Resumo` ainda é o da última mudança nem se cada frase é verdade: leia o texto com `just release-notes`.

## Fechar uma versão

Antes, leia o `README.md`, o `CONTRIBUTING.md`, o card do perfil, em `.github/profile-card.md`, os [aspectos
legais](../legal.md) e as páginas de `docs/guide` e de `docs/contributing` contra o código ([documentação em
dia](../contributing/documentation-upkeep.md#antes-de-fechar-uma-versão)). Depois:

```bash
just release 0.1.0
```

O comando:

1. roda a conferência e se recusa a continuar se ela reprovar;
2. recusa se não houver mudanças, se o `Resumo` ainda for `Nenhuma mudança ainda.`, se a versão já existir ou se ela não
   for maior que a última. Recusa também a versão final de um pré-lançamento sem [o texto
   dela](#o-texto-da-versão-final);
3. cria `docs/releases/0.1.0.md` com data, situação (`Lançada`, ou `Pré-lançamento` se a versão tem sufixo), resumo, a
   base (a versão anterior) e todas as seções do `unreleased.md`;
4. zera o `unreleased.md`;
5. muda a versão do workspace em `Cargo.toml` e a do `wlbr` em `Cargo.lock`;
6. troca "ainda não lançada" pelo número da versão no [registro de bugs](../bugs/README.md);
7. refaz o `CHANGELOG.md`.

Depois, à mão:

- **Troque a versão no [`README.md`](../../README.md) da raiz,** na situação: o número, o link e a data.
- **Troque-a em [usar as listas num teste](../guide/using-the-lists.md#baixar),** no `git switch` e no zip das listas.
- **Reescreva a frase que diz que algo só está na `main`,** se ele sai nesta versão, como a do começo de [a lista do
  alvo](../guide/target-list.md). `git grep -n -E 'código da .main|próxima versão' -- README.md docs/guide lists` mostra
  quais são.
- **Procure o número anterior** com `git grep -n -F <versão anterior> -- README.md SECURITY.md docs/guide` e leia cada
  linha. A que conta um defeito daquela versão, ou quando uma medição foi feita, fica com o número dela.

O `just changelog-check`, que o CI roda, recusa enquanto uma das duas primeiras páginas não citar a versão nova ou citar
também outra com o `v` na frente. Nada confere a data nem as outras frases. Revise o resultado, faça o commit **numa branch
de uma issue** (`chore(release): fecha a versão 0.1.0`) e abra o pull request. Nada escreve direto na `main`.

## Publicar a versão

**Enviar a tag publica a versão, e ela não se troca depois:** um erro sai em outra versão. Antes, leia o texto que vai
sair, com `just release-notes 0.1.0`, e veja se o `build` do pull request que fecha a versão está verde: ele não é
obrigatório para o merge. Uma versão publicada com um dado de uma pessoa ou de um cliente, ou com uma credencial, tem
[outro caminho](../contributing/privacy.md#numa-versão-publicada). Se uma licença não deixa distribuir um arquivo dela,
a release sai do GitHub e a tag fica
([ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)). Depois do merge, na
`main` atualizada:

```bash
git pull --ff-only
just tag 0.1.0
git push origin v0.1.0
```

O `just tag` cria a tag `v0.1.0` só neste computador, assinada e com um texto fixo: a mensagem de uma tag é pública, e
nenhum hook a lê ([privacidade](../contributing/privacy.md#o-que-o-hook-não-vê)). Ele precisa de uma chave de assinatura
configurada no Git e cadastrada na sua conta do GitHub, como a dos commits: sem o cadastro, o workflow recusa a tag já
enviada. O comando recusa a tag se:

- o commit não está na `main` do GitHub;
- o `Cargo.toml` desse commit está em outra versão;
- falta nele a página da versão;
- o `unreleased.md` dele já tem mudanças, que sairiam sem estar na página;
- o registro de bugs dele tem uma entrada sem o número de uma versão nem "não há";
- o `README.md` ou a página de usar as listas dele não citam a versão, ou citam também outra;
- a tag já existe;
- o clone não tem o histórico inteiro.

Se o `unreleased.md` já tem mudanças, passe o commit que fechou a versão, ou outro entre ele e elas:
`just tag 0.1.0 <commit>`. Para conferir uma tag que já existe, rode
`python scripts/changelog/release_tag.py check v0.1.0`. As de antes da `0.1.0-rc.5` são recusadas, porque não têm a página
de usar as listas.

## Depois de publicar

O envio da tag roda o workflow [Release](#o-que-o-workflow-publica), que leva uns quatro minutos. Numa pasta vazia, fora do
repositório:

1. **Espere o workflow** e veja se ele ficou verde. Se a lista vier vazia, espere alguns segundos e repita. Se ele ficou
   vermelho, nada foi publicado: veja [o que fazer](#o-que-o-workflow-publica).

    ```bash
    gh run list --repo murilobarbosa2002/wordlists-pt-br --workflow release.yml --branch v0.1.0
    gh run watch --repo murilobarbosa2002/wordlists-pt-br --exit-status <ID que o comando acima mostra>
    ```

2. **Leia o texto publicado,** como quem chega pela primeira vez. Um pré-lançamento tem de estar marcado como tal, e os
   arquivos são três:

    ```bash
    gh release view v0.1.0 --repo murilobarbosa2002/wordlists-pt-br
    ```

3. **Baixe e confira** os hashes e o atestado de cada arquivo:

    ```bash
    gh release download v0.1.0 --repo murilobarbosa2002/wordlists-pt-br
    sha256sum --check SHA256SUMS
    for file in wlbr-* SHA256SUMS; do
      gh attestation verify "$file" --repo murilobarbosa2002/wordlists-pt-br || echo "RECUSADO: $file"
    done
    ```

4. **Abra o programa nos dois sistemas.** Ele tem de dizer a versão nova e montar uma lista. No Linux, ou no WSL:

    ```bash
    tar -xzf wlbr-*-linux-x86_64.tar.gz
    ./wlbr-*-linux-x86_64/wlbr --version
    echo https://loja.exemplo/clientes | ./wlbr-*-linux-x86_64/wlbr target --output alvo-linux.txt
    ```

    No Windows, no PowerShell:

    ```powershell
    Get-Item wlbr-*-windows-x86_64.zip | Expand-Archive -DestinationPath .
    & (Get-Item wlbr-*-windows-x86_64\wlbr.exe) --version
    "https://loja.exemplo/clientes" | & (Get-Item wlbr-*-windows-x86_64\wlbr.exe) target --output alvo-windows.txt
    ```

5. **Se algo estiver errado, não troque a versão publicada:** abra uma issue, e o conserto sai em outra versão. Só
   um dado de alguém, uma credencial ou um arquivo que uma licença não deixa distribuir pede [outro
   caminho](#publicar-a-versão).

## O texto da GitHub Release

`just release-notes 0.1.0` mostra o texto: o `Resumo` da página e as linhas `**Para quem usa:**` dela, por seção. Nenhuma
linha de outra versão entra, nem dos pré-lançamentos.

## O que o workflow publica

O `.github/workflows/release.yml` confere a tag de novo, roda os testes e publica uma GitHub Release com:

- o texto acima. Uma versão com sufixo sai marcada como pré-lançamento;
- `wlbr-0.1.0-windows-x86_64.zip` e `wlbr-0.1.0-linux-x86_64.tar.gz`, com o programa e as licenças;
- `SHA256SUMS`, com o hash dos dois;
- um atestado do GitHub, que cobre os três arquivos.

Se um job falhar, nenhuma release sai. Com um erro passageiro, rode o job de novo. Se o erro é do projeto, corrija-o e
feche outra versão: a tag já é pública. O que cada job faz está na página de [CI](../contributing/ci.md), e o porquê, no
[ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).
