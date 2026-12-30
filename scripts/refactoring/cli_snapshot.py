from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from collections.abc import Mapping, Sequence
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[2]
COPIED_FOLDERS = ("vocabulary", "lists/frameworks", "third-party")
SOURCE_FOLDERS = ("vocabulary/sectors", "vocabulary/seeds")
LIST_FOLDERS = (*SOURCE_FOLDERS, "lists/content", "lists/parameters", "lists/frameworks", "lists/combined")
TERMS_ABOVE_EVERY_CUT = 4000
LINES_WITH_TWO_DIGIT_NUMBERS = 12
EXIT_CODES_FILE = "exit-codes.txt"
PROBLEMS_FOUND = 1
URLS = (
    b"https://loja.exemplo/usuarios/alguem@intranet/nota-fiscal?id_pedido=1\n"
    b"https://loja.exemplo/cliente/529.982.247-25/boleto\n"
    b"/painel/relat%F3rio.aspx\n"
    b"uma linha sem URL\n"
)
PROGRAMS = ("wlbr", "wlbr-lists")
CASES = (
    ("wlbr-lists generate", 0),
    ("wlbr-lists generate --check", 0),
    ("wlbr-lists combine --check", 1),
    ("wlbr-lists combine", 0),
    ("wlbr-lists combine --check", 0),
    ("wlbr-lists verify", 0),
    ("wlbr-lists diff --seclists third-party/seclists --list lists/content/directories.txt", 0),
    ("wlbr-lists diff --seclists broken --list lists/content/directories.txt", 0),
    ("wlbr-lists diff --seclists missing --list lists/content/directories.txt", 1),
    ("wlbr-lists diff --seclists broken --list missing.txt", 1),
    ("wlbr target --urls urls.txt --output target.txt", 0),
    ("wlbr target --urls urls.txt --output target.txt", 1),
    ("wlbr target --urls recon --urls urls.txt --host loja.exemplo --max 3 --output from-folder.txt", 0),
    ("wlbr target --output from-stdin.txt", 1),
    ("wlbr target", 2),
    ("wlbr-lists --root large generate", 0),
    ("wlbr-lists --root broken generate --check", 1),
    ("wlbr-lists --root broken combine --check", 1),
    ("wlbr-lists --root broken verify", 1),
    ("wlbr-lists --root missing generate", 1),
    ("wlbr-lists --root missing verify", 1),
    ("wlbr-lists --root empty generate", 1),
    ("wlbr-lists --root empty verify", 1),
    ("wlbr", 2),
    ("wlbr --version", 0),
    ("wlbr --help", 0),
    ("wlbr-lists", 2),
    ("wlbr-lists --help", 0),
    ("wlbr-lists generate --help", 0),
    ("wlbr-lists combine --help", 0),
    ("wlbr-lists verify --help", 0),
    ("wlbr-lists diff --help", 0),
    ("wlbr target --help", 0),
)


def write_file(path: Path, content: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content)


def write_input(folder: Path) -> None:
    for name in COPIED_FOLDERS:
        shutil.copytree(REPOSITORY / name, folder / name)
    for name in LIST_FOLDERS:
        write_file(folder / "broken" / name / "list.txt", b"boleto\n" * LINES_WITH_TWO_DIGIT_NUMBERS + b"\n b")
    write_file(folder / "broken/lists/frameworks/br/latin-1.txt", b"relat\xf3rio\n")
    write_file(folder / "broken/lists/frameworks/br/personal-data.txt", b"alguem@exemplo.com.br\r\n")
    many_terms = "".join(f"termo-{number}\n" for number in range(TERMS_ABOVE_EVERY_CUT)).encode()
    for name in SOURCE_FOLDERS:
        write_file(folder / "large" / name / "list.txt", many_terms)
    (folder / "empty/vocabulary/sectors").mkdir(parents=True)
    write_file(folder / "urls.txt", URLS)
    write_file(folder / "recon/history.txt", URLS.replace(b"loja.exemplo", b"outro.exemplo"))
    write_file(folder / "recon/screen.png", b"\0")


def find_folder_problem(folder: Path) -> str | None:
    if folder.resolve().is_relative_to(REPOSITORY):
        return "grave fora do repositório: o wlbr target recusa escrever dentro dele"
    if folder.exists() and not (folder / EXIT_CODES_FILE).exists():
        return f"{folder} já existe e não é uma gravação: escolha outra pasta"
    return None


def record(
    programs: Mapping[str, Sequence[str]], folder: Path, cases: Sequence[tuple[str, int]] = CASES
) -> list[str]:
    folder_problem = find_folder_problem(folder)
    if folder_problem:
        return [folder_problem]
    if folder.exists():
        shutil.rmtree(folder)
    write_input(folder)
    problems = []
    exit_codes = []
    for number, (command, expected_code) in enumerate(cases, start=1):
        name, *arguments = command.split()
        result = subprocess.run(
            [*programs[name], *arguments], cwd=folder, stdin=subprocess.DEVNULL, capture_output=True
        )
        write_file(folder / f"{number:02}.stdout", result.stdout)
        write_file(folder / f"{number:02}.stderr", result.stderr)
        exit_codes.append(f"{number:02} {result.returncode} {command}\n")
        if result.returncode != expected_code:
            problems.append(f"o caso {number:02} ({command}) saiu com {result.returncode}, e não com {expected_code}")
    write_file(folder / EXIT_CODES_FILE, "".join(exit_codes).encode())
    return problems


def files_in(folder: Path) -> set[Path]:
    return {path.relative_to(folder) for path in folder.rglob("*") if path.is_file()}


def compare(before: Path, after: Path) -> list[str]:
    for folder in (before, after):
        if not (folder / EXIT_CODES_FILE).exists():
            return [f"{folder} não é uma gravação"]
    files_before, files_after = files_in(before), files_in(after)
    differences = [f"sumiu: {path.as_posix()}" for path in sorted(files_before - files_after)]
    differences += [f"apareceu: {path.as_posix()}" for path in sorted(files_after - files_before)]
    differences += [
        f"mudou: {path.as_posix()}"
        for path in sorted(files_before & files_after)
        if (before / path).read_bytes() != (after / path).read_bytes()
    ]
    return differences


def report(problems: list[str], success: str) -> int:
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return PROBLEMS_FOUND
    print(success)
    return os.EX_OK


def run_record(arguments: argparse.Namespace) -> int:
    programs = {}
    for name in PROGRAMS:
        path = arguments.programs.resolve() / name
        found = shutil.which(path)
        if found is None:
            return report([f"não encontrei o programa {path}"], "")
        programs[name] = [found]
    return report(record(programs, arguments.folder), f"{len(CASES)} casos gravados em {arguments.folder}")


def run_compare(arguments: argparse.Namespace) -> int:
    return report(compare(arguments.before, arguments.after), "nada mudou")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="cli_snapshot")
    commands = parser.add_subparsers(dest="command", required=True)
    record_parser = commands.add_parser("record", help="roda os comandos do wlbr e do wlbr-lists e grava tudo o que sai deles")
    record_parser.set_defaults(run=run_record)
    record_parser.add_argument("programs", type=Path, help="pasta com os dois programas compilados")
    record_parser.add_argument("folder", type=Path)
    compare_parser = commands.add_parser("compare", help="mostra o que mudou entre duas gravações")
    compare_parser.set_defaults(run=run_compare)
    compare_parser.add_argument("before", type=Path)
    compare_parser.add_argument("after", type=Path)
    arguments = parser.parse_args(argv[1:])
    return arguments.run(arguments)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
