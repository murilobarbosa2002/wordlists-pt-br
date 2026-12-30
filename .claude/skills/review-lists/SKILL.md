---
name: review-lists
description: Revisar uma mudança em listas de palavras (tudo o que está em lists, vocabulary e third-party) antes do pull request. Use sempre que o diff toca esses arquivos.
---

# Revisar listas

Uma lista é conteúdo público e é o que as pessoas vão usar em testes. A revisão tem três partes: o formato, a origem e
a utilidade.

As regras estão em `docs/contributing/lists.md`. Leia-as antes.

1. **Formato.** Rode `just lists` (`verify`, `generate --check` e `combine --check`). Os três precisam terminar
   limpos: UTF-8, LF, sem linha vazia, sem duplicada, sem dado pessoal, sem acento, espaço, barra na ponta ou `://` no
   termo, sem comentário fora do vocabulário, e os arquivos gerados em sincronia com as fontes
   manuais.
2. **Arquivo gerado editado à mão?** `lists/content/` e `lists/parameters/` só mudam por `wlbr-lists generate`, e
   `lists/combined/directories.txt`, por `wlbr-lists combine`. Se o diff mostra uma edição manual neles, desfaça e
   regere.
3. **Origem.** Para cada termo novo, a pergunta é: é vocabulário genérico, com fonte pública? Procure o que só existe
   por causa de um cliente ou de um teste real: nome de empresa, de sistema interno, de pessoa, de produto específico
   de uma instalação, um identificador, uma rota com cara de legado de uma organização. Na dúvida, o termo sai. Chame o
   agente `privacy-reviewer` com o diff.
4. **Fonte registrada.** Uma fonte nova, e a data da consulta, vai em `docs/sources.md`, ou em
   `docs/framework-sources.md` se for de `lists/frameworks/`. Ali o termo é o caminho exato do produto, com fonte
   pública, e entra mesmo que o SecLists já o tenha: rode `wlbr-lists diff` e cite a sobreposição como métrica. Ficam de
   fora a rota que só existe numa instalação ou no servidor do fornecedor, a que entrega dado pessoal sem login e a que
   desliga algo de terceiros com uma simples visita. Nada confere isso sozinho.
5. **Utilidade.** O termo faz sentido num sistema brasileiro? Está em português, ou no inglês que é padrão em sistemas
   brasileiros? Está em minúsculas, salvo um parâmetro em `camelCase` ou o caminho exato de um produto? Marcas e
   produtos ficam em arquivo com `#! no-plural`. Plural, hífen e sublinhado são gerados e vão para o fim da lista: um
   escrito à mão só se justifica se for tão usado quanto o termo. `lists/frameworks/` e os arquivos com `#! literal` não
   ganham variação. Se um termo de `00-core.txt` executa uma ação numa visita, como `logout`, ele está também em
   `01-actions.txt`? Sem isso, ele pode entrar na lista de primeira passada, e o teste `actions.rs` só o acusa se o
   `lists/actions.grep` o conhece. Um termo de ação de qualquer arquivo sai pelo `lists/actions.grep`?
6. **Ruído.** Algo que inflaria a lista sem achar nada (variações quase iguais, palavras de uma letra, termos de
   conteúdo como nomes de cidade)? A lista é ordenada por relevância, então entrada fraca tem custo.
7. **Revisão do mantenedor.** Um PR de listas não é mergeado sem o ok dele. Diga no texto do PR o que foi acrescentado,
   de onde veio e o que ainda não foi medido.

Relate o que rodou, o resultado e o que ficou em dúvida, sem repetir dado sensível.
