# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O `README.md` e as páginas do guia dizem que listas não foram medidas num sistema instalado, que o Burp, o
  `gau` e o Postman não foram rodados nos testes e quanto passa de uma chave privada cortada. A regra que separa um
  defeito de um limite ganha três linhas.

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
