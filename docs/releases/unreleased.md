# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `wlbr target` lê o acento que o nginx e o Apache escrevem no log como `\xC3\xA7`. Antes, ele cortava o
  nome, a senha e o CPF depois dele não eram apontados, e um pedaço de senha podia ir para a lista. A documentação diz
  que listas não foram medidas num sistema instalado, que o Burp, o `gau` e o Postman não foram rodados nos testes e
  quanto passa de uma chave privada cortada. A regra que separa um defeito de um limite ganha três linhas.

## Corrigido

### O acento no log do nginx e do Apache escondia a senha da linha

Os dois escrevem um byte fora do ASCII como `\xC3`: `/serviços/lista` sai como `/servi\xC3\xA7os/lista`. O `wlbr target`
tomava a barra invertida pelo fim do endereço. A lista ficava com `servi`, a senha e o CPF que vinham depois não eram
apontados, e de `/login/maria.silva:cora\xC3\xA7ao2024` ia `maria.silva:cora`, um pedaço da senha, sem aviso.

**Por quê.** Quem lê um log para achar senhas confia no aviso. Num log que grava o caminho já decodificado, como o
`$uri` do nginx e o `%U` do Apache, todo acento sai assim, também o de um navegador.

**Como funciona.** Os bytes viram a letra antes da leitura, e a linha é lida como se a letra estivesse ali. Os que
formam uma letra em UTF-8 são desfeitos em qualquer lugar. Um byte sozinho, como o `\xE7` de um site antigo, só é
desfeito na requisição, que é o caminho depois de um método, como em `GET /caminho`. Em outro lugar ele fica como está,
porque pode ser o começo de um usuário do Windows, como em `LOJA\xe7ana`.

**Onde está.** `with_the_letters_of_a_log`, em `crates/wlbr/src/target/bytes_in_a_log.rs`, chamada por `count_names`, em
`target.rs`. A regra que já existia para as linhas do `nmap` continua, para o que a nova deixa.

**Limites.** A linha agora é lida até o fim, e valem os limites que a mesma linha com a letra já tinha:

- num login com uma `/`, que pode ser um caminho, a senha passa a ir para a lista também quando o acento vem antes dela:
  de `/login/jo\xC3\xA3o/Abc123`, entrava `jo`, e agora entram `joão` e `Abc123`, sem aviso. Com 4.000 senhas
  inventadas, três vezes, passam de 46 a 47 de cada 100, e antes nenhuma. Num login com `:`, menos de 1, a não ser a
  senha só de letras, como `flamengo`, que passa sempre;
- a senha que não dava um nome fica sem aviso, e por isso alguns somem, como o de
  `/login/maria.silva:Abc1\xC3\xA7ao2024`. Ela não vai para a lista. Some também o nome com um sinal que não é letra,
  como uma aspa curva no fim, que antes era cortado nele.

Numa requisição anotada à mão com uma barra só, o usuário do Windows que começa por `x` e dois algarismos é lido como um
acento: de `GET /usuarios/LOJA\xfelipe/Abc123`, `Abc123` passa a ir para a lista. O nginx e o Apache escrevem essa barra
de outro jeito.

Dois limites não mudam:

- fora da requisição, como na página de origem de um log, e depois de um `;`, de uma `,` ou de um `|` numa requisição
  sem o `HTTP/1.1` no fim, `\xE7` ainda corta o endereço: a senha que vem depois não é apontada, e de
  `/login/maria.silva:flamengo\xe7x9` entra `maria.silva:flamengo`;
- a aspa e a barra de uma senha, que o nginx escreve como `\x22` e `\x5C`, e o Apache, como `\"` e `\\`, ainda cortam o
  nome: de `/login/maria.silva:flamengo\x22x9`, entra `maria.silva:flamengo`. Das senhas com um desses dois sinais,
  passa um pedaço em cerca de 22 de cada 100.

**Testes.** Unitários em `bytes_in_a_log.rs` e `target.rs`, 29 linhas novas em `tests/reading` e quatro logs gravados
pelo nginx 1.28.3 e pelo Apache 2.4.72, com pedidos inventados: até aqui, as linhas de log deles tinham sido escritas à
mão. Em 300 mil leituras de linhas sorteadas, nenhuma conta do Windows fora de uma requisição mudou, e só se perdeu o
aviso que a linha com a letra também não tem. Em 1,1 milhão de linhas de código público, 14 leituras mudam, todas de um
texto binário escrito em bytes. Uma cópia do código perdeu uma condição por vez, 35 ao todo, e um teste falhou em cada
uma.

**Para quem usa:** num log do nginx ou do Apache com um acento escrito como `\xC3\xA7`, o nome sai inteiro, e a senha e
o CPF que vêm depois dele são apontados. Antes, o nome era cortado, o aviso faltava e um pedaço da senha podia ir para a
lista. Se você montou uma lista do alvo com um log assim, refaça-a e confira os avisos.

## Documentação

### As páginas dizem o que não foi medido e quanto de uma chave cortada passa

O `README.md` dizia que as listas rodaram em três sistemas instalados, sem dizer quais ficaram de fora nem que o SAPL e
o i-Educar serviram de referência para o vocabulário. Dizia também que o `wlbr` não lê a tela do `ffuf`, e ele lê a do
`-v`, e punha as ações depois dos nomes comuns, quando as mais usadas, como `logout`, estão entre eles. A página da
lista do alvo não dizia que o Burp, o `gau` e o Postman não foram rodados nos testes, nem quanto passa de uma chave
privada cortada.

**Por quê.** Quem lê decide por essas páginas que lista rodar e o que conferir à mão.

**Como funciona.** O
[ADR-0017](../adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md#quando-uma-senha-que-ainda-passa-vira-issue)
ganha três linhas na tabela que diz quando uma senha que ainda passa vira issue. São um limite: a senha numa forma que
nenhuma ferramenta conhecida escreve, nem uma pessoa numa anotação; o pedaço de senha depois de uma `/`, de um `?` ou de
um `&` nas formas de coluna e de formulário que a tabela cita, que pode ser outra rota ou outro parâmetro; e o pedaço de
uma chave privada cortada, ordenada, sem marcas ou gravada num log em que o começo de cada linha muda. A página da lista
do alvo já dava essas formas como limite, e a tabela mandava abrir uma issue para parte delas.

**Limites.** Nada disso foi consertado: essas senhas e esses pedaços de chave continuam indo para a lista. As senhas vão
quase sempre sem aviso, menos a de um formulário, como `usuario=ana&senha=Abc&Xyz12`, em que a linha quase sempre é
apontada. Se aparecer uma ferramenta comum que escreve uma dessas formas raras, a senha vira issue a partir de 1 em cada
100.

**Testes.** As formas foram medidas com o programa publicado da `0.1.0-rc.6`: as de coluna e de formulário, com 4.000
senhas inventadas cada uma, três vezes, e as chaves, com 300 do `openssl` de cada tipo, geradas para isso e apagadas.
