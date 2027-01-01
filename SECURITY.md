# Política de segurança

## Versões com suporte

As correções entram na `main` e saem na próxima versão. Uma versão já publicada não é refeita. Ela pode ser apagada se trouxer um dado de uma pessoa ou de um cliente, ou uma credencial ([os casos](#dado-pessoal-nas-listas)), ou algo que uma licença não deixa distribuir.

As releases anteriores à `0.1.0-rc.5` foram apagadas do GitHub ([aspectos legais](docs/legal.md#código-de-terceiros-no-programa)). A da `0.1.0-rc.0` saiu em 27/12/2026, porque o programa de Windows dela levava a biblioteca de C da Microsoft. As da `0.1.0-rc.1` à `0.1.0-rc.4` saíram em 01/01/2027, porque os pacotes não traziam a licença de duas partes da biblioteca padrão do Rust. O `wlbr` delas também põe na lista do alvo senhas que o da `0.1.0-rc.5` tira. As tags e o código ficam. Quem baixou um desses programas deve trocá-lo pelo da última versão publicada.

## Como reportar uma falha

Falhas no próprio projeto (o `wlbr`, os pacotes publicados, scripts, workflows de CI, dependências, ou uma lista que contenha dado pessoal ou sensível por engano) devem ser reportadas em particular:

1. Abra o repositório no GitHub, aba **Security**, e use **Report a vulnerability** (relatório privado de vulnerabilidade).
2. Descreva o problema, como reproduzir e o impacto.

Não abra issue pública para isso.

## Prazos

- Confirmação do recebimento em até 7 dias. O prazo da lei para um dado pessoal pode ser mais curto: comece o título do relato por "Dado pessoal".
- Correção ou plano de correção em até 30 dias, conforme a gravidade.
- Divulgação coordenada: com o conserto pronto, quem mantém o projeto abre a issue e o pull request dele, e o relato é publicado depois do merge. Um relato sobre dado pessoal, dado de cliente ou credencial é fechado sem ser publicado.

## Dado pessoal nas listas

Se achar CPF, CNPJ, e-mail, telefone, credencial ou qualquer dado que identifique uma pessoa em uma lista, reporte pelo canal acima, com o arquivo e a linha, sem copiar o dado. O termo sai das listas da `main`. Limpar o histórico é decidido caso a caso, e o GitHub pode guardar uma cópia nas referências dos pull requests. Isso vale também para `third-party/` e `lists/combined/`. Nesse caso o termo sai da cópia em `third-party/`, o README da pasta passa a dizer que ela foi modificada e quando, e a combinada é gerada de novo.

**Nas versões já publicadas:** se o dado identifica uma pessoa ou um cliente, ou é uma credencial, as versões que o trazem são apagadas, e sai outra sem ele. Um nome próprio que já estava na lista de terceiros, como ela foi publicada, sai na próxima versão, e as anteriores ficam. Enquanto o histórico não for limpo, o código de uma versão apagada ainda abre pelo hash do commit. Não dá para apagar o que alguém já baixou nem um fork.

## Fora de escopo

Uso das listas contra sistemas de terceiros sem autorização. Veja o aviso legal no [README](README.md).
