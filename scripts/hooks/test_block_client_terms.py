import codecs
import os
import subprocess
import sys
from pathlib import Path

import pytest

from block_client_terms import TERM_FILES, find_blocked, fold, parse_terms

SCRIPT = Path(__file__).parent / "block_client_terms.py"
CLEAN_ENVIRONMENT = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
GIT = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]


def run_git(*arguments, folder):
    return subprocess.run(
        [*GIT, *arguments],
        cwd=folder,
        check=True,
        env=CLEAN_ENVIRONMENT,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def create_repository_with_worktree(base):
    main_folder = base / "main"
    main_folder.mkdir()
    run_git("init", "-q", folder=main_folder)
    run_git("commit", "-q", "--allow-empty", "-m", "inicio", folder=main_folder)
    worktree = base / "worktree"
    run_git("worktree", "add", "-q", "-b", "other", str(worktree), folder=main_folder)
    return main_folder, worktree


def run_hook(folder, *arguments):
    return subprocess.run(
        [sys.executable, "-X", "utf8", str(SCRIPT), *(arguments or ["--staged"])],
        cwd=folder,
        env=CLEAN_ENVIRONMENT,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def stage_file(folder, content, name="list.txt"):
    file = folder / name
    file.parent.mkdir(exist_ok=True)
    file.write_bytes(content if isinstance(content, bytes) else content.encode("utf-8"))
    run_git("add", "--all", folder=folder)


@pytest.fixture
def repository(tmp_path):
    folder, _ = create_repository_with_worktree(tmp_path)
    (folder / ".git" / "blocked-clients.txt").write_text("acme\nFictícia Ação\nZebú\n", encoding="utf-8")
    return folder


def test_parsing_skips_comments_and_blank_lines():
    assert parse_terms("# clientes\n\nAcme Corp  # exemplo\nFlorianópolis\n") == ["acme corp", "florianopolis"]


def test_parsing_skips_a_line_with_only_an_accent():
    assert parse_terms("\u0301\nacme\n") == ["acme"]


def test_ignores_case_and_accents():
    assert fold("Florianópolis") == "florianopolis"
    assert find_blocked("rota /FLORIANOPOLIS/admin", ["florianopolis"]) == ["florianopolis"]


def test_finds_nothing_in_clean_text():
    assert find_blocked("painel administrativo", ["acme"]) == []


def test_reports_each_term_once():
    assert find_blocked("acme e acme e beta", ["beta", "acme"]) == ["acme", "beta"]


def test_hook_blocks_in_a_worktree_without_copying_the_list(tmp_path):
    main_folder, worktree = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / "blocked-clients.txt").write_text("acme\n", encoding="utf-8")
    stage_file(worktree, "rota acme admin\n")

    result = run_hook(worktree)

    assert result.returncode == 1
    assert "acme" in result.stderr


@pytest.mark.parametrize("file_name", ["blocked-clients.txt", "bloqueio-clientes.txt"])
def test_hook_reads_the_new_and_the_old_list_name(tmp_path, file_name):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / file_name).write_text("acme\n", encoding="utf-8")
    stage_file(main_folder, "acme\n")

    assert run_hook(main_folder).returncode == 1


def test_hook_joins_both_lists_when_both_exist(tmp_path):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    for file_name, term in zip(TERM_FILES, ("acme", "beta"), strict=True):
        (main_folder / ".git" / file_name).write_text(f"{term}\n", encoding="utf-8")
    stage_file(main_folder, "acme beta\n")

    result = run_hook(main_folder)

    assert result.returncode == 1
    assert "acme" in result.stderr
    assert "beta" in result.stderr


def test_hook_blocks_a_name_in_the_commit_message(tmp_path):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / "blocked-clients.txt").write_text("acme\n", encoding="utf-8")
    message = tmp_path / "message.txt"
    message.write_text("feat: rota da Acme\n", encoding="utf-8")

    assert run_hook(main_folder, "--message", str(message)).returncode == 1


@pytest.mark.parametrize(
    "content",
    [
        "painel administrativo\n",
        "relatório\n".encode("latin-1"),
        "relatório\n".encode("utf-16"),
        bytes(range(256)) * 20,
    ],
    ids=["utf-8", "latin-1", "utf-16", "binary"],
)
def test_hook_accepts_a_clean_commit_in_silence(repository, content):
    stage_file(repository, content, name="relatório.txt")

    result = run_hook(repository)

    assert (result.returncode, result.stdout, result.stderr) == (0, "", "")


