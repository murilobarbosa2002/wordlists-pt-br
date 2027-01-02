from __future__ import annotations

import posixpath
import re
import shutil
from pathlib import Path

REPOSITORY_URL = "https://github.com/murilobarbosa2002/wordlists-pt-br"
DOCUMENTATION_FOLDER = "docs"
PAGES_WITH_ANOTHER_PATH = {
    "README.md": "index.md",
    "docs/README.md": "map.md",
    "CONTRIBUTING.md": "contribute.md",
    "SECURITY.md": "security-policy.md",
    "CODE_OF_CONDUCT.md": "code-of-conduct.md",
    "CHANGELOG.md": "changelog.md",
    "lists/frameworks/README.md": "lists/technology.md",
    "lists/combined/README.md": "lists/combined.md",
    "third-party/README.md": "lists/third-party.md",
    "third-party/raft/README.md": "lists/raft.md",
    "third-party/seclists/README.md": "lists/seclists.md",
}
FENCED_CODE = r"^(?P<fence>`{3,}|~{3,}).*?^(?P=fence)[`~]*[ \t]*$"
INLINE_CODE = r"(?<!`)(?P<ticks>`+)(?!`).+?(?<!`)(?P=ticks)(?!`)"
FENCED = re.compile(FENCED_CODE, re.DOTALL | re.MULTILINE)
CODE = re.compile(f"{FENCED_CODE}|{INLINE_CODE}", re.DOTALL | re.MULTILINE)
TABLE = re.compile(r"^.*\|.*\n(?=.*\|)[ \t>|:-]*-[ \t>|:-]*$(?:\n.*\|.*)*", re.MULTILINE)
LINK = re.compile(r"\]\((?P<target>[^)\s]+)\)")
ADDRESS_OR_ANCHOR = re.compile(r"[a-z][a-z0-9+.-]*:|#")
START_ONLY_ON_GITHUB = "<!-- só no GitHub -->"
END_ONLY_ON_GITHUB = "<!-- fim -->"
ONLY_ON_GITHUB = re.compile(rf"{START_ONLY_ON_GITHUB}\n(?:(?!{START_ONLY_ON_GITHUB}).)*?{END_ONLY_ON_GITHUB}\n+", re.DOTALL)
WHAT_BREAKS_A_LIST = [
    (re.compile(r"^ {1,3}(?:[-*+] |\d{1,2}\. |`{3}|~{3}).*", re.MULTILINE), "recue com 4 espaços, senão a lista quebra no site"),
    (
        re.compile(r"(?<=\n\n) {4,}\S.*(?:\n.+)*?\n(?:[-*+]|\d{1,2}\.) .*"),
        "ponha uma linha em branco antes do item que vem depois de um bloco recuado, senão a lista quebra no site",
    ),
]
WHAT_BREAKS_A_LINK = [
    (re.compile(r"!\[[^\]]*\]\((?!https?:)[^)]*\)"), "uma imagem do repositório ainda não tem lugar no site"),
    (re.compile(r"\]\(/[^)]*\)"), "use o caminho relativo: no site, a barra leva para fora dele"),
    (re.compile(r"\]\([^)\s]+\s+[\"'][^)]*\)"), "tire o título do link: a montagem não o acerta"),
    (re.compile(f"{START_ONLY_ON_GITHUB}|{END_ONLY_ON_GITHUB}"), "falta o par deste marcador"),
]


class PageProblem(Exception):
    pass


def find_pages(root: Path) -> dict[str, str]:
    documentation = root / DOCUMENTATION_FOLDER
    pages = {
        path.relative_to(root).as_posix(): path.relative_to(documentation).as_posix()
        for path in sorted(documentation.rglob("*.md"))
    }
    return pages | PAGES_WITH_ANOTHER_PATH


def rewrite_target(root: Path, pages: dict[str, str], source: str, target: str) -> str:
    if ADDRESS_OR_ANCHOR.match(target):
        return target
    path, separator, anchor = target.partition("#")
    destination = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
    if destination in pages:
        folder = posixpath.dirname(pages[source]) or "."
        return f"{posixpath.relpath(pages[destination], folder)}{separator}{anchor}"
    if not (root / destination).exists():
        raise PageProblem(f"{source}: o link {target} não leva a nenhum arquivo")
    kind = "tree" if (root / destination).is_dir() else "blob"
    return f"{REPOSITORY_URL}/{kind}/main/{destination}{separator}{anchor}"


def refuse(source: str, text: str, problems: list[tuple[re.Pattern[str], str]]) -> None:
    for pattern, advice in problems:
        if problem := pattern.search(text):
            raise PageProblem(f"{source}: {problem[0].strip().splitlines()[-1]}: {advice}")


def rewrite_code(code: re.Match[str], tables: list[re.Match[str]]) -> str:
    is_in_a_table = any(table.start() <= code.start() < table.end() for table in tables)
    return code[0].replace(r"\|", "|") if is_in_a_table else code[0]


def rewrite_page(root: Path, pages: dict[str, str], source: str, text: str) -> str:
    def rewrite(part: str) -> str:
        refuse(source, part, WHAT_BREAKS_A_LINK)
        return LINK.sub(lambda link: f"]({rewrite_target(root, pages, source, link['target'])})", part)

    parts: list[str] = []
    position = 0
    refuse(source, FENCED.sub("", text), WHAT_BREAKS_A_LIST)
    text = ONLY_ON_GITHUB.sub("", text)
    tables = list(TABLE.finditer(text))
    for code in CODE.finditer(text):
        parts += [rewrite(text[position : code.start()]), rewrite_code(code, tables)]
        position = code.end()
    return "".join([*parts, rewrite(text[position:])])


def write_pages(root: Path, destination: Path) -> int:
    pages = find_pages(root)
    if missing := [source for source in pages if not (root / source).is_file()]:
        raise PageProblem(f"falta {missing[0]}, que é uma página do site. Se ela mudou de lugar, acerte PAGES_WITH_ANOTHER_PATH")
    contents = {
        path: rewrite_page(root, pages, source, (root / source).read_text(encoding="utf-8"))
        for source, path in pages.items()
    }
    if destination.exists():
        shutil.rmtree(destination)
    for path, text in contents.items():
        page = destination / path
        page.parent.mkdir(parents=True, exist_ok=True)
        page.write_text(text, encoding="utf-8", newline="\n")
    return len(contents)
