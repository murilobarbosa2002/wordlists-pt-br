# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O programa de Windows deixa de levar a biblioteca de C da Microsoft, o `wlbr target` passa a apontar a
  linha de uma senha num parâmetro, e a documentação ganha uma convenção de escrita.

## Alterado

### O programa de Windows é montado com o MinGW-w64

O programa publicado para Windows levava dentro a biblioteca de C da Microsoft. Agora ele é montado com o MinGW-w64 e
usa a que vem no Windows 10 ou mais novo.

**Por quê.** A lista do que a Microsoft permite redistribuir não cita essa biblioteca embutida num programa, e a licença
exige que quem distribui e quem recebe aceitem termos que protejam o código dela. As licenças do MinGW-w64 permitem
distribuir com o aviso junto, e a do GCC tem uma exceção para o programa compilado.

**Como funciona.** O workflow usa o alvo `x86_64-pc-windows-gnu`, com o MinGW-w64 que vem na máquina do GitHub, e roda
nele os testes do `wlbr`. O pacote leva os avisos do MinGW-w64 e do GCC, e o workflow recusa um programa que peça uma
DLL do Visual C++, do GCC ou do MinGW-w64.

**Onde está.** `.github/workflows/release.yml` e `scripts/release/package.py`.

**Limites.** O programa só é aberto na máquina do GitHub, e não num Windows 10 sem ferramentas de desenvolvimento. O CI
de todo pull request continua no alvo `x86_64-pc-windows-msvc`, o de quem desenvolve no Windows. Não foi medido se algum
antivírus trata o programa novo de outro jeito. O alvo novo está sem mantenedores no Rust, e pode perder o nível de
suporte que tem hoje.

**Testes.** Um teste do `package.py` cobre dois avisos da mesma biblioteca na mesma pasta.

**Referências.** [ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md)
e [aspectos legais](../legal.md#código-de-terceiros-no-programa).

**Para quem usa:** o programa de Windows não leva mais a biblioteca de C da Microsoft. Ele continua a abrir sem instalar
nada, no Windows 10 ou mais novo.

## Corrigido

### O `wlbr target` aponta uma senha num parâmetro

O comando dizia "URLs com documento, e-mail, conta ou senha", mas só reconhecia a senha que vem antes do `@`. Uma URL
com `?senha=abc123` não aparecia entre as linhas a conferir.

**Por quê.** Uma senha na URL fica no histórico do navegador e no log do servidor, e é um achado do teste. Quem confiava
no aviso não a via.

**Como funciona.** A linha é apontada quando um parâmetro com `senha`, `password`, `passwd` ou `pwd` no nome tem um
valor, ou com `pass` como palavra inteira. Vale também depois do `#`, comum numa SPA, e numa URL dentro de outro
parâmetro. A senha não aparece na mensagem.

**Onde está.** `find_sensitive_data` e `has_a_password`, em `crates/wlbr/src/target.rs`.

**Limites.** `resenha` e `desenhar` contêm a palavra e são descartados, e com eles um nome como `trocadesenha`. `pass`
só vale separado, porque `compass` e `passagem` também o contêm: `userpass` não é reconhecido. Um nome como
`showPassword` é apontado sem ser uma senha. Um `&` sem codificar dentro da senha leva o resto dela para a lista, como
em qualquer parâmetro. Um token ou uma chave sem 32 caracteres seguidos continua sem aviso.

**Testes.** Unitários em `target.rs`, e o comando inteiro em `crates/wlbr/tests/target.rs`.

**Referências.** [ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md).

**Para quem usa:** o `wlbr target` agora aponta também a linha em que uma senha está num parâmetro da URL, como
`?senha=`, sem mostrar a senha.

## Documentação

### A documentação segue uma convenção de escrita

`docs/contributing/writing.md` diz como escrever as páginas, os ADRs, os bugs, o changelog, as issues e os commits.

**Por quê.** O que cada texto precisa ter estava em cinco lugares, e nada dizia como escrever nem como evitar o texto
genérico que um modelo de IA tende a produzir.

**Como funciona.** São nove princípios, uma tabela do que cortar, a forma, o que cada texto precisa ter e cinco passos
de revisão, com as fontes no fim da página. O hook `check-writing` recusa um `.md` com uma frase de estoque, emoji,
seta, aspas curvas ou travessão. No Claude Code, uma regra carrega sozinha ao abrir um `.md`, a skill `write-docs` guia
a escrita, e o agente `writing-reviewer` faz a segunda leitura.

**Onde está.** `docs/contributing/writing.md`, `scripts/writing/check_writing.py` e `.claude/`.

**Limites.** O hook só conhece frases fixas: um fato errado ou uma frase vaga só a revisão vê. Os estudos citados não
medem documentação técnica.

**Testes.** `scripts/writing/test_check_writing.py`.

### O Claude Code recusa o envio forçado em qualquer posição

O `settings.json` só recusava `--force`, `--force-with-lease` e `-f` logo depois de `git push`. Em outra posição, ou
como `+branch` e `--mirror`, o envio só pedia confirmação. Agora as cinco formas são recusadas em qualquer posição, no
Bash e no PowerShell.

**Por quê.** Um envio forçado reescreve o que outra pessoa já pode ter baixado.

**Como funciona.** Ele também pede confirmação antes de criar, mudar ou apagar uma release pelo `gh release`, porque uma
versão sai pela tag. Ver uma release não entra na regra. O apelido `new`, do `gh issue`, do `gh pr` e do `gh release`,
escapava, e agora vale como `create`.

**Onde está.** `.claude/settings.json` e a nota no `CLAUDE.md`.

**Limites.** As regras olham o texto do comando: `git -C pasta push` escapa, e `git push -uf` só pede confirmação. As
formas foram medidas no Claude Code 2.1.358: todas no Bash, e no PowerShell o envio forçado e a criação de uma release.
Outra versão pode ler as regras de outro jeito.
