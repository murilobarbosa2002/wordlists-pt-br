# Política de segurança

## Versões com suporte

Só a última release recebe correções.

## Como reportar uma falha

Falhas no próprio projeto (scripts, workflows de CI, dependências, ou uma lista que contenha dado pessoal ou sensível por engano) devem ser reportadas em particular:

1. Abra o repositório no GitHub, aba **Security**, e use **Report a vulnerability** (relatório privado de vulnerabilidade).
2. Descreva o problema, como reproduzir e o impacto.

Não abra issue pública para isso.

## Prazos

- Confirmação do recebimento em até 7 dias.
- Correção ou plano de correção em até 30 dias, conforme a gravidade.
- Divulgação coordenada: com o conserto pronto, quem mantém o projeto abre a issue e o pull request dele, e o relato é publicado depois do merge.

## Dado pessoal nas listas

Se achar CPF, CNPJ, e-mail, telefone, credencial ou qualquer dado que identifique uma pessoa em uma lista, reporte pelo canal acima. O termo é removido e, se for preciso, o histórico é limpo. Isso vale também para `third-party/` e `lists/combined/`. Nesse caso o termo sai da cópia em `third-party/`, o README da pasta passa a dizer que ela foi modificada e quando, e a combinada é gerada de novo.

## Fora de escopo

Uso das listas contra sistemas de terceiros sem autorização. Veja o aviso legal no [README](README.md).
