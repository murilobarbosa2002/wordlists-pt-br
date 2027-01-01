from __future__ import annotations

import argparse
import os
import re
import sys
from dataclasses import dataclass, field
from datetime import date as Date
from pathlib import Path

PROBLEMS_FOUND = 1

USER_SECTIONS = ("Adicionado", "Alterado", "Corrigido", "Removido", "Segurança")
SECTIONS_THAT_NEED_A_FINAL_VERSION_BEFORE = ("Alterado", "Corrigido", "Removido")
SECTIONS = (*USER_SECTIONS, "Build e publicação", "Testes", "Documentação")
SUMMARY_FIELD = "Resumo"
STATUS_FIELD = "Situação"
DATE_FIELD = "Data"
BASE_FIELD = "Base"
USER_LINE_LABEL = "Para quem usa"
STATUS_DEVELOPMENT = "Em desenvolvimento"
STATUS_RELEASED = "Lançada"
STATUS_PRERELEASE = "Pré-lançamento"
UNRELEASED_TITLE = "Não lançado"
NO_CHANGES_SUMMARY = "Nenhuma mudança ainda."
EMPTY_CELL = "—"
MAX_QUOTE_LENGTH = 60

VERSION = re.compile(r"^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z][0-9A-Za-z.]*))?$")
ISO_DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
FIELD_LINE = re.compile(r"^- \*\*([^:*]+):\*\* ?(.*)$")
USER_LINE = re.compile(rf"^\*\*{USER_LINE_LABEL}:\*\* ?(\S.*(?:\n.*\S.*)*)$", re.MULTILINE)
HIDDEN_LINE = re.compile(r"não aparece(?:[,.:;]| porque\b|$)", re.IGNORECASE)
VERSION_IN_AN_ADDRESS = re.compile(r"(?<![\w.])v\d+\.\d+\.\d+")
VERSION_IN_THE_TEXT_OF_A_LINK = re.compile(r"\[(\d+\.\d+\.\d+[^\]\s]*)\]\(")
BUG_WITHOUT_A_VERSION = re.compile(r"^(- \*\*Versão:\*\*) ainda não lançada$", re.MULTILINE)

RELEASES_DIR = Path("docs") / "releases"
BUGS_DIR = Path("docs") / "bugs"
PAGES_THAT_NAME_THE_LATEST_VERSION = ("README.md", "docs/guide/using-the-lists.md")
UNRELEASED_FILE = "unreleased.md"
INDEX_FILE = Path("CHANGELOG.md")

INDEX_HEADER = """# Changelog

Histórico técnico das listas e do `wlbr`, para quem mantém o projeto. Cada versão tem a própria página em
[`docs/releases`](docs/releases), e esta tabela é só o índice.

| Versão | Data | Situação | Resumo | Mudanças |
| --- | --- | --- | --- | --- |
"""
INDEX_FOOTER = f"""
Este arquivo é gerado por `just changelog-index`; não o edite à mão. Como registrar uma mudança e fechar uma versão
está no [guia das páginas](docs/releases/README.md). O texto para quem usa o projeto está nas linhas `{USER_LINE_LABEL}`
de cada página e na GitHub Release.
"""
UNRELEASED_TEMPLATE = f"""# {UNRELEASED_TITLE}

- **{STATUS_FIELD}:** {STATUS_DEVELOPMENT}
- **{SUMMARY_FIELD}:** {NO_CHANGES_SUMMARY}
"""


@dataclass
class Entry:
    title: str
    body: str


@dataclass
class Page:
    title: str = ""
    fields: dict[str, str] = field(default_factory=dict)
    sections: list[tuple[str, list[Entry]]] = field(default_factory=list)
    stray: list[str] = field(default_factory=list)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8").replace("\r\n", "\n")


def write(path: Path, text: str) -> None:
    path.write_text(text, encoding="utf-8", newline="\n")


def parse(text: str) -> Page:
    page = Page()
    current_field: str | None = None
    current_section: list[Entry] | None = None
    current_lines: list[str] | None = None
    current_title = ""

    def close_entry() -> None:
        nonlocal current_lines
        if current_lines is not None and current_section is not None:
            current_section.append(Entry(current_title, "\n".join(current_lines).strip("\n")))
        current_lines = None

    for line in text.split("\n"):
        if line.startswith("# ") and not page.title and current_section is None:
            page.title = line[2:].strip()
            continue
        if line.startswith("## "):
            close_entry()
            current_field = None
            current_section = []
            page.sections.append((line[3:].strip(), current_section))
            continue
        if line.startswith("### "):
            close_entry()
            current_title = line[4:].strip()
            current_lines = []
            if current_section is None:
                page.stray.append(line)
            continue
        if current_lines is not None:
            current_lines.append(line)
            continue
        if current_section is not None:
            if line.strip():
                page.stray.append(line)
            continue
        match = FIELD_LINE.match(line)
        if match:
            current_field = match.group(1).strip()
            page.fields[current_field] = match.group(2).strip()
        elif line.startswith("  ") and current_field is not None and line.strip():
            page.fields[current_field] += " " + line.strip()
    close_entry()
    return page


