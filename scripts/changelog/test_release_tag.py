import os
import subprocess

import pytest
from changelog import PAGES_THAT_NAME_THE_LATEST_VERSION, describe_page_of_another_version, release
from release_tag import check_tag, create_tag, main
from test_changelog import UNRELEASED, make_project


@pytest.fixture(scope="session")
def signing_key(tmp_path_factory):
    key = tmp_path_factory.mktemp("keys") / "signing_key"
    subprocess.run(
        ["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", str(key)],
        check=True,
        stdin=subprocess.DEVNULL,
        capture_output=True,
    )
    return key


@pytest.fixture(autouse=True)
def git_without_the_real_repository(tmp_path_factory, monkeypatch):
    for name in list(os.environ):
        if name.startswith(("GIT_", "PRE_COMMIT_")):
            monkeypatch.delenv(name)
    empty_config = tmp_path_factory.mktemp("config") / "gitconfig"
    empty_config.write_text("", encoding="utf-8")
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", str(empty_config))
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")


def git(folder, *arguments):
    result = subprocess.run(
        ["git", *arguments],
        cwd=folder,
        check=True,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        encoding="utf-8",
    )
    return result.stdout.strip()


def commit_all(root):
    git(root, "add", "--all")
    git(root, "-c", "commit.gpgsign=false", "commit", "--quiet", "--message", "commit de teste")
    return git(root, "rev-parse", "HEAD")


def set_main_on_github(root, commit="HEAD"):
    git(root, "update-ref", "refs/remotes/origin/main", commit)


def write_the_latest_version(root, version):
    for page in PAGES_THAT_NAME_THE_LATEST_VERSION:
        path = root / page
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"A atual: https://github.com/a/b/releases/tag/v{version}.\n", encoding="utf-8")


def make_repository(folder, signing_key, version="0.1.0"):
    root = make_project(folder)
    write_the_latest_version(root, version)
    git(root, "init", "--quiet", "--initial-branch", "main")
    for name, value in {
        "user.name": "t",
        "user.email": "t@t",
        "gpg.format": "ssh",
        "user.signingkey": str(signing_key),
        "core.autocrlf": "false",
    }.items():
        git(root, "config", name, value)
    return root


@pytest.fixture
def closed(tmp_path, signing_key):
    root = make_repository(tmp_path / "project", signing_key)
    assert release(root, "0.1.0", "2026-12-20") == []
    commit_all(root)
    set_main_on_github(root)
    return root


def add_a_change(root):
    (root / "docs/releases/unreleased.md").write_text(UNRELEASED, encoding="utf-8")


def list_tags(root):
    return git(root, "tag", "--list")


def test_the_tag_is_signed_and_has_a_fixed_text(closed):
    commit = git(closed, "rev-parse", "HEAD")
    assert create_tag(closed, "0.1.0", "HEAD") == []
    header, message = git(closed, "cat-file", "-p", "refs/tags/v0.1.0").split("\n\n", 1)
    assert header.startswith(f"object {commit}\ntype commit\ntag v0.1.0\n")
    assert message.startswith("Versão 0.1.0\n-----BEGIN SSH SIGNATURE-----\n")
    assert check_tag(closed, "v0.1.0") == []


def test_no_tag_is_left_when_it_cannot_be_signed(closed, capsys):
    git(closed, "config", "user.signingkey", str(closed / "missing_key"))
    assert main(["release_tag", "--root", str(closed), "create", "0.1.0"]) == 1
    assert "o git falhou: " in capsys.readouterr().err
    assert list_tags(closed) == ""


def test_a_prerelease_gets_its_tag(tmp_path, signing_key):
    root = make_repository(tmp_path / "project", signing_key, "0.1.0-rc.0")
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    commit_all(root)
    set_main_on_github(root)
    assert create_tag(root, "0.1.0-rc.0", "HEAD") == []
    assert list_tags(root) == "v0.1.0-rc.0"


def test_a_commit_outside_main_is_refused(tmp_path, signing_key):
    root = make_repository(tmp_path / "project", signing_key)
    commit_all(root)
    set_main_on_github(root)
    assert release(root, "0.1.0", "2026-12-20") == []
    commit_all(root)
    expected = ["o commit não está na main do GitHub: faça o merge da versão e rode `git fetch`"]
    assert create_tag(root, "0.1.0", "HEAD") == expected
    assert list_tags(root) == ""


def test_a_main_that_cannot_be_read_is_not_taken_as_a_commit_outside_it(closed, capsys):
    git(closed, "update-ref", "-d", "refs/remotes/origin/main")
    assert main(["release_tag", "--root", str(closed), "create", "0.1.0"]) == 1
    error = capsys.readouterr().err
    assert "o git falhou: " in error and "não está na" not in error
    assert list_tags(closed) == ""


@pytest.mark.parametrize("impostor", ["refs/heads/origin/main", "refs/tags/origin/main"])
def test_another_reference_called_origin_main_does_not_pass_for_it(closed, impostor):
    git(closed, "commit", "--quiet", "--allow-empty", "--no-gpg-sign", "--message", "fora da main")
    git(closed, "update-ref", impostor, "HEAD")
    expected = ["o commit não está na main do GitHub: faça o merge da versão e rode `git fetch`"]
    assert create_tag(closed, "0.1.0", "HEAD") == expected


def test_a_shallow_clone_is_not_taken_as_a_commit_outside_main(closed):
    (closed / ".git" / "shallow").write_text(git(closed, "rev-parse", "HEAD") + "\n", encoding="utf-8")
    expected = ["este clone não tem o histórico inteiro: rode `git fetch --unshallow`"]
    assert create_tag(closed, "0.1.0", "HEAD") == expected
    assert list_tags(closed) == ""