def test_hook_does_not_join_the_names_of_two_files(repository):
    stage_file(repository, "painel\n", name="list-ac")
    stage_file(repository, "painel\n", name="me")

    assert run_hook(repository).returncode == 0


@pytest.mark.parametrize("name", ["acme.txt", "fictícia ação.txt", "fictícia ação/list.txt"])
def test_hook_reads_the_name_of_a_file(repository, name):
    stage_file(repository, "painel\n", name=name)

    assert run_hook(repository).returncode == 1


@pytest.mark.parametrize(
    "content",
    [
        "fictícia ação".encode(),
        "fictícia ação".encode("latin-1"),
        "fictícia ação".encode("utf-16"),
        "fictícia ação".encode("utf-16-be"),
        "ZEBÚ®".encode("latin-1"),
        "“ZEBÚ”".encode("cp1252"),
        "ZEBÚ®".encode("utf-16"),
        b"relat\xf3rio " + "fictícia ação".encode(),
        b"\0\1acme\n",
        b"++acme\n",
        b"a\racme\n",
        b"a\x0cacme\n",
        "a\u2028acme\n".encode(),
        "da Fictícia\nAção mostra\n".encode(),
        "fictícia\u00a0ação\n".encode(),
        "ac\u200bme\n".encode(),
    ],
    ids=[
        "utf-8",
        "latin-1",
        "utf-16",
        "utf-16-be",
        "latin-1-before-a-symbol",
        "windows-1252-in-quotes",
        "utf-16-before-a-symbol",
        "mixed-encodings",
        "null-byte",
        "plus-signs",
        "carriage-return",
        "form-feed",
        "line-separator",
        "split-between-lines",
        "no-break-space",
        "invisible-character",
    ],
)
def test_hook_reads_every_added_byte(repository, content):
    stage_file(repository, content)

    assert run_hook(repository).returncode == 1


@pytest.mark.parametrize(
    "configuration,attributes",
    [
        (("diff.external", "echo"), ""),
        (("diff.custom.textconv", "echo"), "*.txt diff=custom\n"),
        (("color.ui", "always"), "*.txt -diff\n"),
    ],
    ids=["external-diff", "text-conversion", "no-diff-attribute"],
)
def test_hook_does_not_depend_on_how_git_shows_a_change(repository, configuration, attributes):
    run_git("config", *configuration, folder=repository)
    (repository / ".gitattributes").write_text(attributes, encoding="utf-8")
    stage_file(repository, "acme\n")

    assert run_hook(repository).returncode == 1


def test_hook_reads_the_name_of_the_branch(repository):
    run_git("switch", "-q", "-c", "fix/12-rota-da-acme", folder=repository)
    stage_file(repository, "painel\n")

    result = run_hook(repository)

    assert result.returncode == 1
    assert "termo bloqueado no nome da branch" in result.stderr
    assert "no stage" not in result.stderr


def test_hook_says_every_place_where_it_found_a_name(repository):
    run_git("switch", "-q", "-c", "fix/12-rota-da-acme", folder=repository)
    stage_file(repository, "ZEBÚ\n")

    result = run_hook(repository)

    assert result.returncode == 1
    assert "no nome da branch (não imprimo o contexto):\n  - acme\n" in result.stderr
    assert "no stage (não imprimo o contexto):\n  - zebu\n" in result.stderr


def test_hook_reads_the_name_of_an_ignored_submodule(repository):
    submodule = repository / "acme"
    submodule.mkdir()
    run_git("init", "-q", folder=submodule)
    run_git("commit", "-q", "--allow-empty", "-m", "inicio", folder=submodule)
    run_git("config", "diff.ignoreSubmodules", "all", folder=repository)
    stage_file(repository, "painel\n")

    assert run_hook(repository).returncode == 1


def test_hook_reads_the_target_of_a_file_that_becomes_a_link(repository, tmp_path):
    stage_file(repository, "painel\n")
    run_git("commit", "-q", "-m", "inicio", folder=repository)
    target = tmp_path / "target"
    target.write_bytes(b"acme/list.txt")
    blob = run_git("hash-object", "-w", str(target), folder=repository).stdout.strip()
    run_git("update-index", "--cacheinfo", f"120000,{blob},list.txt", folder=repository)

    assert run_hook(repository).returncode == 1


