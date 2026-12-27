# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A documentação ganha uma convenção de escrita.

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
