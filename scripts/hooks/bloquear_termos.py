"""Impede que nomes de clientes entrem no repositório público.

A lista de termos bloqueados fica em `.git/bloqueio-clientes.txt` (o `.git` comum, também nas worktrees): portanto
nunca é versionada nem publicada (listar clientes num arquivo versionado já os exporia).
Um termo por linha; `#` inicia comentário. A comparação ignora caixa e acentos.

Modos:
  bloquear_termos.py --staged             verifica nomes de arquivo e linhas adicionadas no stage
  bloquear_termos.py --mensagem <arquivo> verifica a mensagem de commit

Se o arquivo de termos não existir (outras pessoas que clonem o repositório), o hook avisa e não bloqueia.
"""

from __future__ import annotations

import subprocess
import sys
import unicodedata
from pathlib import Path


def dobrar(texto: str) -> str:
    """Minúsculas e sem acentos."""
    base = unicodedata.normalize("NFD", texto)
    return "".join(c for c in base if not unicodedata.combining(c)).lower()


def ler_termos(conteudo: str) -> list[str]:
    termos = []
    for linha in conteudo.splitlines():
        linha = linha.split("#", 1)[0].strip()
        if linha:
            termos.append(dobrar(linha))
    return termos


def encontrar(texto: str, termos: list[str]) -> list[str]:
    """Devolve os termos bloqueados que aparecem no texto."""
    alvo = dobrar(texto)
    return sorted({t for t in termos if t in alvo})


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def texto_do_stage() -> str:
    """Nomes dos arquivos no stage e linhas adicionadas (sem o conteúdo removido)."""
    nomes = git("diff", "--cached", "--name-only", "--diff-filter=ACMR")
    diff = git("diff", "--cached", "--no-color", "-U0", "--diff-filter=ACMR")
    adicionadas = [ln[1:] for ln in diff.splitlines() if ln.startswith("+") and not ln.startswith("+++")]
    return nomes + "\n" + "\n".join(adicionadas)


def main(argv: list[str]) -> int:
    arquivo_termos = (
        Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())
        / "bloqueio-clientes.txt"
    )
    if not arquivo_termos.exists():
        print(
            "aviso: .git/bloqueio-clientes.txt não existe; nomes de clientes não estão sendo "
            "checados (veja o CLAUDE.md)",
            file=sys.stderr,
        )
        return 0
    termos = ler_termos(arquivo_termos.read_text(encoding="utf-8"))
    if not termos:
        return 0

    if argv[1:2] == ["--staged"]:
        texto, origem = texto_do_stage(), "no stage"
    elif argv[1:2] == ["--mensagem"] and len(argv) == 3:
        texto, origem = Path(argv[2]).read_text(encoding="utf-8"), "na mensagem de commit"
    else:
        print("uso: bloquear_termos.py --staged | --mensagem <arquivo>", file=sys.stderr)
        return 2

    achados = encontrar(texto, termos)
    if achados:
        print(f"Commit recusado: termo bloqueado {origem} (não imprimo o contexto):", file=sys.stderr)
        for t in achados:
            print(f"  - {t}", file=sys.stderr)
        print("Remova dados de cliente do repositório público. Mantenha-os em lista privada.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
