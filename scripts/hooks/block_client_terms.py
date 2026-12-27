from __future__ import annotations

import codecs
import os
import re
import subprocess
import sys
import unicodedata
from pathlib import Path

from exit_codes import PROBLEMS_FOUND, WRONG_USAGE

TERM_FILES = ("blocked-clients.txt", "bloqueio-clientes.txt")
STAGED_DIFF = ("diff", "--cached", "--diff-filter=d", "--ignore-submodules=none")
UTF_16_LEFTOVERS = (b"\0", codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)
INVISIBLE_CATEGORY = "Cf"
LATIN_LETTER_IN_UTF_8 = re.compile(rb"[\xc2\xc3][\x80-\xbf]")


def fold(text: str) -> str:
    decomposed = unicodedata.normalize("NFD", text)
    letters = [c for c in decomposed if not unicodedata.combining(c) and unicodedata.category(c) != INVISIBLE_CATEGORY]
    return " ".join("".join(letters).lower().split())


def without_utf_16(raw: bytes) -> bytes:
    for leftover in UTF_16_LEFTOVERS:
        raw = raw.replace(leftover, b"")
    return raw


def read_windows_1252(raw: bytes) -> str:
    one_byte_letters = LATIN_LETTER_IN_UTF_8.sub(lambda letter: letter[0].decode("utf-8").encode("latin-1"), raw)
    return one_byte_letters.decode("cp1252", errors="replace")


def read_both_ways(raw: bytes) -> str:
    single_bytes = without_utf_16(raw)
    return f"{single_bytes.decode('utf-8', errors='replace')}\n{read_windows_1252(single_bytes)}"


def read_list_line(line: bytes) -> str:
    try:
        return line.decode("utf-8")
    except UnicodeDecodeError:
        return line.decode("cp1252", errors="replace")


def parse_terms(content: str) -> list[str]:
    terms = [fold(line.split("#", 1)[0]) for line in content.splitlines()]
    return [term for term in terms if term]


def read_terms(path: Path) -> list[str]:
    lines = without_utf_16(path.read_bytes()).splitlines()
    return parse_terms("\n".join(read_list_line(line) for line in lines))


def find_blocked(text: str, terms: list[str]) -> list[str]:
    folded = fold(text)
    return sorted({term for term in terms if term in folded})


def git(*args: str) -> bytes:
    return subprocess.run(["git", *args], check=True, stdout=subprocess.PIPE).stdout


def staged_text() -> str:
    names = git(*STAGED_DIFF, "--name-only", "-z").split(b"\0")
    diff = git(*STAGED_DIFF, "--text", "--no-color", "--no-ext-diff", "--no-textconv")
    added = [line[1:] for line in diff.split(b"\n") if line.startswith(b"+")]
    return read_both_ways(b"\n".join([*names, *added]))


def current_branch() -> str:
    return read_both_ways(git("branch", "--show-current"))


def existing_term_files() -> list[Path]:
    shared_git = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").decode().strip())
    return [shared_git / name for name in TERM_FILES if (shared_git / name).exists()]


def main(argv: list[str]) -> int:
    terms = [term for path in existing_term_files() for term in read_terms(path)]
    if not terms:
        print(
            f"aviso: .git/{TERM_FILES[0]} não existe ou não tem nenhum nome; nomes de clientes não estão sendo "
            "checados (veja docs/contributing/privacy.md)",
            file=sys.stderr,
        )
        return os.EX_OK

    if argv[1:2] == ["--staged"]:
        texts = {"no nome da branch": current_branch(), "no stage": staged_text()}
    elif argv[1:2] == ["--message"] and len(argv) == 3:
        texts = {"na mensagem de commit": read_both_ways(Path(argv[2]).read_bytes())}
    else:
        print("uso: block_client_terms.py --staged | --message <arquivo>", file=sys.stderr)
        return WRONG_USAGE

    found = {origin: terms_found for origin, text in texts.items() if (terms_found := find_blocked(text, terms))}
    for origin, terms_found in found.items():
        print(f"Commit recusado: termo bloqueado {origin} (não imprimo o contexto):", file=sys.stderr)
        for term in terms_found:
            print(f"  - {term}", file=sys.stderr)
    if found:
        print("Remova dados de cliente do repositório público. Mantenha-os em lista privada.", file=sys.stderr)
        return PROBLEMS_FOUND
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
