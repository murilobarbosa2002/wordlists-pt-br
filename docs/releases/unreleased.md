# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` passa a apontar a linha de uma senha num parâmetro, e a documentação ganha uma convenção de
  escrita.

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
