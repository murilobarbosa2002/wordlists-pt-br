import codecs
import os
import subprocess
import sys
from pathlib import Path

import pytest

from block_client_terms import TERM_FILES, find_blocked, fold, parse_terms

SCRIPT = Path(__file__).parent / "block_client_terms.py"
CLEAN_ENVIRONMENT = {
    name: value for name, value in os.environ.items() if not name.startswith(("GIT_", "PRE_COMMIT_"))
}
GIT = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]


def run_git(*arguments, folder, environment=None):
    return subprocess.run(
        [*GIT, *arguments],
        cwd=folder,
        check=True,
        env={**CLEAN_ENVIRONMENT, **(environment or {})},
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


def run_hook(folder, *arguments, environment=None):
    return subprocess.run(
        [sys.executable, "-X", "utf8", str(SCRIPT), *(arguments or ["--staged"])],
        cwd=folder,
        env={**CLEAN_ENVIRONMENT, **(environment or {})},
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


def commit_file(folder, content="painel\n", name="list.txt", message="inicio"):
    stage_file(folder, content, name=name)
    run_git("commit", "-q", "--allow-empty", "-m", message, folder=folder)
    return run_git("rev-parse", "--short=8", "HEAD", folder=folder).stdout.strip()


def mark_as_sent(folder):
    run_git("update-ref", "refs/remotes/origin/main", "HEAD", folder=folder)


def run_push_hook(folder, revision="HEAD", name_on_github="refs/heads/fix/12-rota"):
    environment = {
        "PRE_COMMIT_LOCAL_BRANCH": revision,
        "PRE_COMMIT_REMOTE_BRANCH": name_on_github,
        "PRE_COMMIT_REMOTE_NAME": "origin",
    }
    return run_hook(folder, "--push", environment=environment)


def test_push_accepts_clean_commits_in_silence(repository):
    commit_file(repository)

    result = run_push_hook(repository)

    assert (result.returncode, result.stdout, result.stderr) == (0, "", "")


def test_push_says_which_commit_has_the_name(repository):
    commit_file(repository)
    guilty = commit_file(repository, "acme\n")
    commit_file(repository)

    result = run_push_hook(repository)

    assert result.returncode == 1
    assert result.stderr.startswith(f"Envio recusado: termo bloqueado no commit {guilty} (não imprimo o contexto):\n  - acme\n")
    assert result.stderr.count("Envio recusado") == 1


@pytest.mark.parametrize(
    "commit",
    [
        {"content": "fictícia ação\n".encode("utf-16")},
        {"name": "fictícia ação.txt"},
        {"message": "rota da Fictícia\nAção"},
    ],
    ids=["content", "file-name", "message"],
)
def test_push_reads_what_the_commit_hook_reads(repository, commit):
    commit_file(repository, **commit)

    assert run_push_hook(repository).returncode == 1


@pytest.mark.parametrize("role", ["AUTHOR", "COMMITTER"])
@pytest.mark.parametrize("field,value", [("NAME", "Acme"), ("EMAIL", "someone@acme.example")])
def test_push_reads_who_made_the_commit(repository, role, field, value):
    run_git(
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "inicio",
        folder=repository,
        environment={f"GIT_{role}_{field}": value},
    )

    assert run_push_hook(repository).returncode == 1


def test_push_reads_a_commit_that_only_deletes(repository):
    commit_file(repository)
    mark_as_sent(repository)
    run_git("rm", "-q", "list.txt", folder=repository)
    run_git("commit", "-q", "-m", "tira a rota da Acme", folder=repository)

    assert run_push_hook(repository).returncode == 1


def test_push_reads_the_message_of_a_merge_without_conflict(repository):
    commit_file(repository)
    run_git("switch", "-q", "-c", "fix/13-outra", folder=repository)
    commit_file(repository, name="other.txt")
    run_git("switch", "-q", "-", folder=repository)
    run_git("merge", "-q", "--no-ff", "-m", "junta a rota da Acme", "fix/13-outra", folder=repository)

    assert run_push_hook(repository).returncode == 1


def test_push_ignores_what_is_already_on_github(repository):
    commit_file(repository, "acme\n")
    mark_as_sent(repository)
    commit_file(repository, "acme\npainel\n")

    assert run_push_hook(repository).returncode == 0


def test_push_reads_every_local_branch(repository):
    commit_file(repository)
    run_git("switch", "-q", "-c", "fix/13-outra", folder=repository)
    commit_file(repository, "acme\n")
    run_git("switch", "-q", "-", folder=repository)

    assert run_push_hook(repository).returncode == 1


def merge_with_a_conflict(folder, on_this_branch, on_the_other):
    commit_file(folder)
    run_git("switch", "-q", "-c", "fix/13-outra", folder=folder)
    commit_file(folder, on_the_other)
    run_git("switch", "-q", "-", folder=folder)
    commit_file(folder, on_this_branch)
    with pytest.raises(subprocess.CalledProcessError):
        run_git("merge", "-q", "fix/13-outra", folder=folder)


@pytest.mark.parametrize("encoding", ["utf-8", "utf-16"])
def test_push_reads_how_a_merge_conflict_was_solved(repository, encoding):
    merge_with_a_conflict(repository, on_this_branch="nota\n", on_the_other="boleto\n")
    commit_file(repository, "acme\n".encode(encoding))

    assert run_push_hook(repository).returncode == 1


def test_push_accepts_a_merge_that_only_brings_what_is_on_github(repository):
    merge_with_a_conflict(repository, on_this_branch="nota\n", on_the_other="boleto\nacme\n")
    run_git("update-ref", "refs/remotes/origin/main", "fix/13-outra", folder=repository)
    commit_file(repository, "nota\nboleto\nacme\n")

    assert run_push_hook(repository).returncode == 0


def test_push_reads_a_commit_that_is_in_no_branch(repository):
    commit_file(repository)
    lost = commit_file(repository, "acme\n")
    run_git("reset", "-q", "--hard", "HEAD~1", folder=repository)

    assert run_push_hook(repository).returncode == 0
    assert run_push_hook(repository, revision=lost).returncode == 1


def test_push_reads_the_first_commit_even_if_git_hides_it(repository):
    run_git("switch", "-q", "--orphan", "fix/13-outra", folder=repository)
    run_git("config", "log.showRoot", "false", folder=repository)
    commit_file(repository, "acme\n")

    assert run_push_hook(repository).returncode == 1


def test_push_reads_a_message_with_the_wrong_declared_encoding(repository):
    wrong_encoding = ("-c", "i18n.commitEncoding=ISO-8859-1")
    run_git(*wrong_encoding, "commit", "-q", "--allow-empty", "-m", "rota da Fictícia Ação", folder=repository)

    assert run_push_hook(repository).returncode == 1


def test_push_reads_the_commit_that_git_sends_and_not_its_replacement(repository):
    guilty = commit_file(repository, "acme\n")
    clean = run_git("commit-tree", "-m", "limpo", "HEAD~1^{tree}", folder=repository).stdout.strip()
    run_git("replace", guilty, clean, folder=repository)

    assert run_push_hook(repository).returncode == 1


def test_push_reads_the_name_on_github(repository):
    result = run_push_hook(repository, name_on_github="refs/heads/fix/12-rota-da-acme")

    assert result.returncode == 1
    assert "termo bloqueado no nome que a branch ou a tag vai ter no GitHub" in result.stderr


def test_push_does_not_pass_outside_the_push_hook(repository):
    result = run_hook(repository, "--push", environment={"PRE_COMMIT_REMOTE_NAME": "origin"})

    assert result.returncode == 2
    assert "só funciona no hook de push" in result.stderr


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