def version_key(version: str) -> tuple:
    match = VERSION.match(version)
    major, minor, patch, pre = match.groups()
    return (int(major), int(minor), int(patch), 1 if pre is None else 0, pre or "")


def status_of(version: str) -> str:
    return STATUS_PRERELEASE if "-" in version else STATUS_RELEASED


def find_unreleased_problems(page: Page) -> list[str]:
    if page.fields.get(STATUS_FIELD) != STATUS_DEVELOPMENT:
        return [f"a situação deveria ser '{STATUS_DEVELOPMENT}'"]
    return []


def find_version_problems(page: Page, version: str) -> list[str]:
    problems = []
    release_date = page.fields.get(DATE_FIELD, "")
    if not ISO_DATE.match(release_date):
        problems.append(f"o campo '{DATE_FIELD}' precisa estar no formato AAAA-MM-DD")
    else:
        try:
            Date.fromisoformat(release_date)
        except ValueError:
            problems.append(f"o campo '{DATE_FIELD}' não é uma data válida")
    if page.fields.get(STATUS_FIELD) != status_of(version):
        problems.append(f"a situação deveria ser '{status_of(version)}'")
    if not page.fields.get(BASE_FIELD, "").strip():
        problems.append(f"falta o campo '{BASE_FIELD}'")
    return problems


def check_page(page: Page, label: str, expected_title: str, own_problems: list[str]) -> list[str]:
    errors: list[str] = []

    def fail(message: str) -> None:
        errors.append(f"{label}: {message}")

    if page.title != expected_title:
        fail(f"o título deveria ser '# {expected_title}', mas é '# {page.title}'")
    if not page.fields.get(SUMMARY_FIELD, "").strip():
        fail(f"falta o campo '{SUMMARY_FIELD}'")
    for problem in own_problems:
        fail(problem)
    for line in page.stray:
        fail(f"texto fora de uma entrada ('###'): {line.strip()[:MAX_QUOTE_LENGTH]}")

    last_index = -1
    seen: set[str] = set()
    for name, entries in page.sections:
        if name not in SECTIONS:
            fail(f"seção desconhecida '{name}' (use: {', '.join(SECTIONS)})")
            continue
        if name in seen:
            fail(f"seção '{name}' repetida")
        seen.add(name)
        index = SECTIONS.index(name)
        if index < last_index:
            fail(f"seção '{name}' fora da ordem ({', '.join(SECTIONS)})")
        last_index = max(last_index, index)
        if not entries:
            fail(f"a seção '{name}' está vazia")
        for entry in entries:
            if not entry.title:
                fail(f"entrada sem título em '{name}'")
            if not entry.body.strip():
                fail(f"a entrada '{entry.title}' está sem texto")
            if name in USER_SECTIONS and not USER_LINE.search(entry.body):
                fail(f"a entrada '{entry.title}' ({name}) precisa da linha '**{USER_LINE_LABEL}:**'")
    return errors


def version_pages(root: Path) -> list[Path]:
    folder = root / RELEASES_DIR
    return sorted(
        (p for p in folder.glob("*.md") if p.name not in ("README.md", UNRELEASED_FILE)),
        key=lambda p: p.name,
    )


def sorted_versions(root: Path) -> list[str]:
    names = [p.stem for p in version_pages(root) if VERSION.match(p.stem)]
    return sorted(names, key=version_key, reverse=True)


def find_prereleases(root: Path, version: str) -> list[str]:
    return [name for name in sorted_versions(root) if name.startswith(f"{version}-")]


def read_version_page(root: Path, version: str) -> Page:
    return parse(read(root / RELEASES_DIR / f"{version}.md"))


def has_entries(page: Page) -> bool:
    return any(entries for _, entries in page.sections)


def read_user_line(entry: Entry) -> str | None:
    match = USER_LINE.search(entry.body)
    if match is None:
        return None
    line = " ".join(match[1].split())
    return None if HIDDEN_LINE.match(line) else line[0].upper() + line[1:]


def read_user_lines(page: Page, section: str) -> list[str]:
    entries = [entry for name, found in page.sections if name == section for entry in found]
    return [line for line in map(read_user_line, entries) if line is not None]


def sections_with_user_lines(page: Page) -> list[str]:
    return [section for section in USER_SECTIONS if read_user_lines(page, section)]