def test_every_mismatch_with_the_version_is_said_in_order(closed):
    add_a_change(closed)
    commit_all(closed)
    set_main_on_github(closed)
    assert create_tag(closed, "0.2.0", "HEAD") == [
        "o Cargo.toml desse commit está na versão 0.1.0",
        "falta docs/releases/0.2.0.md nesse commit: feche a versão com `just release 0.2.0`",
        "o docs/releases/unreleased.md desse commit já tem mudanças que não estão na página da versão",
        *(describe_page_of_another_version(page, "0.2.0") for page in PAGES_THAT_NAME_THE_LATEST_VERSION),
    ]
    assert list_tags(closed) == ""


def test_the_commit_that_closed_the_version_still_gets_the_tag_after_new_changes(closed):
    closing_commit = git(closed, "rev-parse", "HEAD")
    add_a_change(closed)
    commit_all(closed)
    set_main_on_github(closed)
    assert create_tag(closed, "0.1.0", closing_commit) == []
    assert git(closed, "rev-parse", "v0.1.0^{commit}") == closing_commit


def test_the_commit_decides_and_not_what_is_open_in_the_folder(closed):
    (closed / "Cargo.toml").write_text("", encoding="utf-8")
    (closed / "docs/releases/0.1.0.md").unlink()
    add_a_change(closed)
    assert create_tag(closed, "0.1.0", "HEAD") == []


@pytest.mark.parametrize(
    "line", [" ainda não lançada", " `0.0.9`, e a outra parte ainda não\n  lançada", " Ainda não lançada", ""]
)
def test_a_bug_without_a_version_is_refused(closed, line):
    bugs = closed / "docs/bugs"
    bugs.mkdir()
    (bugs / "README.md").write_text('- **Versão:** `X.Y.Z` ou "ainda não lançada"\n', encoding="utf-8")
    known = "- **Versão:** `0.1.0-rc.0`\n\nEla ainda não lançada.\n\n- **Versão:** não há\n"
    (bugs / "ção.md").write_text(known, encoding="utf-8")
    (bugs / "lists.md").write_text(f"{known}- **Versão:**{line}\n", encoding="utf-8")
    commit_all(closed)
    set_main_on_github(closed)
    assert create_tag(closed, "0.1.0", "HEAD") == [
        "docs/bugs/lists.md tem um bug sem o número da versão nesse commit: se o conserto sai na 0.1.0, ponha o número; "
        "se entrou depois de fechá-la, passe o commit que a fechou"
    ]
    assert list_tags(closed) == ""


def test_a_page_of_another_version_is_refused(closed):
    readme, guide = PAGES_THAT_NAME_THE_LATEST_VERSION
    (closed / readme).write_text("A atual é a v0.1.0-rc.4.\n", encoding="utf-8")
    (closed / guide).unlink()
    commit_all(closed)
    set_main_on_github(closed)
    assert create_tag(closed, "0.1.0", "HEAD") == [
        describe_page_of_another_version(page, "0.1.0") for page in (readme, guide)
    ]
    assert list_tags(closed) == ""


def test_an_existing_tag_is_not_replaced(closed):
    assert create_tag(closed, "0.1.0", "HEAD") == []
    before = git(closed, "rev-parse", "refs/tags/v0.1.0")
    assert create_tag(closed, "0.1.0", "HEAD") == ["a tag v0.1.0 já existe"]
    assert git(closed, "rev-parse", "refs/tags/v0.1.0") == before


def test_check_finds_a_tag_made_by_hand_on_the_wrong_commit(closed):
    add_a_change(closed)
    commit_all(closed)
    git(closed, "tag", "v0.1.0")
    assert check_tag(closed, "v0.1.0") == [
        "o commit não está na main do GitHub: faça o merge da versão e rode `git fetch`",
        "o docs/releases/unreleased.md desse commit já tem mudanças que não estão na página da versão",
    ]


def test_check_does_not_take_a_branch_for_the_tag(closed, capsys):
    git(closed, "branch", "v0.1.0")
    assert main(["release_tag", "--root", str(closed), "check", "v0.1.0"]) == 1
    assert "o git falhou: " in capsys.readouterr().err


@pytest.mark.parametrize("tag", ["0.1.0", "v0.1", "vabc", "V0.1.0", "vv0.1.0", ""])
def test_check_refuses_a_name_that_is_not_of_a_version(closed, tag):
    assert check_tag(closed, tag) == [f"'{tag}' não é uma tag de versão (vX.Y.Z ou vX.Y.Z-sufixo)"]


@pytest.mark.parametrize("version", ["v0.1.0", "abc", "0.1"])
def test_create_refuses_what_is_not_a_version(closed, version):
    assert create_tag(closed, version, "HEAD") == [f"'{version}' não é uma versão válida (X.Y.Z ou X.Y.Z-sufixo)"]
    assert list_tags(closed) == ""


def test_the_commands_say_what_they_did(closed, capsys):
    root = ["release_tag", "--root", str(closed)]
    assert main([*root, "check", "v0.1.0"]) == 1
    refused = capsys.readouterr()
    assert refused.out == "" and refused.err.startswith("Tag recusada (veja docs/releases/README.md):\n  - o git falhou: ")
    assert main([*root, "create", "0.1.0"]) == 0
    created = "tag v0.1.0 criada e assinada, só neste computador. Para publicar: git push origin v0.1.0\n"
    assert capsys.readouterr().out == created
    assert main([*root, "check", "v0.1.0"]) == 0
    assert capsys.readouterr().out == "a tag v0.1.0 bate com a versão\n"
