# Testes

Um teste vale o que ele pega. Antes de confiar em um, quebre o código de propósito: ele tem de falhar.

- **Um bug ganha o seu teste primeiro,** e ele falha pelo motivo relatado. Depois vem a correção. Veja o teste falhar
  sem ela, e pelo motivo certo: um teste que falha por um erro da própria preparação não prova nada.
- **Teste o que pode ser observado:** o que a função devolve, o que foi escrito, o código de saída. Não qual função
  interna foi chamada.
- **O nome diz o comportamento,** não a função: `descarta_dado_pessoal_antes_de_gravar`.
- **Cubra as bordas:** vazio, falha, resposta cortada, duas vezes seguidas, o servidor que responde 429.
- **Um teste que falha é um defeito,** no código ou no teste. Descubra qual antes de mudar qualquer um dos dois. "Já
  estava falhando" não é resposta, e nunca se enfraquece um teste para ele passar.

## Qual nível

| O quê | Como |
| --- | --- |
| Uma regra | Uma função pura, num `#[cfg(test)] mod` no mesmo arquivo. O padrão |
| Uma propriedade que vale para toda entrada | `proptest`: normalização idempotente, todo CPF e CNPJ válido é detectado |
| O CLI inteiro | `assert_cmd` contra uma pasta temporária (`tempfile`): `crates/wlbr/tests/cli.rs`, com os arquivos de `config/` copiados, e `tests/target.rs`, sem eles |
| A coleta | `wiremock`: paginação, pausa, 429, desistência. **Nunca** o Wayback de verdade |
| Os arquivos do próprio repositório | Um teste que os lê direto: `tests/frameworks.rs` (índice, fontes e forma dos caminhos) e `tests/third_party.rs` (hash e licença) |
| Os scripts Python | `pytest`, ao lado de cada script: `scripts/hooks/` e `scripts/changelog/` |

Faça mock só do que é lento, pago ou aleatório. O servidor simulado do `wiremock` é o único mock de rede; um mock de
um módulo nosso testa o que imaginamos que ele faz.

## Rede e dados

- **Nenhum teste faz requisição real,** nem localmente nem no CI. O Wayback Machine e o Common Crawl têm termos de uso
  e limites; um teste não é motivo para os pressionar.
- **Nenhum dado real em fixture.** Use valores que você inventou, ou gere (os testes de CPF e CNPJ montam números
  válidos a partir de uma base). Nunca um domínio, um termo ou uma rota que veio de um cliente: veja
  [privacidade](privacy.md).

## Um teste que roda `git`

Dentro de um hook, o `git` define variáveis como `GIT_DIR` e `GIT_INDEX_FILE`, e um subprocesso as herda. Um teste que
cria um repositório temporário sem limpá-las age sobre o repositório **real**:
[já aconteceu](../bugs/hooks-and-tests.md#um-teste-que-roda-git-agiu-no-repositório-real), e deixou o repositório
principal marcado como `bare`. Todo subprocesso de teste que roda `git` passa um ambiente sem nenhuma variável `GIT_*` e
`stdin=subprocess.DEVNULL`. Veja `scripts/hooks/test_block_client_terms.py`.

## Outros sistemas

- Um caminho é montado com `Path` e `PathBuf`, também no valor esperado: no Windows o separador é outro.
- Quebra de linha é LF, em arquivo gerado e em fixture (`.gitattributes` garante isso no Git).
- Não dependa do fuso horário, do idioma do sistema nem da ordem dos arquivos numa pasta.
- Um teste que só faz sentido num sistema é pulado nos outros pelo nome (`#[cfg(windows)]` ou `#[ignore = "motivo"]`),
  nunca com um `return` antecipado, que conta como sucesso.

## Rodando

```bash
just test                           # cargo test --workspace
cargo test -p wlbr nome_do_teste    # um teste só
python -m pytest scripts            # os scripts dos hooks e do changelog
just check                          # tudo, como o CI
```

O `just check` **não** roda os testes dos scripts: quem mexe em `scripts/` roda o `pytest` à mão. O hook de commit e o
job `hooks` do CI também os rodam.

Rode o que a mudança toca e depois `just check` até o fim. Diga o que você rodou, em que sistema, e o que não rodou.
