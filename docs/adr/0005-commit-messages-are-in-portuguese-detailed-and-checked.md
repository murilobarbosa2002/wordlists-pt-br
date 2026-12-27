# ADR-0005: Mensagens de commit são em português, detalhadas e verificadas

## Status

Aceito (2026-12-23). Emendado (2026-12-25): o corpo passa a ter um mínimo de 100 caracteres, e o título de issue e de
pull request ganha um limite próprio, de 110. O cabeçalho do commit continua em 72. Emendado (2026-12-27): as
consequências dizem quais assinaturas de IA os hooks reconhecem. A decisão é a mesma.

## Contexto

O commit é o registro que fica quando a issue e o PR são esquecidos. "Ajustes" não ajuda quem procura, meses depois, por
que uma linha existe. Ferramentas de IA também acrescentam assinaturas à mensagem, que tiram o foco de quem responde
pela mudança.

## Decisão

- O cabeçalho segue o commitizen, `tipo(escopo): descrição`, em português e com até 72 caracteres.
- O corpo é obrigatório, tem pelo menos 100 caracteres e diz o que mudou e por quê.
- O título de uma issue e o de um pull request seguem o formato do cabeçalho, com até 110 caracteres. Eles não viram
  commit, porque a `main` só aceita merge commit.
- Nenhuma linha `Co-Authored-By` nem atribuição a ferramenta de IA, tanto no commit quanto no pull request.
- Dois hooks recusam a mensagem fora do padrão: o commitizen e `scripts/hooks/check_commit.py`. O job `commits` do CI
  repete a conferência em cada pull request.

## Consequências

- Uma contribuição de fora pode ser recusada só pela mensagem. O [`CONTRIBUTING.md`](../../CONTRIBUTING.md) avisa.
- O hook confere o tamanho e a forma, não o idioma nem se o corpo explica de fato. De assinatura de IA, ele só reconhece
  o `Co-Authored-By` e as marcas do Claude. Quem revisa confere o resto.
- O check `flow` confere o título do pull request e o da issue, e recusa, no texto do pull request, as mesmas marcas que
  o hook. O texto da issue nada confere.
- Uma mensagem que começa por `Merge`, `Revert`, `fixup!` ou `squash!` passa pelo `check_commit.py` sem conferência.
- Os commits do Dependabot vêm em inglês e passam pela mesma conferência: um cabeçalho longo demais é recusado.

## Rever quando

Contribuições boas passarem a se perder por causa da mensagem.
