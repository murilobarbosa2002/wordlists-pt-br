# O que o `wlbr target` lê

Linhas soltas e saídas de ferramentas, com o que o `wlbr target` tira de cada uma. O teste `tests/reading.rs` lê tudo de
novo e falha se um nome, um parâmetro, um aviso ou o número de caminhos sem nome mudou. Tudo aqui é inventado: o site
`loja.exemplo`, os usuários, as senhas, o CPF e as chaves.

| Arquivo | O que tem |
| --- | --- |
| `lines.txt` | Um caso por linha: as formas de senha do [registro de bugs](../../../../docs/bugs/target.md), as linhas comuns que não podem perder nome e, no último grupo, as senhas que ainda passam. `¶` é uma quebra de linha, e `§` vale por `PRIVATE KEY`, para a busca de segredos não tomar uma chave inventada por uma de verdade |
| `lines-expected.txt` | Cada caso com o que se lê dele, num arquivo passado direto e numa pasta |
| `tools/` | A saída inteira de cada ferramenta, com a versão dela no nome, e o `robots.txt` e o `sitemap.xml` da loja |
| `tools-expected.txt` | O que se lê de cada saída |

## Quando a leitura muda

O teste mostra cada caso como era e como ficou, grava o resultado novo e diz por cima de que arquivo copiá-lo. Antes de
copiar, leia os casos: um nome ou um aviso que sumiu pode ser o defeito, e não o conserto. O que se copia aparece no
diff do pull request.

Um conserto acrescenta a linha dele a `lines.txt`, no grupo do assunto. Outro teste de `tests/reading.rs` falha se um
nome ou um parâmetro com um pedaço de senha sai de um caso fora do grupo `Limites conhecidos`, que é sempre o último. As
senhas inventadas são sempre as mesmas, e os pedaços delas estão em `PIECES_OF_A_SECRET`, em `reading.rs`.

## Gravar a saída de uma ferramenta

As saídas de `tools/`, menos os logs do nginx e do Apache, foram gravadas em 30/12/2026, num Ubuntu 26.04, contra uma loja inventada na própria máquina, com
`robots.txt`, `sitemap.xml`, formulários, uma API, um link com login, uma senha na query e um CPF no caminho. O servidor
não está no repositório: qualquer um serve, se só tiver dados inventados.

- **Rode sem rede.** `unshare -rmn` abre um terminal em que só existe a própria máquina, depois de `ip link set lo up`. Um
  arquivo montado por cima de `/etc/hosts` faz `loja.exemplo` apontar para ela.
- **Grave o que a ferramenta escreveu,** sem acertar nada à mão, e confira que não há o nome da sua máquina, do seu
  usuário nem de uma pasta sua. O Git guarda estes arquivos byte a byte.
- **Uma versão nova** troca o arquivo, com o número novo no nome, e o resultado dele.

`palavras.txt` tem 18 nomes desta loja, `urls.txt`, seis endereços dela, `usuarios.txt` e `senhas.txt`, três linhas
cada, e `hashes.txt`, dois hashes md5crypt. A pasta `projeto` tem `config/.env.producao` e `src/rotas.js`, e a `recon`,
`vazamento.txt` e `notas.txt`: o `grep-*-n` mostra quase todas as linhas deles. `SITE` é `http://loja.exemplo`.

| Saída | Comando |
| --- | --- |
| `apache-*` | O `access.log` no formato `combined`, com os mesmos oito pedidos do nginx, e o `-colunas`, com `LogFormat "%h\|%m\|%U\|%>s"` |
| `burp-*` | Não saiu do programa: foi escrito por um script, na forma do "Save items", com o mesmo histórico sem e com o base64 |
| `curl-*-i`, `robots` e `sitemap-xml` | `curl -si SITE/pedidos`, `curl -s SITE/robots.txt` e `curl -s SITE/sitemap.xml` |
| `curl-*-v` | `curl -sv -d 'usuario=maria&senha=Abc123' SITE/conta/entrar`, com os dois canais |
| `feroxbuster-*` | `feroxbuster -u SITE -w palavras.txt --no-state -o ARQUIVO`, e com `--json` |
| `ffuf-*` | `ffuf -w palavras.txt -u SITE/FUZZ`, com `-v` e com `-o ARQUIVO -of csv`, `json` e `md` |
| `ffuf-*-senhas` | `ffuf -w usuarios.txt:USUARIO -w senhas.txt:SENHA -u SITE/conta/entrar -d 'usuario=USUARIO&senha=SENHA' -mc 302`, com o `Content-Type` de formulário e os mesmos formatos |
| `gobuster-*` | `gobuster dir -u SITE -w palavras.txt --np`, e com `-e -o ARQUIVO` |
| `grep-*` | `grep -rE 'http\|/\|senha' projeto recon`, com `-n` e com `-n --color=always`. O de contexto é `grep -rnE -C1 'senha\|PASSWORD\|vaza' projeto recon` |
| `httpx-*` | `httpx -l urls.txt -sc -cl -title -location -server -o ARQUIVO`, e com `-json` e `-csv` |
| `hydra-*` | `hydra -I -L usuarios.txt -P senhas.txt loja.exemplo http-post-form '/conta/entrar:usuario=^USER^&senha=^PASS^:F=inválidos'`, na tela e com `-o`, e `http-get /basico` com `-V` e com `-b json` |
| `john-*` | `john --wordlist=senhas.txt hashes.txt`, `john --show hashes.txt` e o `john.pot` |
| `katana-*` | `katana -u SITE -d 4 -jc -kf all -o ARQUIVO`, com `-jsonl -omit-raw -omit-body` e, com `-d 2 -fx` no lugar de `-d 4 -jc`, só com `-jsonl` |
| `nginx-*` | O `access.log` no formato `combined`, com oito pedidos que têm um acento na rota, na senha, na query ou no Referer, em UTF-8, em Latin-1 e codificado, e o `-colunas`, com `log_format c '$remote_addr\|$request_method\|$uri\|$status'` |
| `nikto-*` | `nikto -h SITE -maxtime 40s -nointeractive`, na tela e com `-Format csv` e `-Format xml` |
| `nmap-*` | `nmap -sT -Pn -p80 --script http-enum,http-robots.txt,http-title,http-sitemap-generator loja.exemplo`, com `-oN` e `-oX`. O de senhas usa `http-form-brute`, com os `--script-args` que estão na primeira linha dele |
| `postman-*` | Não saiu do programa: foi escrita à mão no formato 2.1 de uma coleção, com `{{baseUrl}}`, `http://{{host}}:{{port}}`, `:idPedido`, um formulário e um JSON |
| `python-*` | Um script de quatro `GET` com o `urllib3` e o `logging` em `DEBUG`, e o que `python3 -m http.server` escreve ao receber outros quatro |
| `ripgrep-*` | `rg --hidden --vimgrep 'http\|/\|senha' projeto recon`, e com `--json` |

O Burp e o `gau` não foram rodados: um é um programa com tela, e o outro só consulta arquivos da internet. As linhas
deles, em `lines.txt`, e o XML do Burp foram escritos a partir do formato conhecido. As de log do `nginx` e do Apache em
`lines.txt` também foram escritas à mão. Os quatro logs de `tools/` saíram dos dois programas, em 01/01/2027, em
contêineres sem rede. O `Server: nginx` das outras saídas é só o que a loja inventada responde.
