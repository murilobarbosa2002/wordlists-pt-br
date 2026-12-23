"""Valida a mensagem de commit além do que o commitizen já checa.

Regras:
- sem coautoria (Co-Authored-By) e sem atribuição a ferramentas de IA;
- cabeçalho com até 72 caracteres;
- corpo obrigatório, explicando o que mudou e por quê.

Uso como hook commit-msg: verificar_commit.py <arquivo-da-mensagem>
Uso no CI: verificar_commit.py --mensagem "<texto>"
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

LIMITE_CABECALHO = 72
MIN_CORPO = 30

PADROES_PROIBIDOS = [
    (re.compile(r"^\s*co-authored-by\s*:", re.IGNORECASE | re.MULTILINE), "linha Co-Authored-By"),
    (re.compile(r"generated\s+with\s+\[?claude", re.IGNORECASE), "atribuição de ferramenta de IA"),
    (re.compile(r"noreply@anthropic\.com", re.IGNORECASE), "e-mail da Anthropic"),
    (re.compile(r"🤖"), "emoji de robô usado como atribuição"),
]


def limpar(mensagem: str) -> str:
    """Remove comentários do git (linhas iniciadas por #) e espaços sobrando."""
    linhas = [ln for ln in mensagem.splitlines() if not ln.startswith("#")]
    return "\n".join(linhas).strip()


def verificar(mensagem: str) -> list[str]:
    """Devolve a lista de problemas encontrados. Lista vazia significa mensagem válida."""
    texto = limpar(mensagem)
    if not texto:
        return ["a mensagem de commit está vazia"]

    if texto.startswith(("Merge ", "Revert ", "fixup!", "squash!")):
        return []

    erros: list[str] = []
    partes = texto.split("\n", 1)
    cabecalho = partes[0]
    corpo = partes[1].strip() if len(partes) > 1 else ""

    if len(cabecalho) > LIMITE_CABECALHO:
        erros.append(f"cabeçalho com {len(cabecalho)} caracteres (máximo {LIMITE_CABECALHO})")

    if len(corpo) < MIN_CORPO:
        erros.append(
            "o corpo do commit é obrigatório: explique o que mudou e por quê, "
            f"com pelo menos {MIN_CORPO} caracteres, separado do cabeçalho por uma linha em branco"
        )
    elif texto.split("\n")[1:2] != [""]:
        erros.append("deixe uma linha em branco entre o cabeçalho e o corpo")

    for padrao, descricao in PADROES_PROIBIDOS:
        if padrao.search(texto):
            erros.append(f"não é permitido: {descricao}")
            break

    return erros


def main(argv: list[str]) -> int:
    if len(argv) == 3 and argv[1] == "--mensagem":
        mensagem = argv[2]
    elif len(argv) == 2:
        mensagem = Path(argv[1]).read_text(encoding="utf-8")
    else:
        print("uso: verificar_commit.py <arquivo> | --mensagem <texto>", file=sys.stderr)
        return 2

    erros = verificar(mensagem)
    if erros:
        print("Mensagem de commit recusada:", file=sys.stderr)
        for erro in erros:
            print(f"  - {erro}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