def counts_cell(page: Page) -> str:
    counts = [f"{name}: {len(entries)}" for name, entries in page.sections if entries and name in SECTIONS]
    ordered = sorted(counts, key=lambda c: SECTIONS.index(c.split(":")[0]))
    return "<br>".join(ordered) if ordered else EMPTY_CELL


def table_cell(text: str) -> str:
    return " ".join(text.split()).replace("|", "\\|")


def build_index(root: Path) -> str:
    rows: list[str] = []
    unreleased = parse(read(root / RELEASES_DIR / UNRELEASED_FILE))
    rows.append(
        f"| [{UNRELEASED_TITLE}](docs/releases/{UNRELEASED_FILE}) | {EMPTY_CELL} | {STATUS_DEVELOPMENT} | "
        f"{table_cell(unreleased.fields.get(SUMMARY_FIELD, ''))} | {counts_cell(unreleased)} |"
    )
    for version in sorted_versions(root):
        page = read_version_page(root, version)
        iso = page.fields.get(DATE_FIELD, "")
        shown = f"{iso[8:10]}/{iso[5:7]}/{iso[0:4]}" if ISO_DATE.match(iso) else iso
        rows.append(
            f"| [{version}](docs/releases/{version}.md) | {shown} | {page.fields.get(STATUS_FIELD, '')} | "
            f"{table_cell(page.fields.get(SUMMARY_FIELD, ''))} | {counts_cell(page)} |"
        )
    return INDEX_HEADER + "\n".join(rows) + "\n" + INDEX_FOOTER


def check(root: Path) -> list[str]:
    errors: list[str] = []
    unreleased_path = root / RELEASES_DIR / UNRELEASED_FILE
    if not unreleased_path.exists():
        return [f"{RELEASES_DIR / UNRELEASED_FILE}: o arquivo não existe"]
    unreleased = parse(read(unreleased_path))
    unreleased_label = f"{RELEASES_DIR}/{UNRELEASED_FILE}"
    errors += check_page(unreleased, unreleased_label, UNRELEASED_TITLE, find_unreleased_problems(unreleased))
    for path in version_pages(root):
        label = f"{RELEASES_DIR}/{path.name}"
        if not VERSION.match(path.stem):
            errors.append(f"{label}: o nome não é uma versão (X.Y.Z ou X.Y.Z-sufixo)")
            continue
        page = parse(read(path))
        errors += check_page(page, label, path.stem, find_version_problems(page, path.stem))
    index_path = root / INDEX_FILE
    if not errors:
        if not index_path.exists() or read(index_path) != build_index(root):
            errors.append(f"{INDEX_FILE}: fora de sincronia com as páginas; rode `just changelog-index`")
    return errors


def write_index(root: Path) -> None:
    write(root / INDEX_FILE, build_index(root))


def rewrite_version_text(text: str, pattern: str, version: str) -> str | None:
    new_text, count = re.subn(pattern, rf"\g<1>{version}\g<3>", text, count=1)
    return new_text if count else None


def render_version_page(version: str, fields: dict[str, str], sections: list[tuple[str, list[Entry]]]) -> str:
    blocks = [f"# {version}", "\n".join(f"- **{name}:** {value}" for name, value in fields.items())]
    for name in SECTIONS:
        for section_name, entries in sections:
            if section_name == name and entries:
                blocks.append(f"## {name}")
                blocks += [f"### {entry.title}\n\n{entry.body}" for entry in entries]
    return "\n\n".join(blocks) + "\n"


def names_only_the_version(text: str, version: str) -> bool:
    other_text, count = re.subn(rf"(?<![\w.])v{re.escape(version)}(?!-|\w|\.\d)", "", text)
    other_links = set(VERSION_IN_THE_TEXT_OF_A_LINK.findall(text)) - {version}
    return count > 0 and not other_links and VERSION_IN_AN_ADDRESS.search(other_text) is None


def describe_page_of_another_version(page: str, version: str) -> str:
    return f"{page}: não cita a v{version}, ou cita também outra versão; troque nele a versão atual"


def find_pages_of_another_version(root: Path) -> list[str]:
    closed = sorted_versions(root)
    if not closed:
        return []
    return [
        describe_page_of_another_version(page, closed[0])
        for page in PAGES_THAT_NAME_THE_LATEST_VERSION
        if not (root / page).is_file() or not names_only_the_version(read(root / page), closed[0])
    ]


def write_the_version_of_the_bugs(root: Path, version: str) -> None:
    for path in sorted((root / BUGS_DIR).glob("*.md")):
        text = read(path)
        new_text = BUG_WITHOUT_A_VERSION.sub(rf"\1 `{version}`", text)
        if new_text != text:
            write(path, new_text)


def describe_invalid_version(version: str) -> str:
    return f"'{version}' não é uma versão válida (X.Y.Z ou X.Y.Z-sufixo)"


