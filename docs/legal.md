# Aspectos legais e éticos

Este documento descreve como as listas são construídas e o que o projeto não faz. Não é aconselhamento jurídico.

Última revisão das fontes: 2026-12-23.

## Coleta passiva

As listas deste projeto foram escritas sem coleta ([ADR-0016](adr/0016-lists-are-written-from-public-sources-without-collecting-sites.md)). Esta seção vale para quando ela rodar.

- As URLs vêm de arquivos públicos (hoje, só o Wayback Machine; o Common Crawl não está implementado). Nenhuma requisição é feita aos sites.
- Só segmentos de caminho e nomes de parâmetro são mantidos, e só em forma agregada, contados por frequência. Nenhuma URL completa e nenhum valor de parâmetro é publicado.

## A lista do alvo de um teste

O `wlbr target` não consulta nenhum serviço: ele lê as URLs que quem testa já tem e grava a lista na máquina dessa pessoa ([ADR-0017](adr/0017-target-lists-come-from-the-testers-urls-and-stay-outside-the-repository.md)). A autorização para o teste, a origem das URLs e a guarda da lista são de quem o roda. Se as URLs vieram do Wayback Machine por outra ferramenta, os termos dele, resumidos abaixo, valem para esse uso.

## Dados pessoais

- O filtro roda no `wlbr collect`, antes de qualquer escrita em disco. A URL inteira é descartada se o caminho ou a query tiver CPF (com dígito verificador válido), CNPJ, e-mail, telefone ou token longo. O `wlbr normalize` repete o filtro em cada termo.
- Os dados brutos ficam em `data/`, que está no `.gitignore` e é barrado por hook de pre-commit. Nunca entram no histórico do Git.
- Dados vazados (senhas, e-mails, listas de usuários) nunca são usados.

## LGPD (Lei 13.709/2018)

Fonte: texto da lei no site do Planalto, lido em 2026-12-23. Conclusões abaixo são do projeto, não de um parecer jurídico.

- **Dado pessoal** é a informação relacionada a pessoa natural identificada ou identificável (art. 5º, I). **Dado anonimizado** é o relativo a titular que não pode ser identificado com meios técnicos razoáveis disponíveis no momento do tratamento (art. 5º, III e XI).
- O art. 12 diz que dado anonimizado não é considerado dado pessoal para os fins da lei, salvo se a anonimização for revertida com meios próprios ou com esforços razoáveis. O §1º manda avaliar a razoabilidade por fatores objetivos, como custo e tempo.
- O art. 7º lista as hipóteses em que o tratamento é permitido. Duas importam aqui: o §3º exige considerar a finalidade, a boa-fé e o interesse público que justificaram a disponibilização de dados de acesso público, e o §4º dispensa o consentimento para dados manifestamente tornados públicos pelo titular, resguardados os direitos e os princípios da lei.

Consequências para o projeto:

1. Dados pessoais que apareçam por acaso em URLs são descartados na origem, não anonimizados depois. Assim a publicação não depende de a anonimização resistir ao art. 12, §1º.
2. Nas listas deste projeto (`sectors/`, `seeds/`, `content/`, `parameters/` e `frameworks/`), o que se publica é vocabulário (segmentos de caminho, nomes de parâmetro e caminhos completos de produtos) e não permite identificar uma pessoa. Um segmento coletado só entra se aparecer em pelo menos 3 domínios distintos, o que também afasta termos ligados a uma pessoa ou a um site específico. Os termos escritos à mão em `sectors/` e `seeds/` são vocabulário geral e nomes públicos de caminho e de parâmetro de produtos, e os de `frameworks/` são caminhos completos de produtos, às vezes com um valor fixo do próprio produto, como `?servico=sei`. Nenhum deles passa por esse corte.
3. Nas listas deste projeto, um termo coletado que seja nome de pessoa deve ser barrado pela stoplist. Ela ainda não tem nomes próprios, e isso precisa estar pronto antes da primeira coleta.

Pendência: o texto da lei tem versões empilhadas em alguns artigos (por exemplo o art. 4º, que não é usado aqui). Antes da `v0.1.0`, conferir a redação vigente na versão compilada (`L13709compilado.htm`) e, se houver dúvida real sobre as listas agregadas, consultar um advogado.

## Termos de uso das fontes

### Common Crawl

Fonte: <https://commoncrawl.org/terms-of-use>, última atualização indicada na página: 7 de março de 2024. Lida em 2026-12-23.

- O uso do conteúdo rastreado deve cumprir as leis aplicáveis, e o conteúdo pode estar sujeito aos termos dos donos dos sites de origem (seção 2).
- São proibidos, entre outros, invadir a privacidade de outras pessoas (2, b) e coletar informação pessoal identificável para uso separado do conteúdo rastreado (2, l).
- O Common Crawl recomenda consultar um advogado antes de usar o conteúdo, inclusive para fins comerciais (seção 3), e exige respeitar os direitos autorais de terceiros.

Compatibilidade: o projeto não guarda nem publica informação pessoal, só vocabulário agregado de caminhos e parâmetros. Isso está alinhado com 2 (b) e (l). Nomes de caminho e de parâmetro não são obras protegidas por direito autoral na forma publicada aqui, mas o risco residual é registrado neste documento.

