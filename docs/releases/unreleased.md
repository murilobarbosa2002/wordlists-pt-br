# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A documentação diz o que fazer com um dado pessoal numa versão publicada, e a página legal cita a redação
  vigente da LGPD.

## Build e publicação

### A release da `0.1.0-rc.0` foi apagada do GitHub

A release e os três arquivos dela saíram do GitHub em 2026-12-27. A tag `v0.1.0-rc.0`, o código e a [página do
changelog](0.1.0-rc.0.md) ficam.

**Por quê.** O programa de Windows dela levava dentro a biblioteca de C da Microsoft
([aspectos legais](../legal.md#código-de-terceiros-no-programa)). A `0.1.0-rc.1` não leva.

**Limites.** O zip do código da `0.1.0-rc.0` continua disponível pela tag. Ele não traz o programa.

## Documentação

### O que fazer com um dado pessoal numa versão publicada

`docs/contributing/privacy.md` traz os passos de quem mantém, e o `SECURITY.md`, o que esperar de um relato.

**Por quê.** O zip do código de cada versão leva as listas, e uma versão publicada não se troca. Até aqui, o
`SECURITY.md` dizia que uma versão publicada continuava com o termo, e nenhuma página trazia os passos. Ele também
prometia publicar todo relato privado, o que republicaria o dado.

**Como funciona.** As versões com um dado que identifica uma pessoa ou um cliente, ou com uma credencial, são apagadas
com a tag. Um nome próprio que já estava na lista de terceiros sai na próxima versão. Limpar o histórico é decidido caso
a caso, antes do pull request que tira o dado. Um relato sobre um dado desses é fechado sem ser publicado.

**Onde está.** `docs/contributing/privacy.md` e `SECURITY.md`.

**Limites.** Os passos não foram ensaiados inteiros: o `--cleanup-tag` não foi testado numa versão imutável, nem a
limpeza do histórico neste repositório, de hashes SHA-256.

**Referências.** [ADR-0021](../adr/0021-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md).

### A página legal cita a redação vigente da LGPD

Os trechos da lei citados em `docs/legal.md` foram conferidos na versão compilada do Planalto e no texto atualizado da
Câmara. Os dois trazem o mesmo texto, e nenhum trecho citado mudou. O resumo do artigo 12 ficou mais exato, e entraram o
§7º do artigo 7º, sobre outra finalidade para um dado público, e o artigo 48, sobre avisar a pessoa e a autoridade.

**Por quê.** O resumo vinha de um texto com versões empilhadas, e a própria página pedia para conferir a redação vigente
antes da `0.1.0`.

**Onde está.** `docs/legal.md`, `docs/sources.md`, `SECURITY.md` e a seção "Avisar a pessoa, a autoridade ou o
cliente", em `docs/contributing/privacy.md`.

**Limites.** É uma leitura do projeto, não um parecer jurídico. O texto da Resolução CD/ANPD nº 15/2024 não foi lido: o
prazo de três dias úteis vem da página da ANPD.
