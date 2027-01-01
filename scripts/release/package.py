from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any

PROBLEMS_FOUND = 1
REPOSITORY = Path(__file__).resolve().parents[2]
PROGRAM = "wlbr"
PROJECT_LICENSE = "LICENSE"
LICENSES_FOLDER = "licenses"
LICENSE_FILE_STARTS = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")
RUST_SOURCES = Path("lib") / "rustlib" / "src" / "rust"
COMPILER_BUILTINS = RUST_SOURCES / "library" / "compiler-builtins"
RUST_NOTICES = (
    Path("share") / "doc" / "rust" / "COPYRIGHT-library.html",
    COMPILER_BUILTINS / "LICENSE.txt",
    COMPILER_BUILTINS / "libm" / "LICENSE.txt",
)
LIBUNWIND_NOTICE = RUST_SOURCES / "src" / "llvm-project" / "libunwind" / "LICENSE.TXT"
MINGW_LICENSES = Path("C:/mingw64/licenses")


@dataclass(frozen=True)
class Platform:
    label: str
    binary: str
    archive_format: str
    library_notices: tuple[Path, ...] = ()
    rust_notices: tuple[Path, ...] = RUST_NOTICES


PLATFORMS = {
    "x86_64-pc-windows-gnu": Platform(
        "windows-x86_64",
        f"{PROGRAM}.exe",
        "zip",
        (
            MINGW_LICENSES / "mingw-w64" / "COPYING.MinGW-w64-runtime.txt",
            MINGW_LICENSES / "winpthreads" / "COPYING",
            MINGW_LICENSES / "gcc" / "COPYING.RUNTIME",
            MINGW_LICENSES / "gcc" / "COPYING3",
        ),
    ),
    "x86_64-unknown-linux-musl": Platform(
        "linux-x86_64",
        PROGRAM,
        "gztar",
        (Path("/usr/share/doc/musl/copyright"),),
        (*RUST_NOTICES, LIBUNWIND_NOTICE),
    ),
}


def find_program(metadata: dict[str, Any]) -> dict[str, Any]:
    return next(package for package in metadata["packages"] if package["name"] == PROGRAM)


def find_linked_packages(metadata: dict[str, Any]) -> list[dict[str, Any]]:
    dependencies = {
        node["id"]: [
            dependency["pkg"]
            for dependency in node["deps"]
            if any(kind["kind"] is None for kind in dependency["dep_kinds"])
        ]
        for node in metadata["resolve"]["nodes"]
    }
    program = find_program(metadata)["id"]
    linked: set[str] = set()
    pending = [program]
    while pending:
        package = pending.pop()
        if package not in linked:
            linked.add(package)
            pending += dependencies[package]
    return [package for package in metadata["packages"] if package["id"] in linked - {program}]


def find_license_files(package: dict[str, Any]) -> list[Path]:
    folder = Path(package["manifest_path"]).parent
    return sorted(
        path for path in folder.rglob("*") if path.is_file() and path.name.upper().startswith(LICENSE_FILE_STARTS)
    )


def find_notices(platform: Platform, sysroot: Path) -> list[Path]:
    return [*(sysroot / path for path in platform.rust_notices), *platform.library_notices]


def find_missing_files(packages: list[dict[str, Any]], files: list[Path]) -> list[str]:
    missing = [
        f"o pacote {package['name']} {package['version']} não traz arquivo de licença"
        for package in packages
        if not find_license_files(package)
    ]
    return missing + [f"falta o arquivo {path}" for path in files if not path.is_file()]


def fill_folder(folder: Path, packages: list[dict[str, Any]], files: list[Path], notices: list[Path]) -> None:
    folder.mkdir()
    for path in files:
        shutil.copy(path, folder)
    licenses = folder / LICENSES_FOLDER
    for package in packages:
        source = Path(package["manifest_path"]).parent
        for path in find_license_files(package):
            destination = licenses / f"{package['name']}-{package['version']}" / path.relative_to(source)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, destination)
    for path in notices:
        destination = licenses / path.parent.name
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy(path, destination)


def run(*command: str) -> str:
    return subprocess.run(
        command, cwd=REPOSITORY, check=True, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, encoding="utf-8"
    ).stdout


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="package")
    parser.add_argument("--target", required=True, choices=PLATFORMS)
    parser.add_argument("--output", required=True, type=Path)
    arguments = parser.parse_args(argv[1:])
    platform = PLATFORMS[arguments.target]

    metadata = json.loads(
        run("cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", arguments.target)
    )
    packages = find_linked_packages(metadata)
    binary = Path(metadata["target_directory"]) / arguments.target / "release" / platform.binary
    files = [binary, REPOSITORY / PROJECT_LICENSE]
    notices = find_notices(platform, Path(run("rustc", "--print", "sysroot").strip()))
    missing = find_missing_files(packages, [*files, *notices])
    if missing:
        for problem in missing:
            print(problem, file=sys.stderr)
        return PROBLEMS_FOUND

    name = f"{PROGRAM}-{find_program(metadata)['version']}-{platform.label}"
    arguments.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temporary:
        fill_folder(Path(temporary) / name, packages, files, notices)
        archive = shutil.make_archive(
            str(arguments.output.resolve() / name),
            platform.archive_format,
            root_dir=temporary,
            base_dir=name,
            owner="root",
            group="root",
        )
    print(f"{Path(archive).name}: {len(packages)} pacotes de terceiros, com as licenças")
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
