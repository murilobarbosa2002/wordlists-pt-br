# Aspectos legais e éticos

Este documento descreve como as listas são construídas e o que o projeto não faz. Não é aconselhamento jurídico.

A data em que cada fonte foi lida está em [fontes](sources.md).

## Como as listas são feitas

O vocabulário das listas gerais e as listas de `lists/frameworks/` são escritos à mão, sem coleta de sites. As variações das listas gerais, como plural e hífen, são geradas pelo `wlbr-lists generate`. Os termos vêm de documentação oficial, código público e conhecimento geral ([ADR-0018](adr/0018-wlbr-does-not-collect-sites.md)). O `wlbr` não usa a rede. As páginas consultadas estão em [`sources.md`](sources.md) e em [`framework-sources.md`](framework-sources.md).

## A lista do alvo de um teste

O `wlbr target` não consulta nenhum serviço: ele lê as URLs que quem testa já tem e grava a lista na máquina dessa pessoa ([ADR-0017](adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)). A autorização para o teste, a origem das URLs e a guarda da lista são de quem o roda. Se as URLs vieram do Wayback Machine por outra ferramenta, os termos dele, resumidos abaixo, valem para esse uso.

## Dados pessoais

- O `wlbr-lists verify` recusa uma lista com cara de CPF ou de CNPJ (com dígito verificador válido, e o CNPJ também com letras), e-mail, telefone ou token longo, e roda no CI. O `wlbr-lists combine` tira das listas de terceiros o que tem essa cara.
- O `wlbr target` tira esses dados da lista do alvo e aponta as primeiras linhas de cada arquivo de URLs em que eles estavam. Os arquivos de URLs continuam com eles, e a guarda é de quem testa.
- Dados vazados (senhas, e-mails, listas de usuários) nunca são usados.

## LGPD (Lei 13.709/2018)

