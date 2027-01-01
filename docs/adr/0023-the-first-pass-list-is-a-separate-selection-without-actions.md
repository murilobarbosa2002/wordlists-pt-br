# ADR-0023: A primeira passada tem uma lista própria, curta e sem os nomes que executam uma ação

## Status

Aceito (2026-12-27). Emendado (2026-12-30): o `generate` é do `wlbr-lists`
([ADR-0019](0019-the-library-only-has-rules-and-the-program-lives-in-src-bin-wlbr.md)). A decisão é a mesma. Emendado
(2026-12-31): a medição com sistemas instalados, que pedia a revisão, foi feita com o MapOS, o SAPL e o i-Educar. Na raiz
e nas pastas já vistas, a lista achou 13, 8 e 15 rotas, e as 150 primeiras linhas da `-top1k` sem as ações, 14, 8 e 16
([o ensaio](../guide/using-the-lists.md#quanto-as-listas-acham)). Só ela achou 5 rotas, como `api/docs` e `_ignition/health-check`,
que mostram a tecnologia, e só as 150 linhas acharam 7. A decisão é a mesma, porque a diferença é pequena e os nomes de
ação ficam de fora sem precisar do filtro.

## Contexto

Quem testa com cuidado faz de 1 a 5 requisições por segundo. As 1.000 linhas da `-top1k` levam de 3 a 17 minutos por
site.

A `-top1k` é o começo da lista de caminhos, que segue o uso medido em projetos públicos. Essa medição olha as rotas que
cada projeto escreve, e não as do produto que ele instala. Por isso os nomes que revelam a tecnologia do alvo, como
`.git/HEAD` e `wp-login.php`, só começam na posição 795. E `logout`, que encerra a sessão de quem testa, está na
terceira linha.

Três caminhos foram descartados:

- **Mudar a ordem da lista de caminhos.** Os números do `README.md` deixariam de valer, e quem já usa a lista veria
  outra.
- **Escrever a lista curta à mão.** Ela repetiria o vocabulário e ficaria para trás quando ele mudasse.
- **O gerador conhecer o nome dos arquivos do vocabulário.** Renomear um deles mudaria a lista em silêncio.

## Decisão

- O `wlbr generate` grava `lists/content/directories-first-pass.txt`, com até 150 linhas: o começo do núcleo e, depois,
  todos os nomes que revelam a tecnologia.
- **Um nome que executa uma ação numa visita fica de fora,** como `logout`, `cancelar` e `cron`. Os de formulário e de
  listagem, como `edit`, `new` e `register`, podem entrar.
- Quem diz o papel de um arquivo do vocabulário é uma diretiva: `#! technology` e `#! action`.
- As outras listas não mudam.

## Consequências

- São mais 150 requisições para quem roda também a `-top1k`, porque os termos se repetem.
- A ordem da lista não foi medida: a amostra usada na medição não tem as rotas dos produtos instalados.
- Um termo novo em `02-stack-markers.txt` tira o último do núcleo. Com 150 deles, o núcleo some da lista.
- Nada confere se um nome de ação do núcleo falta em `01-actions.txt`. Um teste confere que os que estão lá não entram, e
  outro, que nenhum nome da lista casa com o filtro `lists/actions.grep` (2026-12-29).

## Rever quando

Outra medição com sistemas instalados mostrar que a lista acha menos de três quartos do que acha o começo da
`-top1k` sem as ações, ou `02-stack-markers.txt` passar de 120 termos.
