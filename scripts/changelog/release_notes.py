from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

from changelog import (
    PROBLEMS_FOUND,
    RELEASES_DIR,
    SUMMARY_FIELD,
    USER_LINE,
    USER_SECTIONS,
    Entry,
    Page,
    find_prereleases,
    read_version_page,
    sorted_versions,
)

HIDDEN_LINE = re.compile(r"não aparece(?:[,.:;]| porque\b|$)", re.IGNORECASE)


def read_user_line(entry: Entry) -> str | None:
    match = USER_LINE.search(entry.body)
    if match is None:
        return None
    line = " ".join(match[1].split())
    return None if HIDDEN_LINE.match(line) else line[0].upper() + line[1:]


def read_section_lines(pages: list[Page], section: str) -> list[str]:
    entries = [entry for page in pages for name, found in page.sections if name == section for entry in found]
    return [line for line in map(read_user_line, entries) if line is not None]


def build_notes(root: Path, version: str) -> str:
    final_page = read_version_page(root, version)
    prerelease_pages = [read_version_page(root, name) for name in reversed(find_prereleases(root, version))]
    blocks = [final_page.fields[SUMMARY_FIELD]]
    for section in USER_SECTIONS:
        lines = read_section_lines([*prerelease_pages, final_page], section)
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