Fonte: a [versão compilada do Planalto](https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/L13709compilado.htm) e o [texto atualizado da Câmara](https://www2.camara.leg.br/legin/fed/lei/2018/lei-13709-14-agosto-2018-787077-normaatualizada-pl.html), lidos em 2026-12-27. Os dois dizem o mesmo nos trechos abaixo. A lei mais recente que eles citam, a 15.352/2026, não mexeu neles. As conclusões são do projeto, não de um parecer jurídico.

- **Dado pessoal** é a informação relacionada a pessoa natural identificada ou identificável (art. 5º, I). **Dado anonimizado** é o relativo a titular que não pode ser identificado com meios técnicos razoáveis disponíveis no momento do tratamento (art. 5º, III e XI).
- O art. 12 diz que dado anonimizado não é considerado dado pessoal para os fins da lei, salvo se a anonimização for revertida só com meios próprios ou puder ser revertida com esforços razoáveis. O §1º manda avaliar a razoabilidade por fatores objetivos, como custo e tempo.
- O art. 7º lista as hipóteses em que o tratamento é permitido. Três parágrafos importam aqui. O §3º exige considerar a finalidade, a boa-fé e o interesse público que justificaram a disponibilização de dados de acesso público. O §4º dispensa o consentimento para dados manifestamente tornados públicos pelo titular, resguardados os direitos e os princípios da lei. O §7º, incluído em 2019, aceita outra finalidade para os dados dos §§3º e 4º, com propósitos legítimos e específicos, se forem preservados os direitos do titular e os fundamentos e princípios da lei.
- O art. 48 manda o controlador comunicar à autoridade nacional e ao titular um incidente de segurança que possa trazer risco ou dano relevante a ele, num prazo razoável, definido pela autoridade. A [ANPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis) dá três dias úteis, pela Resolução CD/ANPD nº 15/2024, salvo prazo de lei específica, e só exige o aviso quando o incidente foi confirmado, envolve dado pessoal sujeito à lei e pode causar esse risco ou dano. O texto da resolução não foi lido.

Consequências para o projeto:

1. Nas listas deste projeto (`vocabulary/sectors/`, `vocabulary/seeds/`, `lists/content/`, `lists/parameters/` e `lists/frameworks/`), o que se publica é vocabulário (segmentos de caminho, nomes de parâmetro e caminhos completos de produtos) e não deveria permitir identificar uma pessoa. O filtro automático não reconhece o nome de alguém num caminho, então quem confere isso é a revisão. Os termos de `vocabulary/sectors/` e `vocabulary/seeds/` são vocabulário geral e nomes públicos de caminho e de parâmetro de produtos, e os de `lists/frameworks/` são caminhos completos de produtos, às vezes com um valor fixo do próprio produto, como `?servico=sei`.
2. Quem usa o `wlbr target` trata as URLs do teste na própria máquina, e responde por elas. O comando tira da lista o que reconhece como dado pessoal, mas não reconhece o nome de uma pessoa num caminho.
3. O `raft`, em `third-party/`, traz alguns nomes de pessoas que já estavam na publicação original, e a lista combinada os herda. Um pedido de retirada segue o [`SECURITY.md`](../SECURITY.md#dado-pessoal-nas-listas).
4. O projeto não concluiu se quem o mantém é o controlador de um dado que apareça numa lista, nem quando isso é um incidente do art. 48. O que fazer está em [privacidade](contributing/privacy.md#avisar-a-pessoa-a-autoridade-ou-o-cliente).

Nenhum advogado foi consultado sobre as listas.

## Termos de uso de arquivos públicos de URLs

O projeto não usa esses serviços. Os resumos ficam para quem obtém URLs neles, por outra ferramenta, e as passa ao `wlbr target`.

### Common Crawl

Fonte: <https://commoncrawl.org/terms-of-use>, última atualização indicada na página: 7 de março de 2024. Lida em 2026-12-23.

- O uso do conteúdo rastreado deve cumprir as leis aplicáveis, e o conteúdo pode estar sujeito aos termos dos donos dos sites de origem (seção 2).
- São proibidos, entre outros, invadir a privacidade de outras pessoas (2, b) e coletar informação pessoal identificável para uso separado do conteúdo rastreado (2, l).
- O Common Crawl recomenda consultar um advogado antes de usar o conteúdo, inclusive para fins comerciais (seção 3), e exige respeitar os direitos autorais de terceiros.

### Internet Archive (Wayback Machine)

Fonte: <https://archive.org/about/terms>, página "Terms of Use, Privacy Policy, and Copyright Policy", lida em um navegador em 2026-12-23. Os termos são datados de 31 de dezembro de 2014 e a política de privacidade, de 10 de março de 2001. Resumo, em paráfrase:

- O acesso às coleções é gratuito e concedido "for scholarship and research purposes only" (para estudo e pesquisa).
- O usuário concorda em não interferir no trabalho de outros usuários nem nos servidores ou recursos do Archive.
- O uso do conteúdo é por conta e risco do usuário, que deve cumprir as leis aplicáveis, inclusive de propriedade intelectual.
- O usuário concorda, entre outros pontos, em não violar a privacidade de ninguém (a) e **em não coletar nem armazenar dados pessoais sobre qualquer pessoa (d)**.
- Autores e editores podem pedir a exclusão de seus documentos das coleções, inclusive por exclusão de robôs.
- O Archive pode encerrar o acordo a qualquer momento e alterar os termos, e o uso continuado vale como aceitação.
- A política de privacidade avisa que as coleções podem conter informação pessoal identificável e que avanços em mineração de dados podem facilitar a descoberta de mais.

Os termos não dizem o que conta como pesquisa, então o uso num teste contratado é um risco de quem o faz.

## Licenças das fontes

Cada repositório de código aberto usado como referência e sua licença ficam em [`sources.md`](sources.md). Só nomes são extraídos, nunca trechos de código. Projetos públicos usados em conjunto para medir, ordenar e apontar palavras genéricas e nomes públicos de caminho e de parâmetro são descritos em conjunto, sem verificação de licença um a um. As fontes de `lists/frameworks/` ficam em [`framework-sources.md`](framework-sources.md), também sem essa verificação.

## Listas de terceiros

O repositório distribui duas listas que não são dele, em `third-party/`, e uma lista combinada, em `lists/combined/`.

- **`raft-medium-directories.txt`** vem do projeto RAFT, que declara a GPL-3.0 ou posterior. O SecLists a redistribui como MIT, mas não foi encontrada uma autorização dos autores para isso, então o projeto segue a licença de origem.
- **`common_pt-br.txt`** vem do SecLists, sob MIT. A `common.txt` que ela traduz é muito parecida com a do DIRB, cujo pacote o [Debian declara](https://metadata.ftp-master.debian.org/changelogs//main/d/dirb/unstable_copyright) como GPL-2.0 ou posterior, sem citar as listas à parte. Por isso a origem exata fica em aberto, e a lista só é usada separada ou dentro da combinada, que é GPL-3.0 ou posterior.
- **A lista combinada** é uma obra derivada do `raft` e sai inteira sob a GPL-3.0 ou posterior. Material sob MIT pode entrar nela; o contrário não vale, e por isso nenhuma linha dela volta para as listas MIT.
- Guardar uma lista GPL-3.0 ao lado de arquivos MIT não muda a licença deles (GPL-3.0, seção 5, sobre obras agregadas). O programa lê as listas como arquivos externos e nunca as embute no binário.
- As listas de terceiros não foram revisadas termo a termo, e trazem nomes próprios que já estavam na publicação original. A combinada herda esses nomes: o filtro de dado pessoal só tira dela os termos com cara de CPF, CNPJ, e-mail, telefone ou token longo.

Continuam em aberto: se uma lista de nomes de diretório tem proteção de direito autoral, e a origem exata da `common_pt-br.txt`. Esta é uma leitura das licenças, não um parecer jurídico.

## Código de terceiros no programa

O `wlbr` publicado leva dentro código de bibliotecas sob licenças permissivas (MIT, Apache-2.0, Unicode-3.0 e Zlib, as que o `deny.toml` aceita), a biblioteca padrão do Rust e, no Linux, a biblioteca de C musl. Com a biblioteca padrão vêm duas partes que o aviso geral do Rust não cita: o `compiler-builtins` e, no Linux, a `libunwind`, do LLVM. No Windows, ele leva partes do MinGW-w64 e do GCC. As licenças permissivas, a da musl, as do MinGW-w64 e as dessas duas partes pedem que o aviso acompanhe a cópia: os textos vão na pasta `licenses/` de cada pacote, e a publicação para se faltar um dos que o `package.py` conhece. Na `libunwind` e no `compiler-builtins`, quem pede é a licença do código mais antigo, NCSA ou MIT. O mais novo é Apache-2.0 com a exceção do LLVM, que dispensa o aviso num programa compilado. O projeto não separou um do outro, e por isso vai o texto inteiro. **Até a `0.1.0-rc.4`, os pacotes não traziam os textos dessas duas partes.** Por isso as releases da `0.1.0-rc.1` à `0.1.0-rc.4` foram apagadas em 2027-01-01, e as tags e o código ficam. Quem redistribui um desses pacotes precisa juntar os textos, ou trocá-lo por uma versão mais nova. A parte do GCC é GPL-3.0 com uma [exceção](https://www.gnu.org/licenses/gcc-exception-3.1.html) que permite distribuir o programa sob outra licença, se todo o código dele foi compilado com o GCC, sozinho ou com programas compatíveis com a GPL, ou sem nada baseado no GCC. É o caso do `wlbr`: o `rustc` compila o código Rust com o LLVM, e as partes do MinGW-w64 e do GCC vêm do [`mingw-builds`](https://github.com/niXman/mingw-builds), que o runner do GitHub instala e que as compila com o GCC. Os dois textos também vão na pasta.

**Desde a `0.1.0-rc.1`, o pacote de Windows não leva a biblioteca de C da Microsoft.** A `0.1.0-rc.0` a levava. A release dela foi apagada em 2026-12-27, e a tag e o código ficam. Os [termos do Visual Studio 2026 Enterprise e Professional](https://visualstudio.microsoft.com/vs2026-ga-pro-enterprise/), a versão que o GitHub usa, permitem distribuir o que está numa lista, e exigem que quem distribui e quem recebe aceitem termos que protejam esse código tanto quanto o contrato da Microsoft. A [lista](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution) não cita a biblioteca embutida num programa, que era o caso do `wlbr`. Sem achar ali uma autorização clara, o projeto passou a usar o MinGW-w64, num alvo que o Rust descreve como [livre das implicações de licença](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html) do compilador da Microsoft. Os pacotes `windows-sys` e `windows-link`, também da Microsoft, continuam no programa: são MIT ou Apache-2.0. Esta é uma leitura das licenças, não um parecer jurídico.

## Uso permitido

Testes de segurança em sistemas próprios ou com autorização por escrito. Veja o aviso no [README](../README.md).

O artigo 154-A do Código Penal, na redação da Lei 14.155/2021, pune com reclusão de 1 a 4 anos e multa quem invade um dispositivo informático de uso alheio para obter, adulterar ou destruir dados sem autorização de quem o usa, ou para instalar uma vulnerabilidade e obter vantagem ilícita. O texto foi lido no [Código Penal atualizado da Câmara](https://www2.camara.leg.br/legin/fed/declei/1940-1949/decreto-lei-2848-7-dezembro-1940-412868-normaatualizada-pe.html) em 2026-12-27. Este resumo não é um parecer jurídico.
