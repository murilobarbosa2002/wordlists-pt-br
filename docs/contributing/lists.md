# Listas

As listas são o produto: é o que as pessoas vão carregar no `ffuf`, no `feroxbuster` e no Burp. Uma lista ruim custa
tempo de quem a usa e, num teste furtivo, custa tráfego e alertas. Esta página diz como elas são escritas, geradas e
revisadas.

## O que é escrito à mão e o que é gerado

| Caminho | Quem escreve | O que é |
| --- | --- | --- |
| `setores/*.txt` | Uma pessoa | Termos de cada setor (financeiro, saúde, educação, e-commerce, governo, infraestrutura brasileira). **Fonte da verdade** dos caminhos |
| `sementes/parametros.txt` | Uma pessoa | Nomes comuns de parâmetro. **Fonte da verdade** dos parâmetros |
| `ranking/ranking.tsv` | `wlbr ranquear` | Contagem agregada vinda da coleta. Só termo, tipo, ocorrências e domínios |
| `conteudo/diretorios.txt` | `wlbr gerar` | Caminhos: termos manuais primeiro, depois os coletados por frequência, depois as variações |
| `parametros/parametros.txt` | `wlbr gerar` | Parâmetros, na mesma ordem |
| `frameworks/*.txt` | Uma pessoa | Rotas e arquivos típicos de um framework. Têm critério de entrada próprio, abaixo |

**Nunca edite um arquivo gerado à mão.** Edite a fonte e rode `wlbr gerar`. O CI roda `wlbr gerar --verificar` e falha se
o que está no Git difere do que seria gerado. As versões `-top1k` e `-top10k` só existem quando a lista completa é
maior que o limite: não há versão menor que seja igual à completa.

## Formato

- Um termo por linha, em UTF-8, com quebra de linha LF e uma quebra no final do arquivo.
- Sem linha vazia, sem duplicada, sem espaço nas pontas e sem dado pessoal. `wlbr verificar` confere tudo isso.
- Em minúsculas, sem acento: uma pessoa escreve `relatorio`, e o `gerar` produz as variações (hífen, sublinhado,
  plural). Marcas e nomes de produto (`pagseguro`, `cielo`) não ganham plural.
- Linhas que começam por `#` são comentários de arquivo e não viram termo. A linha `#! sem-plural` é uma diretiva: ela
  desliga o plural para o arquivo inteiro, e é o que `setores/infra-br.txt` usa para marcas e produtos.
- A ordem importa: a lista é lida de cima para baixo, e o que está no topo é o que acha mais coisa nas primeiras
  requisições. Termo fraco no topo tem custo.

## O que entra

Vocabulário **genérico**, de fonte pública ou de conhecimento geral de como sistemas brasileiros são construídos:
nomes de módulos de um ERP, de rotas de um e-commerce, de etapas de um processo de saúde ou de governo.

O que **não** entra, nem anonimizado:

- nome de cliente, de empresa, de órgão ou de pessoa que não seja vocabulário comum;
- domínio, IP ou rota de um sistema real, ou um termo que só existe por causa de um teste;
- dado vazado (senha, e-mail, lista de usuários);
- dado pessoal de qualquer tipo.

Na dúvida, o termo sai. Veja [privacidade](privacy.md).

## Fontes

Toda fonte usada, e a data em que foi consultada, vai em [`fontes.md`](../fontes.md). Uma fonte sem licença não é usada.
Só nomes de rota são extraídos de código aberto, nunca trechos de código. A coleta de URLs arquivadas segue as regras de
[aspectos legais](../legal.md): só segmentos de caminho e nomes de parâmetro, nunca uma URL completa nem um valor.

## Critério de entrada em `frameworks/`

Um termo de `frameworks/` só entra se **não** estiver em nenhuma lista de `Discovery/Web-Content/` do SecLists. Rode

```bash
wlbr diff --seclists <pasta-do-seclists> --lista frameworks/<arquivo>.txt
```

e cole o resultado no PR. Nas listas em português a sobreposição é só uma métrica: termos em inglês que o SecLists já
tem ficam de fora.

## Regras de corte da coleta

`config/coleta.toml` decide o que a coleta deixa passar: o termo precisa aparecer em um mínimo de domínios e de vezes,
ter tamanho razoável, pouco número e nenhum padrão de ID, data, hash ou título de notícia, e não estar na stoplist.
Mudar uma regra muda o que a coleta produz: descreva o efeito no PR.

## Revisão

Uma lista é conteúdo público. **Um PR que mexe em listas só é mergeado depois do ok de quem mantém o repositório,**
mesmo com o CI verde. O texto do PR diz o que foi acrescentado, de onde veio e o que ainda não foi medido. Use a skill
`review-lists` e o agente `privacy-reviewer` antes de abrir.

O projeto ainda não tem uma medição de que as listas achem mais que as do SecLists. Não afirme o contrário.