def test_hook_accepts_the_commit_that_removes_a_name(repository):
    stage_file(repository, "acme\npainel\n")
    stage_file(repository, "painel\n", name="acme.txt")
    run_git("commit", "-q", "-m", "inicio", folder=repository)
    (repository / "acme.txt").unlink()
    stage_file(repository, "painel\n")

    assert run_hook(repository).returncode == 0


@pytest.mark.parametrize(
    "terms",
    [
        "Fictícia Ação\n".encode("utf-8-sig"),
        "Fictícia Ação\n".encode("utf-16"),
        "Fictícia Ação\n".encode("latin-1"),
        "Édito\n".encode() + "Fictícia Ação\r\n".encode("utf-16-le"),
        b"outro\n" + "Fictícia Ação\n".encode("utf-8-sig"),
        b"outro\n" + "Fictícia Ação\n".encode("utf-16"),
        codecs.BOM_UTF16_BE + "Fictícia Ação\n".encode("utf-16-be"),
        "Fictícia  Ação\n".encode(),
    ],
    ids=[
        "utf-8-with-mark",
        "utf-16",
        "latin-1",
        "utf-16-after-utf-8",
        "utf-8-mark-in-the-middle",
        "utf-16-mark-in-the-middle",
        "utf-16-be-with-mark",
        "two-spaces",
    ],
)
def test_hook_reads_a_list_in_any_encoding(repository, terms):
    (repository / ".git" / "blocked-clients.txt").write_bytes(terms)
    stage_file(repository, "fictícia ação\n")

    result = run_hook(repository)

    assert result.returncode == 1
    assert "  - ficticia acao\n" in result.stderr


@pytest.mark.parametrize("list_encoding,file_encoding", [("utf-8", "cp1252"), ("cp1252", "utf-8")])
def test_hook_finds_a_name_with_a_curly_quote_in_another_encoding(repository, list_encoding, file_encoding):
    (repository / ".git" / "blocked-clients.txt").write_bytes("D’Zeta\n".encode(list_encoding))
    stage_file(repository, "rota da d’zeta\n".encode(file_encoding))

    assert run_hook(repository).returncode == 1


@pytest.mark.parametrize("encoding", ["utf-8", "latin-1"])
def test_an_accented_word_does_not_become_another_name(repository, encoding):
    (repository / ".git" / "blocked-clients.txt").write_text("Rotaa\nMaia\n", encoding="utf-8")
    stage_file(repository, "rotação de maiúscula\n".encode(encoding))

    assert run_hook(repository).returncode == 0


def test_hook_shows_why_git_failed(repository):
    run_git("config", "diff.orderFile", "missing-order", folder=repository)
    stage_file(repository, "painel\n")

    result = run_hook(repository)

    assert result.returncode == 1
    assert "missing-order" in result.stderr


@pytest.mark.parametrize("message", ["Rota da Fictícia\nAção\n".encode(), "“ZEBÚ”\n".encode("cp1252")])
def test_hook_reads_the_message_like_the_files(repository, tmp_path, message):
    file = tmp_path / "message.txt"
    file.write_bytes(message)

    assert run_hook(repository, "--message", str(file)).returncode == 1


def test_hook_refuses_an_unknown_argument_instead_of_passing(tmp_path):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / "blocked-clients.txt").write_text("acme\n", encoding="utf-8")

    assert run_hook(main_folder, "--mensagem", "x").returncode == 2


def test_hook_warns_when_the_list_has_no_name(repository):
    (repository / ".git" / "blocked-clients.txt").write_text("# só comentário\n", encoding="utf-8")
    stage_file(repository, "acme\n")

    result = run_hook(repository)

    assert result.returncode == 0
    assert "não tem nenhum nome" in result.stderr


def test_hook_warns_without_blocking_when_no_list_exists(tmp_path):
    _, worktree = create_repository_with_worktree(tmp_path)
    stage_file(worktree, "acme\n")

    result = run_hook(worktree)

    assert result.returncode == 0
    assert "aviso" in result.stderr
