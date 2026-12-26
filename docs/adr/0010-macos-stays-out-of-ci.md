# ADR-0010: O macOS fica fora do CI

## Status

Aceito (2026-12-23). Emendado (2026-12-26): as dependências de rede, que compilavam código em C, saíram com o
[ADR-0018](0018-wlbr-does-not-collect-sites.md). A decisão é a mesma.

## Contexto

O plano era testar em Linux, Windows e macOS. Nos testes de 2026-12-23, os jobs em runners Apple Silicon ficaram até 20
minutos na fila sem receber uma máquina, e o resultado do CI esperava por eles. Os runners Intel funcionaram, mas serão
aposentados pelo GitHub.

## Decisão

- A matriz do job `quality` tem só `ubuntu-latest` e `windows-latest`.
- A documentação diz que o macOS não é testado, em vez de prometer que funciona.

## Consequências

- O código do projeto não usa nada próprio de um sistema e deve compilar no macOS, mas ninguém verifica. Um
  defeito só do macOS chega por uma issue.
- Publicar um binário para macOS exigiria antes um jeito de compilá-lo e testá-lo.
- As listas não são afetadas: são arquivos de texto.

## Rever quando

Um runner Apple Silicon passar a atender o repositório em poucos minutos, ou alguém se oferecer para testar no macOS.
