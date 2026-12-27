from __future__ import annotations

import os
import re
import sys
from pathlib import Path

from exit_codes import PROBLEMS_FOUND, WRONG_USAGE

MAX_HEADER_LENGTH = 72
MIN_BODY_LENGTH = 100
GIT_WRITTEN_PREFIXES = ("Merge ", "Revert ", "fixup!", "squash!")

FORBIDDEN_PATTERNS = [
    (re.compile(r"^\s*co-authored-by\s*:", re.IGNORECASE | re.MULTILINE), "linha Co-Authored-By"),
    (re.compile(r"generated\s+with\s+\[?claude", re.IGNORECASE), "atribuição de ferramenta de IA"),
    (re.compile(r"noreply@anthropic\.com", re.IGNORECASE), "e-mail da Anthropic"),
    (re.compile(r"🤖"), "emoji de robô usado como atribuição"),
]


def strip_git_comments(message: str) -> str:
    lines = [line for line in message.splitlines() if not line.startswith("#")]
    return "\n".join(lines).strip()


def find_ai_attribution(text: str) -> str | None:
    for pattern, description in FORBIDDEN_PATTERNS:
        if pattern.search(text):
            return description
    return None


def find_problems(message: str) -> list[str]:
    text = strip_git_comments(message)
    if not text:
        return ["a mensagem de commit está vazia"]

    if text.startswith(GIT_WRITTEN_PREFIXES):
        return []

    problems: list[str] = []
    parts = text.split("\n", 1)
    header = parts[0]
    body = parts[1].strip() if len(parts) > 1 else ""

    if len(header) > MAX_HEADER_LENGTH:
        problems.append(f"cabeçalho com {len(header)} caracteres (máximo {MAX_HEADER_LENGTH})")

    if len(body) < MIN_BODY_LENGTH:
        problems.append(
            "o corpo do commit é obrigatório: explique o que mudou e por quê, "
            f"com pelo menos {MIN_BODY_LENGTH} caracteres, separado do cabeçalho por uma linha em branco"
        )
    elif text.split("\n")[1:2] != [""]:
        problems.append("deixe uma linha em branco entre o cabeçalho e o corpo")

    attribution = find_ai_attribution(text)
    if attribution:
        problems.append(f"não é permitido: {attribution}")

    return problems


def main(argv: list[str]) -> int:
    if len(argv) == 3 and argv[1] == "--message":
        message = argv[2]
    elif len(argv) == 2:
        message = Path(argv[1]).read_text(encoding="utf-8")
    else:
        print("uso: check_commit.py <arquivo> | --message <texto>", file=sys.stderr)
        return WRONG_USAGE

    problems = find_problems(message)
    if problems:
        print("Mensagem de commit recusada:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return PROBLEMS_FOUND
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