def find_final_text_problems(unreleased: Page, version: str, existing: list[str]) -> list[str]:
    shown = sections_with_user_lines(unreleased)
    if not shown:
        return [
            f"a versão final {version} precisa do texto dela em docs/releases/{UNRELEASED_FILE}: o '{SUMMARY_FIELD}', que "
            f"apresenta o projeto, e uma linha '**{USER_LINE_LABEL}:**' que apareça na release, em "
            f"{', '.join(USER_SECTIONS)}, para cada coisa que ela traz. Nada é copiado dos pré-lançamentos"
        ]
    if any(status_of(name) == STATUS_RELEASED for name in existing):
        return []
    return [
        f"a {version} é a primeira versão final, e não há outra antes dela para comparar: em '{section}', comece cada linha "
        f"'**{USER_LINE_LABEL}:**' por 'não aparece, porque' e diga o motivo"
        for section in shown
        if section in SECTIONS_THAT_NEED_A_FINAL_VERSION_BEFORE
    ]


def release(root: Path, version: str, release_date: str) -> list[str]:
    if not VERSION.match(version):
        return [describe_invalid_version(version)]
    if not ISO_DATE.match(release_date):
        return [f"'{release_date}' não é uma data AAAA-MM-DD"]
    problems = check(root)
    if problems:
        return ["a conferência reprovou; corrija antes de fechar a versão:", *problems]
    existing = sorted_versions(root)
    if version in existing:
        return [f"a versão {version} já existe em docs/releases"]
    if existing and version_key(version) <= version_key(existing[0]):
        return [f"a versão {version} não é maior que a última ({existing[0]})"]

    unreleased = parse(read(root / RELEASES_DIR / UNRELEASED_FILE))
    if find_prereleases(root, version):
        problems = find_final_text_problems(unreleased, version, existing)
        if problems:
            return problems
    if not has_entries(unreleased):
        return [f"não há mudanças em docs/releases/{UNRELEASED_FILE} para fechar"]
    summary = unreleased.fields[SUMMARY_FIELD]
    if summary == NO_CHANGES_SUMMARY:
        return [f"escreva o '{SUMMARY_FIELD}' do {UNRELEASED_FILE} antes de fechar a versão"]

    cargo_toml = root / "Cargo.toml"
    cargo_lock = root / "Cargo.lock"
    new_toml = rewrite_version_text(
        read(cargo_toml), r'(\[workspace\.package\][^\[]*?\nversion = ")([^"]+)(")', version
    )
    new_lock = rewrite_version_text(read(cargo_lock), r'(name = "wlbr"\nversion = ")([^"]+)(")', version)
    if new_toml is None or new_lock is None:
        return ["não encontrei a versão do workspace em Cargo.toml ou do wlbr em Cargo.lock"]

    base = f"[{existing[0]}]({existing[0]}.md)" if existing else "primeira versão do projeto"
    fields = {
        DATE_FIELD: release_date,
        STATUS_FIELD: status_of(version),
        SUMMARY_FIELD: summary,
        BASE_FIELD: base,
    }
    page = render_version_page(version, fields, unreleased.sections)

    write(root / RELEASES_DIR / f"{version}.md", page)
    write(root / RELEASES_DIR / UNRELEASED_FILE, UNRELEASED_TEMPLATE)
    write(cargo_toml, new_toml)
    write(cargo_lock, new_lock)
    write_the_version_of_the_bugs(root, version)
    write_index(root)
    return check(root)


def run_index(arguments: argparse.Namespace) -> int:
    write_index(arguments.root)
    print(f"{INDEX_FILE} atualizado")
    return os.EX_OK


def run_check(arguments: argparse.Namespace) -> int:
    errors = [*check(arguments.root), *find_pages_of_another_version(arguments.root)]
    if errors:
        print("Changelog recusado (veja docs/releases/README.md):", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return PROBLEMS_FOUND
    print("changelog ok")
    return os.EX_OK


def run_release(arguments: argparse.Namespace) -> int:
    errors = release(arguments.root, arguments.version, arguments.date)
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return PROBLEMS_FOUND
    print(
        f"versão {arguments.version} fechada: página criada, {UNRELEASED_FILE} zerado, registro de bugs com o número e "
        f"índice refeito. Falta trocar a versão em {' e '.join(PAGES_THAT_NAME_THE_LATEST_VERSION)}"
    )
    return os.EX_OK


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="changelog")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("index").set_defaults(run=run_index)
    commands.add_parser("check").set_defaults(run=run_check)
    release_parser = commands.add_parser("release")
    release_parser.set_defaults(run=run_release)
    release_parser.add_argument("version")
    release_parser.add_argument("--date", default=Date.today().isoformat())
    arguments = parser.parse_args(argv[1:])
    return arguments.run(arguments)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
