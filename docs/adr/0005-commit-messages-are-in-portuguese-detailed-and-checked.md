# ADR-0005: Mensagens de commit são em português, detalhadas e verificadas

## Status

Aceito (2026-12-23)

## Contexto

O commit é o registro que fica quando a issue e o PR são esquecidos. "Ajustes" não ajuda quem procura, meses depois, por
que uma linha existe. Ferramentas de IA também acrescentam assinaturas à mensagem, que tiram o foco de quem responde
pela mudança.

## Decisão

- O cabeçalho segue o commitizen, `tipo(escopo): descrição`, em português e com até 72 caracteres.
- O corpo é obrigatório e diz o que mudou e por quê.
- Nenhuma linha `Co-Authored-By` nem atribuição a ferramenta de IA, tanto no commit quanto no pull request.
- Dois hooks recusam a mensagem fora do padrão: o commitizen e `scripts/hooks/verificar_commit.py`. O job `commits` do
  CI repete a conferência em cada pull request.

## Consequências

- Uma contribuição de fora pode ser recusada só pela mensagem. O [`CONTRIBUTING.md`](../../CONTRIBUTING.md) avisa.
- O hook confere o tamanho e a forma, não o idioma nem se o corpo explica de fato. Quem revisa confere.
- O texto e o título de um pull request não são conferidos por nenhuma ferramenta até a issue #11.
- Uma mensagem que começa por `Merge`, `Revert`, `fixup!` ou `squash!` passa pelo `verificar_commit.py` sem conferência.
- Os commits do Dependabot vêm em inglês e passam pela mesma conferência: um cabeçalho longo demais é recusado.

## Rever quando

Contribuições boas passarem a se perder por causa da mensagem.
