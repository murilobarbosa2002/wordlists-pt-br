# Instalar o wlbr

Para usar as listas prontas, você não precisa do `wlbr`: elas estão na pasta [`lists/`](../../lists) deste repositório. O programa monta a [lista do alvo](target-list.md) e aponta as senhas, os documentos e as chaves que reconhece no que você juntou no teste.

## Baixar

Baixe a [última versão](https://github.com/murilobarbosa2002/wordlists-pt-br/releases/latest), e não um pré-lançamento, que pode deixar passar mais senhas. Ela traz o programa pronto para Windows 10 ou mais novo e para Linux, os dois de 64 bits (x86_64). Nenhum pede que você instale algo antes. O pacote só tem o programa e as licenças: as listas e o [filtro dos nomes de ação](target-list.md#tirar-os-nomes-de-ação) ficam no repositório.

Baixe o arquivo do seu sistema e o `SHA256SUMS` para uma pasta nova, e abra o terminal nela. Os comandos abaixo rodam ali, e usam `*` no lugar da versão.

## Conferir o que veio

O hash diz se o arquivo chegou inteiro. O `gh attestation verify` diz se ele saiu deste repositório, e pede o [`gh`](https://cli.github.com) com uma conta do GitHub: na primeira vez, rode `gh auth login` antes. Se ele disser que não conhece o `attestation`, instale um `gh` mais novo.

No Linux:

```bash
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify wlbr-*-linux-x86_64.tar.gz --repo murilobarbosa2002/wordlists-pt-br
```

No Windows, no PowerShell, o hash do primeiro comando tem de ser o da linha que o segundo mostra. Maiúscula e minúscula não importam:

```powershell
Get-FileHash wlbr-*-windows-x86_64.zip
Select-String windows SHA256SUMS
gh attestation verify (Get-Item wlbr-*-windows-x86_64.zip) --repo murilobarbosa2002/wordlists-pt-br
```

O Windows pode avisar que o autor é desconhecido, porque o programa não tem a assinatura de código da Microsoft.

## Descompactar e pôr no PATH

O programa fica numa pasta com o nome da versão. Com ela no `PATH`, o `wlbr` roda de qualquer pasta.

No Linux:

```bash
tar -xzf wlbr-*-linux-x86_64.tar.gz
cd wlbr-*-linux-x86_64
export PATH="$PWD:$PATH"
wlbr --version
```

No Windows, no PowerShell:

```powershell
Get-Item wlbr-*-windows-x86_64.zip | Expand-Archive -DestinationPath .
Set-Location wlbr-*-windows-x86_64
$env:Path = "$PWD;$env:Path"
wlbr --version
```

O `PATH` assim só vale nessa janela do terminal. Para valer sempre, acrescente a pasta ao `PATH` do sistema, ou chame o `wlbr` pelo caminho dele.

O filtro dos nomes de ação pede o `grep`, que o PowerShell não tem. Para rodar tudo no Git Bash, abra-o na pasta do programa e use a linha do `export` do Linux.

## Compilar

Para usar o código de agora, ou num sistema sem pacote, compile com o [Rust](https://rustup.rs) e um linker de C ([o que instalar](../contributing/setup.md#o-que-instalar)), na pasta deste repositório, com a `main` aberta ([como baixar](using-the-lists.md#baixar)):

```bash
cargo install --locked --path crates/wlbr
```

Se a pasta de uma versão publicada está no `PATH`, tire-a e abra outro terminal, senão é ela que roda. O `wlbr --version` pode ser igual nos dois. Para saber qual está rodando, veja em que pasta ele está, com `command -v wlbr` ou, no PowerShell, `(Get-Command wlbr).Source`: o compilado fica em `.cargo/bin`, na sua pasta de usuário.

## Onde foi testado

O CI roda os testes em Linux e Windows. Os pacotes foram abertos em poucas máquinas:

- **Windows:** o pacote foi aberto na máquina do GitHub e num Windows 11 de desenvolvimento, com o PowerShell 5.1, e não num Windows 10 nem em outra versão do PowerShell.
- **Linux:** o pacote foi aberto na máquina do GitHub e num Ubuntu 26.04 sem o Rust, pelo WSL. O atestado dele foi conferido no Windows.
- **macOS:** não é testado no CI, embora o código seja Rust puro e deva compilar lá.
