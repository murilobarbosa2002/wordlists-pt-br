Closes #

<!-- Escreva o número da issue na linha de cima, que tem de continuar a primeira. O título é tipo(escopo): descrição. -->

## O que muda

<!-- Descreva a mudança e o motivo. -->

## Checklist

- [ ] Editei `sectors/`, `seeds/` ou o código, e rodei `wlbr generate` e depois `wlbr combine` (nada de arquivo gerado editado à mão)
- [ ] `just check` passa
- [ ] Para `frameworks/`: cada termo tem fonte pública, o índice e `docs/framework-sources.md` estão em dia, e citei o resultado do `wlbr diff`
- [ ] Nenhum dado pessoal, dado vazado, URL completa de sistema real, nome de cliente ou credencial
- [ ] Se corrigi um bug, registrei a causa raiz em `docs/bugs`, com a linha no índice
- [ ] Registrei a mudança em `docs/releases/unreleased.md` e rodei `just changelog-index` (o `CHANGELOG.md` é gerado: não o edite à mão)
