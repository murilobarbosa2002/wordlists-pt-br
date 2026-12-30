Closes #

<!-- Escreva o número da issue na linha de cima, que tem de continuar a primeira. O título é tipo(escopo): descrição. -->

## O que muda

<!-- Descreva a mudança e o motivo. -->

## Documentação

<!-- Que páginas mudaram com esta mudança? Se nenhuma, diga por quê. Se ela tira um dado de alguém, não escreva o motivo. O que abrir está em docs/contributing/documentation-upkeep.md. -->

## Checklist

- [ ] Se mudei `vocabulary/` ou uma regra que altera as listas, rodei `cargo run -p wlbr-lists -- generate` e depois `cargo run -p wlbr-lists -- combine` (nada de arquivo gerado editado à mão). Numa refatoração, não
- [ ] `just check` e `just hooks` passam, e, se mudei uma página, o `just site`
- [ ] Para `lists/frameworks/`: cada termo tem fonte pública, o índice e `docs/framework-sources.md` estão em dia, e citei o resultado do `wlbr-lists diff`
- [ ] Nenhum dado pessoal, dado vazado, URL completa de sistema real, nome de cliente ou credencial
- [ ] Se corrigi um bug, registrei a causa raiz em `docs/bugs`, com a linha no índice
- [ ] Registrei a mudança em `docs/releases/unreleased.md` e rodei `just changelog-index` (o `CHANGELOG.md` é gerado: não o edite à mão)
