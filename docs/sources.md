# Fontes

Registro de todas as fontes usadas ou consultadas. Nenhum código nem lista é copiado de repositório sem licença. Projetos cuja licença não foi verificada só servem para medir, ordenar e apontar palavras genéricas e nomes públicos de caminho e de parâmetro, e a linha da fonte diz isso.

A data é a do dia em que a fonte foi de fato lida.

| Fonte | Tipo | Licença ou termos | Data da consulta |
| --- | --- | --- | --- |
| Vocabulário geral (`vocabulary/sectors/`, `vocabulary/seeds/`) | Termos genéricos de sistemas brasileiros, sem coleta de sites e sem dados de clientes. Termos e marcas lidos por quem mantém o repositório em 2026-12-23 e 2026-12-24 | Próprio (MIT) | 2026-12-24 |
| SAPL, sistema legislativo da Interlegis | Referência para o vocabulário do Legislativo: só nomes comuns, nenhum código | GPL-3.0 | 2026-12-23 |
| Seções padrão de Acesso à Informação dos portais gov.br | Nomes das seções | Texto oficial | 2026-12-23 |
| i-Educar, sistema escolar da Portabilis | Referência para o vocabulário de educação: só nomes comuns, nenhum código | GPL-2.0 | 2026-12-23 |
| SEI, manual de instalação 3.1 | Referência para siglas de sistemas do governo: só nomes comuns | Documento público, sem licença indicada | 2026-12-23 |
| Rotas, nomes de arquivo e nomes de parâmetro de projetos PHP públicos no GitHub | Medir e ordenar as listas, e apontar palavras comuns que faltavam, como `descricao` e `acao`. Só palavras genéricas, nenhum código nem nome de projeto. A licença de cada projeto não foi verificada | Não se aplica | 2026-12-23 |
| Rotas e nomes de parâmetro de 1.089 projetos públicos no GitHub com cara de sistema brasileiro, em sete linguagens | Escolher e ordenar os termos comuns do núcleo e dos parâmetros, e medir as listas. Só entrou palavra genérica que aparece em pelo menos 3 projetos. Nenhum código foi copiado, e a amostra não é publicada. A licença de cada projeto não foi verificada | Não se aplica | 2026-12-23 |
| Documentação oficial e código público de frameworks, produtos e integrações | Caminhos de `02-stack-markers.txt` e nomes de `product-params.txt`. Só o nome do caminho ou do parâmetro, nenhum código. A licença de cada projeto não foi verificada | Não se aplica | 2026-12-24 |
| Documentação e código público dos produtos em `lists/frameworks/` | Caminhos e nomes de arquivo de cada produto. Todos foram lidos, e 87% das citações que apontam uma página foram confirmadas nela. Quem mantém o repositório aceitou essa conferência no lugar da leitura termo a termo. As fontes mais usadas em cada arquivo, e a marca dos arquivos com termos sem fonte pública, estão em [framework-sources.md](framework-sources.md). A licença de cada uma não foi verificada | Não se aplica | 2026-12-24 |
| LGPD, Lei 13.709/2018 (Planalto) | Referência legal | Texto oficial | 2026-12-23 |
| Receita Federal, [perguntas e respostas sobre o CNPJ alfanumérico](https://www.gov.br/receitafederal/pt-br/centrais-de-conteudo/publicacoes/perguntas-e-respostas/cnpj/cnpj-alfanumerico.pdf) | O formato e a conta do dígito verificador, para o filtro de dados pessoais | Texto oficial | 2026-12-26 |
| Common Crawl, Terms of Use | Termos de uso | Atualizado em 2024-03-07 | 2026-12-23 |
| Wayback CDX Server, README | Documentação da API | Repositório `internetarchive/wayback` | 2026-12-23 |
| Internet Archive, Terms of Use e Privacy Policy | Termos de uso (31/12/2014) e privacidade (10/03/2001) | Termos do Internet Archive | 2026-12-23 |
| SecLists, commit `d3d6b550` | Comparação com `common_pt-br.txt`, `common.txt`, `raft-medium` e `burp-parameter-names.txt`. Nenhuma delas foi usada como fonte de termos para `vocabulary/sectors/`, `vocabulary/seeds/` ou `lists/frameworks/`. `common_pt-br.txt` está copiada em `third-party/seclists/` | MIT | 2026-12-23 |
| RAFT, `raft-medium-directories.txt` | Copiada em `third-party/raft/`, a partir do SecLists, e usada na lista combinada. Não foi usada como fonte de termos para `vocabulary/sectors/`, `vocabulary/seeds/` ou `lists/frameworks/` | GPL-3.0 ou posterior | 2026-12-23 |
| Debian, [arquivo de copyright do pacote `dirb`](https://metadata.ftp-master.debian.org/changelogs//main/d/dirb/unstable_copyright) | A licença do DIRB, por causa da origem da `common.txt` ([aspectos legais](legal.md#listas-de-terceiros)) | GPL-2.0 ou posterior para todos os arquivos, sem citar as listas | 2026-12-27 |
| Microsoft, termos do Visual Studio Enterprise e Professional, [2022](https://visualstudio.microsoft.com/license-terms/vs2022-ga-proenterprise/) e [2026](https://visualstudio.microsoft.com/vs2026-ga-pro-enterprise/), e a lista do que se redistribui em cada um ([2022](https://learn.microsoft.com/en-us/visualstudio/releases/2022/redistribution) e [2026](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution)) | O que se pode distribuir com um programa montado no runner do GitHub ([aspectos legais](legal.md#código-de-terceiros-no-programa)) | Termos da Microsoft | 2026-12-27 |
| MinGW-w64, [licença do runtime](https://github.com/mingw-w64/mingw-w64/blob/master/COPYING.MinGW-w64-runtime/COPYING.MinGW-w64-runtime.txt), e GCC, [exceção da biblioteca de runtime](https://www.gnu.org/licenses/gcc-exception-3.1.html) | O aviso que acompanha o programa de Windows | Várias licenças abertas, com aviso; GPL-3.0 com exceção | 2026-12-27 |
