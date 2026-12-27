from pathlib import Path

import pytest
from package import (
    fill_folder,
    find_license_files,
    find_linked_packages,
    find_missing_files,
    main,
)


def make_package(folder, name, files=("LICENSE-MIT",)):
    package_folder = folder / name
    package_folder.mkdir(parents=True)
    (package_folder / "Cargo.toml").write_text("", encoding="utf-8")
    for file in files:
        (package_folder / file).write_text(f"{file} de {name}", encoding="utf-8")
    return {"id": f"id-{name}", "name": name, "version": "1.2.3", "manifest_path": str(package_folder / "Cargo.toml")}


def make_metadata(packages, dependencies):
    nodes = [
        {
            "id": f"id-{name}",
            "deps": [
                {"pkg": f"id-{dependency}", "dep_kinds": [{"kind": kind} for kind in kinds]}
                for dependency, kinds in dependencies.get(name, {}).items()
            ],
        }
        for name in [package["name"] for package in packages]
    ]
    return {"packages": packages, "resolve": {"nodes": nodes}}


def names(packages):
    return [package["name"] for package in packages]


def test_only_what_goes_in_the_binary_is_linked(tmp_path):
    packages = [make_package(tmp_path, name) for name in ("direct", "indirect", "only-tests", "only-build", "both", "wlbr")]
    metadata = make_metadata(
        packages,
        {
            "wlbr": {"direct": [None], "only-tests": ["dev"], "only-build": ["build"], "both": ["dev", None]},
            "direct": {"indirect": [None]},
            "only-tests": {"indirect": [None]},
        },
    )
    assert names(find_linked_packages(metadata)) == ["direct", "indirect", "both"]


def test_packages_that_depend_on_each_other_are_listed_once(tmp_path):
    packages = [make_package(tmp_path, name) for name in ("a", "b", "wlbr")]
    metadata = make_metadata(packages, {"wlbr": {"a": [None], "b": [None]}, "a": {"b": [None]}, "b": {"a": [None]}})
    assert names(find_linked_packages(metadata)) == ["a", "b"]


def test_every_kind_of_license_file_is_found(tmp_path):
    files = ("COPYING", "Copyright.txt", "LICENSE-APACHE", "NOTICE", "UNLICENSE", "license.md", "licence", "README.md")
    package = make_package(tmp_path, "a", files)
    (tmp_path / "a" / "LICENSES").mkdir()
    assert {path.name for path in find_license_files(package)} == set(files) - {"README.md"}


def test_a_license_in_a_subfolder_keeps_its_place(tmp_path):
    package = make_package(tmp_path, "a")
    tables = tmp_path / "a" / "src" / "tables"
    tables.mkdir(parents=True)
    (tables / "LICENSE-UNICODE").write_text("tabelas", encoding="utf-8")
    (tables / "table.rs").write_text("", encoding="utf-8")
    folder = tmp_path / "wlbr-0.1.0"
    fill_folder(folder, [package], [], [])
    found = {path.relative_to(folder).as_posix() for path in folder.rglob("*") if path.is_file()}
    assert found == {"licenses/a-1.2.3/LICENSE-MIT", "licenses/a-1.2.3/src/tables/LICENSE-UNICODE"}


def test_a_package_without_a_license_and_a_missing_file_are_said(tmp_path):
    packages = [make_package(tmp_path, "with"), make_package(tmp_path, "without", files=())]
    existing = tmp_path / "with" / "Cargo.toml"
    assert find_missing_files(packages, [existing, tmp_path / "wlbr"]) == [
        "o pacote without 1.2.3 não traz arquivo de licença",
        f"falta o arquivo {tmp_path / 'wlbr'}",
    ]
    assert find_missing_files(packages[:1], [existing]) == []


def test_the_folder_has_the_binary_and_every_license(tmp_path):
    packages = [make_package(tmp_path, "a", ("LICENSE-MIT", "NOTICE", "src.rs")), make_package(tmp_path, "b")]
    binary = tmp_path / "wlbr.exe"
    binary.write_bytes(b"binary")
    library_notice = tmp_path / "musl" / "copyright"
    library_notice.parent.mkdir()
    library_notice.write_text("aviso", encoding="utf-8")
    folder = tmp_path / "wlbr-0.1.0"
    fill_folder(folder, packages, [binary], [library_notice])
    found = {path.relative_to(folder).as_posix(): path.read_bytes() for path in folder.rglob("*") if path.is_file()}
    assert found == {
        "wlbr.exe": b"binary",
        "licenses/a-1.2.3/LICENSE-MIT": b"LICENSE-MIT de a",
        "licenses/a-1.2.3/NOTICE": b"NOTICE de a",
        "licenses/b-1.2.3/LICENSE-MIT": b"LICENSE-MIT de b",
        "licenses/musl/copyright": b"aviso",
    }


def test_two_notices_of_the_same_library_go_side_by_side(tmp_path):
    gcc = tmp_path / "gcc"
    gcc.mkdir()
    notices = [gcc / "COPYING.RUNTIME", gcc / "COPYING3"]
    for path in notices:
        path.write_text(path.name, encoding="utf-8")
    folder = tmp_path / "wlbr-0.1.0"
    fill_folder(folder, [], [], notices)
    assert sorted(path.name for path in (folder / "licenses" / "gcc").iterdir()) == ["COPYING.RUNTIME", "COPYING3"]


def test_an_unknown_target_is_a_usage_error(tmp_path, capsys):
    with pytest.raises(SystemExit) as error:
        main(["package", "--target", "aarch64-apple-darwin", "--output", str(Path(tmp_path) / "dist")])
    assert error.value.code == 2
    assert "aarch64-apple-darwin" in capsys.readouterr().err
    assert not (tmp_path / "dist").exists()
