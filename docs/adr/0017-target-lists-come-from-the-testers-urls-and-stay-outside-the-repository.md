# ADR-0017: A lista do alvo sai das URLs de quem testa e fica fora do repositório

## Status

Aceito (2026-12-26). Emendado (2026-12-26): o `collect` e a pasta `config/`, citados no texto, saíram do `wlbr`
([ADR-0018](0018-wlbr-does-not-collect-sites.md)), e com eles a consequência que tratava do `collect`. Emendado
(2026-12-27): um número só passa dentro de um nome com letras, e o comando passa a apontar uma senha num parâmetro.
Emendado (2026-12-27): ele lê também vários arquivos e uma pasta, e o `--host` escolhe de que sites saem os nomes.
Emendado (2026-12-27): uma credencial no formato `endereço:usuário:senha` ou `usuário:senha:https://` e a senha de uma
linha de configuração também são apontadas e ficam fora da lista. Emendado (2026-12-28): também são apontados um CPF ou
CNPJ sozinho na linha e a senha num campo colado a uma URL que vem depois de um `=`. Emendado (2026-12-28): depois da
leitura, uma trava tira da lista o nome que vem de um trecho com cara de segredo, mesmo que isso custe um nome bom, e a
linha é apontada. Emendado (2026-12-28): as linhas de uma chave ou de um certificado, entre `-----BEGIN` e `-----END`,
não dão nome, e a linha em que começa uma chave privada é apontada. Emendado (2026-12-28): isso vale também para a chave
do PuTTY, para uma chave sem o começo, em que a linha do `-----END` é apontada, e para uma linha só de base64 com 60
sinais ou mais, em qualquer arquivo. Emendado (2026-12-29): uma regra diz quando uma senha que ainda passa vira issue e
quando é um limite. Emendado (2026-12-30): os limites e os casos conhecidos saíram do `README.md` para [a lista do
alvo](../guide/target-list.md). Emendado (2026-12-30): a senha numa linha que tanto pode ser um login como um caminho é
um limite. Emendado (2026-12-31): o `@` da densidade de uma imagem, como em `logo@2x.png`, e o de `swiper@latest` não
contam como e-mail nem como conta: nenhum domínio público acaba em `.png`, e `@latest` é quase sempre a versão de um
pacote. O preço é não apontar `ana@latest`, se uma rede interna tiver um servidor com esse nome. O de outra versão, como
`vue@next` e `loja@main`, continua contando, porque `next` e `main` são nomes mais prováveis de um servidor. Emendado
(2026-12-31): o código que um anúncio põe na URL, como o valor de `gclid` e o de `fbclid`, não conta como token nem como
telefone. O preço é não apontar um token ou um telefone que alguém ponha num desses parâmetros. Emendado (2026-12-31): o
relato tem um aviso para cada tipo de dado, e uma linha com mais de um aparece só no mais grave. Ele diz também quantos
caminhos entre aspas não deram nome, sem mostrá-los, e, sem o `--host`, de que sites vieram os nomes. O nome de um site
só aparece se foi escrito como numa URL, numa linha sem aviso e sem `@`, e se não tem cara de dado pessoal ou de token:
os outros são só contados. A decisão é a mesma. Emendado (2026-12-31): a senha colada a uma requisição por um sinal que
não separa colunas, como em `[senha=Abc123][POST /entrar]`, também é apontada, e a rota entra na lista. O mesmo vale
para a colada à coluna do método, quando o caminho está na coluna seguinte, como em
`10.0.0.5|senha=Abc123|POST|/entrar`. Emendado (2026-12-31): do XML do Burp são lidas a requisição e a resposta, com ou
sem o base64, porque quem salva o histórico não escolhe a forma pensando na lista. O preço é que, sem o `--host`, entram
também nomes de sites de terceiros que a página cita. Fica de fora só o que não é texto, como uma imagem. O base64 é
decodificado por um código do próprio `wlbr`, para o programa publicado não ganhar uma dependência por 30 linhas.
Emendado (2026-12-31): o ganho sobre a lista geral foi medido em três sistemas abertos, com o mesmo número de linhas
para as duas ([os números](../guide/target-list-measurements.md#quanto-ela-acha)). A do alvo achou mais com clareza só
no SAPL. No MapOS foi quase o mesmo, e no i-Educar, menos. O ensaio pedia a revisão se ela não achasse mais em pelo
menos dois dos três, e por isso o caso foi revisto. A decisão fica, porque a lista do alvo se soma à geral, e não a
substitui: no SAPL, ela achou 29 rotas novas que as 875 linhas da `-top1k` sem as ações não acham. No i-Educar foi 1,
com 500 linhas, e no MapOS, nenhuma, com 34. Emendado (2027-01-01): a tabela ganha três linhas para formas que a página
já dava como limite. A senha numa forma que nenhuma ferramenta conhecida escreve, nem uma pessoa numa anotação, é um
limite, qualquer que seja a proporção: consertar cada forma que alguém consiga inventar custaria nomes bons e código,
por linhas que um teste não traz. O preço é que a linha depende do que se conhece. São um limite também as formas de
coluna e de formulário, citadas na tabela, em que o pedaço que passa pode ser outra rota ou outro parâmetro, com até 3
senhas em cada 100, e o pedaço de uma chave privada cortada, ordenada, sem marcas ou gravada num log em que o começo de
cada linha muda. Emendado (2027-01-02): a página da lista do alvo foi dividida em três, e a decisão é a mesma. Os casos
conhecidos e as proporções estão em [o que foi medido na lista do alvo](../guide/target-list-measurements.md), e os
formatos e os avisos, em [o que o `wlbr` lê e aponta](../guide/target-list-reference.md).

## Contexto

As listas prontas servem para qualquer sistema. Num teste autorizado, o vocabulário do próprio alvo costuma valer mais, e
quem testa já tem URLs dele: do proxy, de um crawler ou de um arquivo público.

O `wlbr collect` não serve para isso. Ele só aceita `.br`, só consulta o Wayback Machine e descarta a URL inteira quando
ela tem dado pessoal. E grava em `data/`, de onde saem as listas públicas: o corte de três domínios seguraria um nome de
um cliente só, mas os nomes dele ficariam na pasta do repositório público.

Foram descartados dois caminhos:

- **Abrir o `collect` a qualquer domínio.** Os termos do Internet Archive limitam o uso a estudo e pesquisa
  ([aspectos legais](../legal.md)), o que é duvidoso num teste pago.
- **Uma opção que desliga o filtro.** Gravaria dado pessoal e deixaria nomes do cliente ao lado das listas públicas.

## Decisão

- **`wlbr target` lê URLs de arquivos, de uma pasta ou da entrada padrão** e não usa a rede. De onde elas vêm é escolha
  de quem testa.
- **O filtro age em cada nome, e não na URL inteira.** Um CPF, um e-mail, um token longo ou um número de identificação
  sai, e os nomes em volta ficam. Um valor assim nunca seria uma palavra útil. O nome que vem de um trecho com cara de
  senha, de chave ou de credencial também sai, porque o `ffuf` o pediria ao alvo: entre perder um nome e mandar uma
  senha, perde-se o nome. O comando diz em que linhas havia dado pessoal, senha ou algo com cara de credencial, sem
  mostrá-los e sem gravá-los em outro arquivo. O `--host` tira os nomes de outros sites, e não esse aviso: uma senha do
  alvo na URL de um terceiro também é um achado.
- **Uma senha que ainda vai para a lista, inteira ou em pedaço, vira issue ou limite pela tabela abaixo,** e não caso a
  caso: primeiro pela forma da linha, e depois pela proporção medida.
- **Nada do alvo fica dentro deste repositório,** nem numa cópia dele: o comando recusa gravar a lista ali e ler dali o
  que o `--urls` aponta. Se a pasta apontada tem uma cópia do repositório no meio, ele pula a cópia e diz. Ele também
  nunca substitui um arquivo.
- **Nada do alvo volta para as listas públicas.** O
  [ADR-0012](0012-client-and-real-test-data-never-enter-the-repository.md) continua valendo inteiro.
- As regras de corte ficam no código, e não em `config/`, para o binário funcionar sozinho, fora do repositório.

### Quando uma senha que ainda passa vira issue

Monte 4.000 linhas com a mesma forma, cada uma com uma senha inventada, e leia uma por vez, de dois jeitos: num arquivo
passado direto e num arquivo dentro de uma pasta. Conte em quantas entra na lista um nome com três caracteres seguidos
iguais aos da senha. Não conte o nome que a mesma linha já dá sem a senha, como o `entrar` do endereço. Vale o pior dos
dois jeitos.

Metade das senhas é uma palavra com um número, como `Flamengo2024` e `Senha@123`. A outra é sorteada, com 8 a 16 letras
e números, e um de cada cinco trocado por um destes sinais: ``!@#$%&*()-_=+[]{};:,.<>/?|``. O que também muda de uma
linha para outra, como um hash, é sorteado junto. Para uma chave privada, sorteie as linhas dela.

A tabela é lida de cima para baixo, e vale a primeira linha que serve:

| A linha | Vira issue |
| --- | --- |
| A senha não vai para a lista, e só falta o aviso | Não |
| Sem o arquivo e o número da linha que o `grep` põe, só sobra uma palavra, como numa wordlist, ou um número e uma palavra | Não: tirá-la tiraria nomes bons |
| Tanto pode ser um login como um caminho ou uma conta do Windows: `maria/Abc123` e `rest/MATA410`, `rui.luz/Abc123` e `loja.app/V2x`, `maria.silva\Abc123` e `loja.local\joao2` | Não: tirá-la tiraria nomes bons |
| É uma destas, também com `\|` ou `,` no lugar do `;`, e passa o pedaço da senha depois de uma `/`, de um `?` ou de um `&`, que pode ser outra rota ou outro parâmetro: `https://loja.exemplo/entrar;1234;Abc/xyz`, `https://loja.exemplo/entrar;loja/maria;Abc/xyz`, `https://loja.exemplo/entrar;Abc/xyz;maria`, `https://loja.exemplo/entrar;sair\|maria\|Abc/xyz`, `maria;loja.exemplo/entrar;Abc/xyz`, `maria;loja.exemplo/entrar;jsessionid=A1B2C3;Abc/xyz`, `intranet/entrar,maria,Abc/xyz`, `maria:https://loja.exemplo/entrar;12:Abc/xyz` e, também numa URL, `usuario=ana&senha=Abc&Xyz12` | Não, até 3 em cada 100: tirá-lo tiraria nomes bons |
| É o pedaço de uma chave privada cortada, ordenada, sem marcas ou gravada num log em que o começo de cada linha muda | Não: o pedaço tem a forma de um caminho |
| Uma ferramenta ou um arquivo comum a escreve, como um `.env`, a saída do `hydra`, um CSV de senhas ou uma lista vazada na ordem `endereço:usuário:senha` | Se passa 1 em cada 100, ou mais |
| Nenhuma ferramenta conhecida a escreve, nem uma pessoa numa anotação, como `https://loja.exemplo/entrar?sair:maria&Flamengo2024`, `https://loja.exemplo/entrar?sair:maria:Flamengo2024:status=200` e `https://loja.exemplo/entrar?sair%3AAbc123` | Não |
| Tem outra forma, como a de uma ferramenta pouco usada ou a de uma anotação | Se passa 1 em cada 10, ou mais |

Na dúvida entre "nenhuma ferramenta conhecida a escreve" e "tem outra forma", vale a segunda.

O que não vira issue é um limite, e fica escrito em [o que foi medido na lista do
alvo](../guide/target-list-measurements.md), com a proporção medida. Nada confere esta conta, e o script que a fez
não está no repositório.

## Consequências

- Quem testa precisa de outra ferramenta para obter as URLs.
- A lista tem nomes do alvo e tem de ser guardada com os dados do teste. O comando não a protege depois de gravada.
- O filtro é uma heurística. Passam o nome de uma pessoa num caminho, um nome com um número de até três dígitos ou com
  cara de ano e alguns tokens com menos de 32 caracteres seguidos. Uma senha só é apontada antes do `@`, depois do
  endereço e do usuário, como em `endereço:usuário:senha`, antes de uma URL, como em `usuário:senha:https://`, ou num
  parâmetro, num campo colado a uma URL que vem depois de um `=`, num campo colado a uma requisição por um sinal que não
  separa colunas ou à coluna do método, num campo de um `multipart/form-data` ou numa linha `NOME=valor` com `senha`,
  `password`, `passwd` ou `pwd` no nome, ou com `pass` como palavra inteira. O que só tem a forma de uma credencial,
  como `endereço;usuário;senha`, sai num aviso próprio, e só quando dava um nome. Em alguns formatos, um pedaço de senha
  ainda passa, quase sempre sem aviso: os casos conhecidos estão em [o que foi medido na lista do
  alvo](../guide/target-list-measurements.md#as-senhas-que-ainda-podem-ir-para-a-lista).
- A trava do repositório procura o arquivo `crates/wlbr/Cargo.toml` nas pastas acima. Um teste a confere contra este
  repositório, para ela não morrer se a pasta mudar de nome.

## Rever quando

Outra medição, com três sistemas ou mais, não achar nenhum em que a lista do alvo dê rotas novas que a geral não dá, ou
quem testa precisar de uma fonte de URLs dentro do próprio `wlbr`.