### Internet Archive (Wayback Machine)

Fonte: <https://archive.org/about/terms>, página "Terms of Use, Privacy Policy, and Copyright Policy", lida em um navegador em 2026-12-23. Os termos são datados de 31 de dezembro de 2014 e a política de privacidade, de 10 de março de 2001. Resumo, em paráfrase:

- O acesso às coleções é gratuito e concedido "for scholarship and research purposes only" (para estudo e pesquisa).
- O usuário concorda em não interferir no trabalho de outros usuários nem nos servidores ou recursos do Archive.
- O uso do conteúdo é por conta e risco do usuário, que deve cumprir as leis aplicáveis, inclusive de propriedade intelectual.
- O usuário concorda, entre outros pontos, em não violar a privacidade de ninguém (a) e **em não coletar nem armazenar dados pessoais sobre qualquer pessoa (d)**.
- Autores e editores podem pedir a exclusão de seus documentos das coleções, inclusive por exclusão de robôs.
- O Archive pode encerrar o acordo a qualquer momento e alterar os termos, e o uso continuado vale como aceitação.
- A política de privacidade avisa que as coleções podem conter informação pessoal identificável e que avanços em mineração de dados podem facilitar a descoberta de mais.

Compatibilidade e riscos:

1. **Dados pessoais (cláusula d).** O `wlbr collect` deve filtrar antes de gravar em disco, e não depois. A URL com dado pessoal é descartada em memória, e só nomes de caminho e de parâmetro chegam a `data/`. Se o filtro rodasse depois da gravação, o projeto estaria armazenando dados pessoais, o que a cláusula proíbe.
2. **Servidores (interferência).** Paginação, pausa entre requisições, respeito a `429` e volume modesto, como abaixo.
3. **Finalidade ("scholarship and research").** Os termos limitam o acesso a estudo e pesquisa. O uso aqui é pesquisa de vocabulário agregado para segurança defensiva e testes autorizados, mas a frase não define "pesquisa", então fica como risco residual. Os termos não proíbem publicar o resultado agregado. Se houver dúvida real, escrever ao Archive (`info@archive.org`) descrevendo o projeto antes da coleta em escala.

O que foi lido da documentação da API CDX (README em `internetarchive/wayback`, lido em 2026-12-23):

- Para consultas grandes, a documentação recomenda usar a paginação (`page` ou `resumeKey`) em vez de `offset`.
- O servidor limita o tamanho de cada resposta. A documentação não cita limite de requisições por tempo.
- O README se descreve como beta e tem histórico de 2013, então pode estar desatualizado.

Por isso o `wlbr collect` deve usar paginação, esperar entre requisições e respeitar qualquer limite que apareça em resposta (como erro 429), mesmo sem limite documentado.

## Licenças das fontes

Cada repositório de código aberto usado como referência e sua licença ficam em [`sources.md`](sources.md). Só nomes são extraídos, nunca trechos de código. Projetos públicos usados em conjunto para medir, ordenar e apontar palavras genéricas e nomes públicos de caminho e de parâmetro são descritos em conjunto, sem verificação de licença um a um. As fontes de `frameworks/` ficam em [`framework-sources.md`](framework-sources.md), também sem essa verificação.

## Listas de terceiros

O repositório distribui duas listas que não são dele, em `third-party/`, e uma lista combinada, em `combined/`.

- **`raft-medium-directories.txt`** vem do projeto RAFT, que declara a GPL-3.0 ou posterior. O SecLists a redistribui como MIT, mas não foi encontrada uma autorização dos autores para isso, então o projeto segue a licença de origem.
- **`common_pt-br.txt`** vem do SecLists, sob MIT. A `common.txt` que ela traduz é muito parecida com a do DIRB, que o Debian declara como GPL-2.0 ou posterior. Por isso a origem exata fica em aberto, e a lista só é usada separada ou dentro da combinada, que é GPL-3.0 ou posterior.
- **A lista combinada** é uma obra derivada do `raft` e sai inteira sob a GPL-3.0 ou posterior. Material sob MIT pode entrar nela; o contrário não vale, e por isso nenhuma linha dela volta para as listas MIT.
- Guardar uma lista GPL-3.0 ao lado de arquivos MIT não muda a licença deles (GPL-3.0, seção 5, sobre obras agregadas). O programa lê as listas como arquivos externos e nunca as embute no binário.
- As listas de terceiros não passaram pela coleta, pelo corte de 3 domínios nem pela stoplist deste projeto, e podem conter nomes próprios que já estavam na publicação original. A combinada herda esses nomes: dela só saem os termos com cara de CPF, CNPJ, e-mail, telefone ou token longo.

Continuam em aberto: se uma lista de nomes de diretório tem proteção de direito autoral, e a origem exata da `common_pt-br.txt`. Esta é uma leitura das licenças, não um parecer jurídico.

## Uso permitido

Testes de segurança em sistemas próprios ou com autorização por escrito. Veja o aviso no [README](../README.md).
