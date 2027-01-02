# Registro de bugs

Todo bug real encontrado e corrigido neste repositório, com a causa e a lição, separado por categoria. O porquê deste
registro está no [ADR-0006](../adr/0006-every-fixed-bug-is-recorded-with-its-root-cause.md).

**Leia este índice antes de um trabalho que não seja trivial**, para não repetir um erro que já aconteceu.

## Como ele se relaciona com o resto

- **O changelog técnico** ([`docs/releases`](../releases/README.md)) diz o que mudou em cada versão. Este registro diz
  por que o bug existiu, como foi achado e como saber que não voltou. Um não substitui o outro.
- **A lição que vale para outros lugares** vai também para a página da área em
  [`docs/contributing`](../contributing/README.md), e uma decisão vai para um [ADR](../adr/README.md).
- **Entra aqui** o bug real que foi corrigido e a falha de processo que deixou uma lição. Uma ideia de melhoria não
  entra, e um defeito ainda aberto fica numa issue até ser corrigido. O limite de um serviço de fora que virou uma
  decisão fica só no ADR, como o [macOS fora do CI](../adr/0010-macos-stays-out-of-ci.md). Uma senha que ainda vai para
  a lista do alvo é uma issue ou um limite pela tabela do
  [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).
- **Uma falha de segurança** segue o [`SECURITY.md`](../../SECURITY.md) e só entra aqui depois de corrigida.
- **Nenhuma entrada cita um cliente,** nem um nome da lista de bloqueio, nem um dado de um teste real. Vale o que está
  em [privacidade](../contributing/privacy.md).

## Índice

