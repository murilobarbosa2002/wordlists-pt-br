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
        [sys.executable, str(SCRIPT), *(arguments or ["--staged"])],
        cwd=folder,
        env=CLEAN_ENVIRONMENT,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def stage_file(folder, content):
    (folder / "list.txt").write_text(content, encoding="utf-8")
    run_git("add", "list.txt", folder=folder)


def test_parsing_skips_comments_and_blank_lines():
    assert parse_terms("# clientes\n\nAcme Corp  # exemplo\nFlorianópolis\n") == ["acme corp", "florianopolis"]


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


@pytest.mark.parametrize("terms", ["acme\n", "# só comentário\n"])
def test_hook_accepts_a_clean_commit_in_silence(tmp_path, terms):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / "blocked-clients.txt").write_text(terms, encoding="utf-8")
    stage_file(main_folder, "painel administrativo\n")

    result = run_hook(main_folder)

    assert (result.returncode, result.stdout, result.stderr) == (0, "", "")


def test_hook_refuses_an_unknown_argument_instead_of_passing(tmp_path):
    main_folder, _ = create_repository_with_worktree(tmp_path)
    (main_folder / ".git" / "blocked-clients.txt").write_text("acme\n", encoding="utf-8")

    assert run_hook(main_folder, "--mensagem", "x").returncode == 2


def test_hook_warns_without_blocking_when_no_list_exists(tmp_path):
    _, worktree = create_repository_with_worktree(tmp_path)
    stage_file(worktree, "acme\n")

    result = run_hook(worktree)

    assert result.returncode == 0
    assert "aviso" in result.stderr
