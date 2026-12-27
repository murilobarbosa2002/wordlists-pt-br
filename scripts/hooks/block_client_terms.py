from __future__ import annotations

import os
import subprocess
import sys
import unicodedata
from pathlib import Path

from exit_codes import PROBLEMS_FOUND, WRONG_USAGE

TERM_FILES = ("blocked-clients.txt", "bloqueio-clientes.txt")
CHANGES_WITH_CONTENT = "--diff-filter=ACMR"


def fold(text: str) -> str:
    decomposed = unicodedata.normalize("NFD", text)
    return "".join(c for c in decomposed if not unicodedata.combining(c)).lower()


def parse_terms(content: str) -> list[str]:
    terms = []
    for line in content.splitlines():
        term = line.split("#", 1)[0].strip()
        if term:
            terms.append(fold(term))
    return terms


def find_blocked(text: str, terms: list[str]) -> list[str]:
    folded = fold(text)
    return sorted({term for term in terms if term in folded})


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def staged_text() -> str:
    names = git("diff", "--cached", "--name-only", CHANGES_WITH_CONTENT)
    diff = git("diff", "--cached", "--no-color", "-U0", CHANGES_WITH_CONTENT)
    added = [line[1:] for line in diff.splitlines() if line.startswith("+") and not line.startswith("+++")]
    return names + "\n" + "\n".join(added)


def existing_term_files() -> list[Path]:
    shared_git = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip())
    return [shared_git / name for name in TERM_FILES if (shared_git / name).exists()]


def main(argv: list[str]) -> int:
    term_files = existing_term_files()
    if not term_files:
        print(
            f"aviso: .git/{TERM_FILES[0]} não existe; nomes de clientes não estão sendo "
            "checados (veja docs/contributing/privacy.md)",
            file=sys.stderr,
        )
        return os.EX_OK
    terms = [term for path in term_files for term in parse_terms(path.read_text(encoding="utf-8"))]
    if not terms:
        return os.EX_OK

    if argv[1:2] == ["--staged"]:
        text, origin = staged_text(), "no stage"
    elif argv[1:2] == ["--message"] and len(argv) == 3:
        text, origin = Path(argv[2]).read_text(encoding="utf-8"), "na mensagem de commit"
    else:
        print("uso: block_client_terms.py --staged | --message <arquivo>", file=sys.stderr)
        return WRONG_USAGE

    found = find_blocked(text, terms)
    if found:
        print(f"Commit recusado: termo bloqueado {origin} (não imprimo o contexto):", file=sys.stderr)
        for term in found:
            print(f"  - {term}", file=sys.stderr)
        print("Remova dados de cliente do repositório público. Mantenha-os em lista privada.", file=sys.stderr)
        return PROBLEMS_FOUND
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