| Data | Categoria | Título | Severidade | Commit | Arquivo |
| --- | --- | --- | --- | --- | --- |
| 2026-12-23 | CI e GitHub | Todos os jobs falhavam no checkout | Alta | `e4a25394` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-23 | Hooks e testes | Um commit com teste quebrado passava pelo hook | Média | `3e50ae31` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-23 | Fluxo de trabalho | Guardar o trabalho com `git stash -u` desligou o hook que estava em teste | Média | `3dc5cf0a` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-23 | Listas | O gerador criava plurais como `cupoms` e `promocaos` | Média | `2ff4fcdc` | [lists.md](lists.md) |
| 2026-12-23 | CI e GitHub | O gitleaks travava o job `hooks` em alguns pull requests | Média | `1dda90ae` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-23 | CI e GitHub | Renomear a branch de um PR aberto fechou o PR | Baixa | não há | [ci-and-github.md](ci-and-github.md) |
| 2026-12-23 | Hooks e testes | O bloqueio de nomes de clientes não checava nada numa worktree | Alta | `f78c4ea3` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-23 | Hooks e testes | Um teste que roda `git` agiu no repositório real | Alta | `f78c4ea3` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-23 | Hooks e testes | No Windows, os testes do hook falhavam com `WinError 6` | Baixa | `f78c4ea3` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-23 | Fluxo de trabalho | O push rodou depois de um commit recusado | Baixa | não há | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-23 | Listas | O gerador punha plural em verbo e sigla e mudava a grafia dos parâmetros | Média | `b70c52b8` | [lists.md](lists.md) |
| 2026-12-24 | Listas | A conferência das listas recusava nomes compridos legítimos | Média | `7935e0a3` | [lists.md](lists.md) |
| 2026-12-24 | Fluxo de trabalho | O `CLAUDE.md` continuou mandando copiar a lista de clientes depois do conserto | Média | `81be1c67` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-24 | Fluxo de trabalho | O comando de criar uma worktree mexia na branch errada | Média | `bb45bcad` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-24 | CI e GitHub | A documentação dizia que o CI procurava segredos no histórico inteiro | Média | `c2835d70` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-24 | CI e GitHub | O modelo de termo novo pedia uma etiqueta que não existe | Baixa | `44cb2fe7` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-25 | CI e GitHub | O link de falha de segurança não levava ao relatório privado | Média | `5e3c3936` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-25 | CI e GitHub | Os modelos de issue pediam versões e listas que não valem para o projeto | Baixa | `5e3c3936` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-26 | Coleta | O nome de um setor podia levar a coleta a escrever fora da pasta dela | Alta | `3bbbc40d` | [collection.md](collection.md) |
| 2026-12-26 | Listas | A conferência das listas passava sem conferir quando faltava uma pasta | Alta | `a9e77ed4` | [lists.md](lists.md) |
| 2026-12-26 | Listas | O `verify` e o `generate` não diziam qual arquivo falhou | Média | `c0610609` | [lists.md](lists.md) |
| 2026-12-26 | Listas | O `combine` e o `diff` não diziam qual arquivo falhou | Média | `8e86416d` | [lists.md](lists.md) |
| 2026-12-26 | Listas | O `verify` e o `diff` pulavam em silêncio um link que não conseguiam seguir | Alta | `d262daa7` | [lists.md](lists.md) |
| 2026-12-26 | Listas | Três comandos ignoravam listas sem avisar | Alta | `eb905bf4` | [lists.md](lists.md) |
| 2026-12-26 | Listas | Uma versão `-top1k` antiga sobrava quando a lista encolhia | Média | `07d8fd2f` | [lists.md](lists.md) |
| 2026-12-26 | Hooks e testes | O bloqueio de nomes de clientes não via tudo o que ia no commit | Alta | `ca1f0e7c` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-26 | Hooks e testes | O aviso de que a lista de nomes não existe ficava escondido | Alta | `d928b563` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-26 | Listas | O `verify` aprovava uma lista fora das pastas que ele conhece | Alta | `312d129a` | [lists.md](lists.md) |
| 2026-12-26 | Listas | No Windows, os erros do `combine` misturavam os separadores | Baixa | `b211b125` | [lists.md](lists.md) |
| 2026-12-26 | Listas | O filtro de dados pessoais não reconhecia o CNPJ com letras | Alta | `c567f12a` | [lists.md](lists.md) |
| 2026-12-27 | Listas | Uma diretiva escrita errada mudava a lista em silêncio | Média | `6135a68c` | [lists.md](lists.md) |
| 2026-12-27 | Listas | Uma lista que mudava de nome deixava o arquivo antigo | Média | `cb813f27` | [lists.md](lists.md) |
| 2026-12-27 | Listas | A lista combinada que mudava de nome deixava o arquivo antigo | Média | `ab3866ab` | [lists.md](lists.md) |
| 2026-12-27 | Fluxo de trabalho | Os guias contradiziam as páginas das convenções | Média | `8f85f807` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-27 | Fluxo de trabalho | A versão final não fechava depois de um pré-lançamento | Média | `2e2adf9a` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-27 | CI e GitHub | O modelo de sugerir termos aceitava a experiência própria como origem | Média | `f4b076cc` | [ci-and-github.md](ci-and-github.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` prometia apontar senha e só via a que vem antes do `@` | Média | `3d9ff868` | [target.md](target.md) |
| 2026-12-27 | Fluxo de trabalho | O programa de Windows da `0.1.0-rc.0` levava uma biblioteca de licença não conferida | Média | `0d1f0fa2` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-27 | Fluxo de trabalho | O `SECURITY.md` prometia publicar todo relato privado, até o de um dado pessoal | Média | `15a221f6` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` ignorava uma URL entre aspas ou no meio da linha | Média | `3d8b1bc2` | [target.md](target.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` punha na lista a senha de uma credencial vazada | Alta | `b1add336` | [target.md](target.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` lia o corpo de um formulário como endereço | Alta | `e86edce2` | [target.md](target.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` não apontava um login dentro de um parâmetro, com um IP ou um símbolo junto do `@` | Média | `e86edce2` | [target.md](target.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` tomava por vazia a senha que começa por um símbolo codificado | Média | `d0872bc9` | [target.md](target.md) |
| 2026-12-27 | Lista do alvo | O `wlbr target` não apontava a senha de um `.env` e punha um pedaço dela na lista | Alta | `61ff1c97` | [target.md](target.md) |
| 2026-12-28 | Lista do alvo | O `wlbr target` não lia a URL depois de um `:` e punha o nome do arquivo na lista | Média | `786bebe5` | [target.md](target.md) |
| 2026-12-28 | Listas | O exemplo do `feroxbuster` visitava também os links de sair e de excluir | Alta | `4f0e7c30` | [lists.md](lists.md) |
| 2026-12-28 | Fluxo de trabalho | A página de montar a máquina dava um comando que o Ubuntu recusa | Média | `4f0e7c30` | [workflow-and-process.md](workflow-and-process.md) |
| 2026-12-28 | Lista do alvo | O `wlbr target` perdia uma URL, um CPF ou um caminho sem dizer | Média | `adc09454` | [target.md](target.md) |
| 2026-12-28 | Lista do alvo | O `wlbr target` ainda punha um pedaço de senha na lista | Alta | `90ba5655` | [target.md](target.md) |
| 2026-12-28 | Lista do alvo | O `wlbr target` punha pedaços de uma chave privada na lista | Alta | `ddfcb799` | [target.md](target.md) |
| 2026-12-28 | Hooks e testes | O CodeQL e o gitleaks reprovaram três pull requests pelo nome de uma variável de teste | Baixa | `eeb04a68` | [hooks-and-tests.md](hooks-and-tests.md) |
| 2026-12-28 | Lista do alvo | O `wlbr target` não reconhecia a chave do PuTTY nem uma chave sem o começo | Alta | `eeb04a68` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` deixava passar a senha com parêntese, chave, `<`, `>` ou aspas | Alta | `288ccab2` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` perdia os nomes de um site interno com porta | Média | `2d4b358f` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` não apontava a senha com `+` num `.env` ou num parâmetro | Média | `74894e4e` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` perdia os nomes depois de uma senha vazia ou com aspa | Média | `3199c00a` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` apontava uma query comum como senha | Baixa | `7af31e67` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | O `wlbr target` punha na lista a senha de uma credencial com CPF | Alta | `7d7f5e4b` | [target.md](target.md) |
| 2026-12-29 | Lista do alvo | Três formas de credencial ainda deixavam a senha na lista | Alta | `8fefe3fd` | [target.md](target.md) |
| 2026-12-29 | Listas | Os comandos do `README.md` pediam nomes que executam uma ação | Alta | `f92e8071` | [lists.md](lists.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` punha na lista a senha que vem depois de um `:` no caminho | Alta | `5e79ffff` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` punha na lista a senha de um hash quebrado | Alta | `804adb06` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` punha na lista a senha de um login escrito com uma barra | Alta | `e2b210d8` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` punha na lista a senha de um login com barra depois de um endereço | Alta | `2a929d24` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` não apontava a senha de um arquivo de configuração na saída do `grep` | Alta | `f6542ef9` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | Uma query com um caminho e um `:` perdia o parâmetro seguinte e era apontada à toa | Média | `6a25d621` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` punha na lista a senha de uma conta do Windows depois de um caminho | Alta | `d0994977` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` perdia o nome que vem antes de uma barra vertical | Média | `7313df62` | [target.md](target.md) |
| 2026-12-30 | Lista do alvo | O `wlbr target` perdia as rotas de um log em colunas | Média | `57c60ead` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` levava segundos numa linha enorme com o mesmo padrão repetido | Baixa | `d6383b6b` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` tomava por e-mail uma imagem como `logo@2x.png` | Média | `05da1bbe` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O código de um anúncio escondia um token de verdade no relato do `wlbr target` | Média | `2ed5575e` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` perdia a rota de um log depois de uma senha vazia | Média | `dbfab3d4` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` lia mal uma saída com cor | Alta | `6e1b3a6f` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` perdia as rotas da tela do `gobuster`, do `nmap` e do `nikto` | Média | `2d040916` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` perdia a rota de um log em colunas ao lado de uma senha | Média | `9c6dc248` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` não lia o XML do `nmap` e apontava à toa a linha do `hydra` | Média | `c4c4e802` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O `wlbr target` não lia uma coleção do Postman e punha `:id` e `FUZZ` na lista | Alta | `36f04228` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | O XML do Burp em base64 perdia os campos dos formulários e as senhas | Média | `9f3c2d03` | [target.md](target.md) |
| 2026-12-31 | Lista do alvo | A rota com acento na saída do `nmap` virava um nome cortado | Média | `00ce376f` | [target.md](target.md) |
| 2026-12-31 | Fluxo de trabalho | O texto da versão final repetia defeitos já consertados | Média | `15960109` | [workflow-and-process.md](workflow-and-process.md) |
| 2027-01-01 | Fluxo de trabalho | Os pacotes do `wlbr` não traziam a licença de duas partes do Rust | Média | `b6dd724d` | [workflow-and-process.md](workflow-and-process.md) |
| 2027-01-01 | Lista do alvo | A senha depois de um endereço com query ia para a lista | Alta | `5e218c1b` | [target.md](target.md) |
| 2027-01-01 | Lista do alvo | O acento no log do nginx e do Apache escondia a senha da linha | Alta | `64bb143b` | [target.md](target.md) |
| 2027-01-02 | CI e GitHub | O site mostrava uma barra invertida a mais no código de uma tabela | Baixa | `94a2c1cb` | [ci-and-github.md](ci-and-github.md) |

A `main` foi reescrita uma vez, em 2026-12-23. Por isso os commits citados são os da história atual, e alguns têm data
posterior à do conserto original.

## Categorias

- [ci-and-github.md](ci-and-github.md): jobs do CI, actions, pull requests, modelos do GitHub e o site da
  documentação.
- [collection.md](collection.md): a coleta, que saiu do `wlbr`. A entrada fica pela lição.
- [hooks-and-tests.md](hooks-and-tests.md): hooks de commit, de mensagem e de push, e os testes do repositório.
- [lists.md](lists.md): o que o gerador produz, o que a conferência das listas aceita ou recusa, e os exemplos de como
  usar as listas.
- [target.md](target.md): o `wlbr target`, com o que ele lê, o que vai para a lista do alvo e o que ele aponta.
- [workflow-and-process.md](workflow-and-process.md): worktrees, branches, commits, envio, versões e as instruções de
  trabalho.

Uma categoria nova é um arquivo novo, com o nome em inglês, e uma linha nesta lista no mesmo commit.

## Severidade

| Severidade | Quando |
| --- | --- |
| Crítica | Um dado de cliente, um dado pessoal ou um segredo chega ao repositório, ou trabalho é perdido |
| Alta | Uma proteção fica desligada sem ninguém perceber, algo age onde não devia, o trabalho de todos para, ou uma senha ou chave achada num teste vai para a lista do alvo |
| Média | Um resultado sai errado, uma instrução leva ao erro, ou um caminho quebra e há contorno |
| Baixa | Texto, aviso ou incômodo |

## Registrar um bug

1. A entrada vai no mesmo pull request do conserto, num commit depois dele: assim ela pode citar o commit que corrigiu.
2. Escreva a seção no arquivo da categoria, no fim, com o modelo abaixo.
3. Acrescente a linha ao índice, em ordem de data.
4. Se a lição vale para outros lugares, atualize a página de [`docs/contributing`](../contributing/README.md).

```markdown
## Título curto, que diz o que a pessoa via

- **Data:** AAAA-MM-DD, a do conserto
- **Severidade:** baixa | média | alta | crítica
- **Commit:** `abcdef12`, o do conserto, ou "não há", se a correção não foi um arquivo
- **Versão:** `X.Y.Z`, a primeira com o conserto, "ainda não lançada" ou "não há", se não há commit

### O que aconteceu

### Causa raiz

### Como foi encontrado

### Impacto

### Correção

### Verificação
```

- **Versão:** é a primeira linha de `git tag --sort=creatordate --contains <commit>`, sem o `v`, com o último commit do
  conserto. Sem nenhuma tag, escreva só "ainda não lançada": o `just release` troca pelo número
  ([como](../releases/README.md#fechar-uma-versão)). Uma versão anterior à da entrada tem o bug, se ele já existia nela.
  A `0.1.0-rc.0` foi a primeira: o que ela já trouxe consertado nunca saiu numa versão.
- **Causa raiz:** se ela não foi encontrada, a entrada diz isso, sem inventar uma.
- **Como foi encontrado:** se o registro da época não diz, a entrada também diz isso.
- **Verificação:** o teste que falha sem o conserto, o que foi conferido à mão e o que nada confere.
