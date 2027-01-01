from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from changelog import (
    BUGS_DIR,
    PAGES_THAT_NAME_THE_LATEST_VERSION,
    PROBLEMS_FOUND,
    RELEASES_DIR,
    UNRELEASED_FILE,
    VERSION,
    describe_invalid_version,
    describe_page_of_another_version,
    has_entries,
    names_only_the_version,
    parse,
)

TAG_PREFIX = "v"
TAG_REF_PREFIX = "refs/tags/"
MAIN_REF = "refs/remotes/origin/main"
CARGO_FILE = "Cargo.toml"
BUG_WITHOUT_A_KNOWN_VERSION = re.compile(r"^- \*\*Versão:\*\*(?! (?:`\d[^`\s]*`|não há)$)", re.MULTILINE)
BUGS_GUIDE = (BUGS_DIR / "README.md").as_posix()


class GitFailed(Exception):
    pass


def run_git(root: Path, *arguments: str) -> str:
    result = subprocess.run(
        ["git", "-C", str(root), *arguments],
        stdin=subprocess.DEVNULL,
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    )
    if result.returncode != os.EX_OK:
        raise GitFailed(result.stderr.strip())
    return result.stdout


def find_commit(root: Path, name: str) -> str:
    return run_git(root, "rev-parse", "--verify", "--end-of-options", f"{name}^{{commit}}").strip()


def read_at(root: Path, commit: str, path: str) -> str:
    return run_git(root, "show", f"{commit}:{path}")


def exists_at(root: Path, commit: str, path: str) -> bool:
    return bool(run_git(root, "ls-tree", "--name-only", commit, "--", path))


def find_bugs_without_a_version(root: Path, commit: str) -> list[str]:
    names = run_git(root, "ls-tree", "-z", "--name-only", commit, "--", f"{BUGS_DIR.as_posix()}/")
    pages = [name for name in names.split("\0") if name and name != BUGS_GUIDE]
    return [page for page in pages if BUG_WITHOUT_A_KNOWN_VERSION.search(read_at(root, commit, page))]


def find_pages_of_another_version(root: Path, commit: str, version: str) -> list[str]:
    return [
        page
        for page in PAGES_THAT_NAME_THE_LATEST_VERSION
        if not exists_at(root, commit, page) or not names_only_the_version(read_at(root, commit, page), version)
    ]


def is_shallow(root: Path) -> bool:
    return run_git(root, "rev-parse", "--is-shallow-repository").strip() == "true"


def is_in_main(root: Path, commit: str) -> bool:
    return not run_git(root, "rev-list", "--max-count=1", f"{MAIN_REF}..{commit}")


def find_problems(root: Path, version: str, commit: str) -> list[str]:
    if is_shallow(root):
        return ["este clone não tem o histórico inteiro: rode `git fetch --unshallow`"]
    problems = []
    if not is_in_main(root, commit):
        problems.append("o commit não está na main do GitHub: faça o merge da versão e rode `git fetch`")
    cargo_version = tomllib.loads(read_at(root, commit, CARGO_FILE))["workspace"]["package"]["version"]
    if cargo_version != version:
        problems.append(f"o {CARGO_FILE} desse commit está na versão {cargo_version}")
    page_path = (RELEASES_DIR / f"{version}.md").as_posix()
    if not exists_at(root, commit, page_path):
        problems.append(f"falta {page_path} nesse commit: feche a versão com `just release {version}`")
    unreleased_path = (RELEASES_DIR / UNRELEASED_FILE).as_posix()
    if has_entries(parse(read_at(root, commit, unreleased_path))):
        problems.append(f"o {unreleased_path} desse commit já tem mudanças que não estão na página da versão")
    for page in find_bugs_without_a_version(root, commit):
        problems.append(
            f"{page} tem um bug sem o número da versão nesse commit: se o conserto sai na {version}, ponha o número; se "
            "entrou depois de fechá-la, passe o commit que a fechou"
        )
    for page in find_pages_of_another_version(root, commit, version):
        problems.append(describe_page_of_another_version(page, version))
    return problems


def create_tag(root: Path, version: str, commit_name: str) -> list[str]:
    if not VERSION.match(version):
        return [describe_invalid_version(version)]
    tag = f"{TAG_PREFIX}{version}"
    if run_git(root, "tag", "--list", tag):
        return [f"a tag {tag} já existe"]
    commit = find_commit(root, commit_name)
    problems = find_problems(root, version, commit)
    if not problems:
        run_git(root, "tag", "--sign", "--message", f"Versão {version}", tag, commit)
    return problems


def check_tag(root: Path, tag: str) -> list[str]:
    version = tag.removeprefix(TAG_PREFIX)
    if version == tag or not VERSION.match(version):
        return [f"'{tag}' não é uma tag de versão ({TAG_PREFIX}X.Y.Z ou {TAG_PREFIX}X.Y.Z-sufixo)"]
    return find_problems(root, version, find_commit(root, f"{TAG_REF_PREFIX}{tag}"))


def run_create(arguments: argparse.Namespace) -> int:
    problems = create_tag(arguments.root, arguments.version, arguments.commit)
    if problems:
        return refuse(problems)
    tag = f"{TAG_PREFIX}{arguments.version}"
    print(f"tag {tag} criada e assinada, só neste computador. Para publicar: git push origin {tag}")
    return os.EX_OK


def run_check(arguments: argparse.Namespace) -> int:
    problems = check_tag(arguments.root, arguments.tag)
    if problems:
        return refuse(problems)
    print(f"a tag {arguments.tag} bate com a versão")
    return os.EX_OK


def refuse(problems: list[str]) -> int:
    print("Tag recusada (veja docs/releases/README.md):", file=sys.stderr)
    for problem in problems:
        print(f"  - {problem}", file=sys.stderr)
    return PROBLEMS_FOUND


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="release_tag")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    commands = parser.add_subparsers(dest="command", required=True)
    create_parser = commands.add_parser("create")
    create_parser.set_defaults(run=run_create)
    create_parser.add_argument("version")
    create_parser.add_argument("--commit", default="HEAD")
    check_parser = commands.add_parser("check")
    check_parser.set_defaults(run=run_check)
    check_parser.add_argument("tag")
    arguments = parser.parse_args(argv[1:])
    try:
        return arguments.run(arguments)
    except GitFailed as error:
        return refuse([f"o git falhou: {error}"])


if __name__ == "__main__":
    sys.exit(main(sys.argv))
