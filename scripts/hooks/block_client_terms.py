from __future__ import annotations

import codecs
import os
import re
import subprocess
import sys
import unicodedata
from collections.abc import Mapping
from pathlib import Path

from exit_codes import PROBLEMS_FOUND, WRONG_USAGE

TERM_FILES = ("blocked-clients.txt", "bloqueio-clientes.txt")
CHANGED_FILES = ("--diff-filter=d", "--ignore-submodules=none")
FULL_PATCH = ("--patch", "--text", "--no-color", "--no-ext-diff", "--no-textconv")
PEOPLE_AND_MESSAGE = "--format=%an%n%ae%n%cn%n%ce%n%B"
STAGED = ("diff", "--cached", *CHANGED_FILES)
HISTORY = ("log", "--root", "--encoding=none")
PUSHED_REVISION = "PRE_COMMIT_LOCAL_BRANCH"
NAME_ON_GITHUB = "PRE_COMMIT_REMOTE_BRANCH"
REMOTE_NAME = "PRE_COMMIT_REMOTE_NAME"
PUSH_VARIABLES = (PUSHED_REVISION, NAME_ON_GITHUB, REMOTE_NAME)
SHORT_HASH_LENGTH = 8
HOW_TO_FIX_A_COMMIT = "Remova dados de cliente do repositório público. Mantenha-os em lista privada."
HOW_TO_FIX_A_PUSH = "Como tirar o nome de um commit ou de uma branch: docs/contributing/privacy.md"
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
    return subprocess.run(["git", "--no-replace-objects", *args], check=True, stdout=subprocess.PIPE).stdout


def read_changes(*command: str) -> str:
    names = git(*command, "--name-only", "-z").split(b"\0")
    patch = git(*command, *FULL_PATCH)
    added = [line[1:] for line in patch.split(b"\n") if line.startswith(b"+")]
    return read_both_ways(b"\n".join([*names, *added]))


def staged_text() -> str:
    return read_changes(*STAGED)


def committed_text(*revisions: str) -> str:
    people_and_messages = git(*HISTORY, "--no-patch", PEOPLE_AND_MESSAGE, *revisions)
    changes = read_changes(*HISTORY, "--format=", "--remerge-diff", *CHANGED_FILES, *revisions)
    return f"{read_both_ways(people_and_messages)}\n{changes}"


def texts_by_commit(*revisions: str) -> dict[str, str]:
    commits = git("rev-list", *revisions).decode().split()
    return {f"no commit {commit[:SHORT_HASH_LENGTH]}": committed_text("--max-count=1", commit) for commit in commits}


def texts_to_push(terms: list[str], environment: Mapping[str, str]) -> dict[str, str]:
    unsent = (environment[PUSHED_REVISION], "--branches", "--not", f"--remotes={environment[REMOTE_NAME]}")
    destination = {"no nome que a branch ou a tag vai ter no GitHub": environment[NAME_ON_GITHUB]}
    if not find_blocked(committed_text(*unsent), terms):
        return destination
    return destination | texts_by_commit(*unsent)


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
        action, advice = "Commit", HOW_TO_FIX_A_COMMIT
        texts = {"no nome da branch": current_branch(), "no stage": staged_text()}
    elif argv[1:2] == ["--message"] and len(argv) == 3:
        action, advice = "Commit", HOW_TO_FIX_A_COMMIT
        texts = {"na mensagem de commit": read_both_ways(Path(argv[2]).read_bytes())}
    elif argv[1:] == ["--push"] and all(name in os.environ for name in PUSH_VARIABLES):
        action, advice = "Envio", HOW_TO_FIX_A_PUSH
        texts = texts_to_push(terms, os.environ)
    elif argv[1:] == ["--push"]:
        print("block_client_terms.py --push só funciona no hook de push do pre-commit", file=sys.stderr)
        return WRONG_USAGE
    else:
        print("uso: block_client_terms.py --staged | --message <arquivo> | --push", file=sys.stderr)
        return WRONG_USAGE

    found = {origin: terms_found for origin, text in texts.items() if (terms_found := find_blocked(text, terms))}
    for origin, terms_found in found.items():
        print(f"{action} recusado: termo bloqueado {origin} (não imprimo o contexto):", file=sys.stderr)
        for term in terms_found:
            print(f"  - {term}", file=sys.stderr)
    if found:
        print(advice, file=sys.stderr)
        return PROBLEMS_FOUND
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
