from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

from changelog import (
    PROBLEMS_FOUND,
    RELEASES_DIR,
    SUMMARY_FIELD,
    USER_SECTIONS,
    read_user_lines,
    read_version_page,
    sorted_versions,
)


def build_notes(root: Path, version: str) -> str:
    page = read_version_page(root, version)
    blocks = [page.fields[SUMMARY_FIELD]]
    for section in USER_SECTIONS:
        lines = read_user_lines(page, section)
        if lines:
            blocks.append(f"## {section}")
            blocks.append("\n".join(f"- {line}" for line in lines))
    return "\n\n".join(blocks) + "\n"


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="release_notes")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("version")
    arguments = parser.parse_args(argv[1:])
    if arguments.version not in sorted_versions(arguments.root):
        print(f"a versão {arguments.version} não tem página em {RELEASES_DIR.as_posix()}", file=sys.stderr)
        return PROBLEMS_FOUND
    sys.stdout.buffer.write(build_notes(arguments.root, arguments.version).encode("utf-8"))
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
