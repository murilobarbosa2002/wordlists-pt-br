import json
import os
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import pytest

from check_flow import (
    PullRequest,
    find_branch_problems,
    find_issue_problems,
    find_push_problems,
    find_text_problems,
    find_title_problems,
    read_closed_issue,
)

SCRIPT = Path(__file__).parent / "check_flow.py"
OPEN_ISSUE = {"title": "fix(listas): corrige o plural", "state": "open"}
ISSUE_PATH = "/repos/owner/project/issues/42"
VALID_PULL_REQUEST = {
    "title": "fix(listas): corrige o plural",
    "body": "Closes #42\r\n\r\n## O que muda\r\n",
    "branch": "fix/42-plural-errado",
    "author": "someone",
    "head_repository": "owner/project",
}


class IssueServer(HTTPServer):
    def __init__(self, issues):
        super().__init__(("127.0.0.1", 0), IssueHandler)
        self.issues = issues
        self.requests = []


class IssueHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.server.requests.append((self.path, self.headers["Authorization"]))
        status, body = self.server.issues.get(self.path, (404, {}))
        self.send_response(status)
        if status == 301:
            self.send_header("Location", body)
        self.end_headers()
        self.wfile.write(json.dumps(body).encode("utf-8"))

    def log_message(self, *arguments):
        pass


@pytest.fixture
def issue_server():
    server = IssueServer({ISSUE_PATH: (200, OPEN_ISSUE)})
    thread = threading.Thread(target=server.serve_forever)
    thread.start()
    yield server
    server.shutdown()
    thread.join()
    server.server_close()


def run_script(*arguments, environment):
    clean = {name: value for name, value in os.environ.items() if not name.startswith(("PRE_COMMIT_", "GITHUB_"))}
    return subprocess.run(
        [sys.executable, "-X", "utf8", str(SCRIPT), *arguments],
        env={**clean, "NO_PROXY": "127.0.0.1", **environment},
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def write_event(path, values):
    head_repository = values["head_repository"]
    event = {
        "repository": {"full_name": "owner/project"},
        "pull_request": {
            "title": values["title"],
            "body": values["body"],
            "user": {"login": values["author"]},
            "head": {"ref": values["branch"], "repo": head_repository and {"full_name": head_repository}},
        },
    }
    path.write_text(json.dumps(event), encoding="utf-8")


@pytest.fixture
def check_pull_request(issue_server, tmp_path):
    def run(**changes):
        event_file = tmp_path / "event.json"
        write_event(event_file, {**VALID_PULL_REQUEST, **changes})
        environment = {
            "GITHUB_API_URL": f"http://127.0.0.1:{issue_server.server_port}",
            "GITHUB_EVENT_PATH": str(event_file),
            "GITHUB_REPOSITORY": "owner/project",
            "GH_TOKEN": "test-token",
        }
        return run_script("--pull-request", environment=environment)

    return run


def build_pull_request(body):
    return PullRequest(VALID_PULL_REQUEST["title"], body, VALID_PULL_REQUEST["branch"], "someone", is_from_fork=False)


@pytest.mark.parametrize(
    "title",
    ["fix: corrige o plural", "feat(listas): adiciona termos de saúde", "refactor(wlbr)!: troca o formato"],
)
def test_accepts_a_title_in_the_pattern(title):
    assert find_title_problems(title, "do pull request") == []


@pytest.mark.parametrize(
    "title",
    [
        "",
        "Corrige o plural",
        "fix corrige",
        "fix:",
        "fix: ",
        "Fix: corrige",
        "fix(Listas): corrige",
        "fix(saúde): corrige",
        "outro: corrige",
    ],
)
def test_refuses_a_title_out_of_the_pattern(title):
    assert find_title_problems(title, "do pull request")


def test_the_longest_accepted_title_has_one_hundred_and_ten_characters():
    assert find_title_problems("fix: " + "a" * 105, "do pull request") == []
    assert "111 caracteres" in find_title_problems("fix: " + "a" * 106, "do pull request")[0]


@pytest.mark.parametrize("body", ["Closes #42", "\r\n  Closes #42\r\n\r\ntexto", "Closes #42, a parte das listas"])
def test_reads_the_issue_that_the_text_closes(body):
    assert read_closed_issue(body) == 42


@pytest.mark.parametrize(
    "body", [
        "",
        "Closes #",
        "Closes #0",
        "Closes #42abc",
        "closes 42",
        "Texto antes. Closes #42",
        "Closes outro/projeto#42",
    ],
)
def test_the_text_has_to_start_by_closing_an_issue(body):
    assert read_closed_issue(body) is None
    assert find_text_problems(build_pull_request(body))


def test_refuses_ai_attribution_in_the_text():
    problems = find_text_problems(build_pull_request("Closes #42\n\nGenerated with [Claude Code](https://x)"))
    assert any("IA" in problem for problem in problems)


@pytest.mark.parametrize("branch", ["fix/42-plural", "docs/42-guia-de-setup-2"])
def test_accepts_a_branch_of_the_closed_issue(branch):
    assert find_branch_problems(branch, 42) == []


@pytest.mark.parametrize(
    "branch",
    ["fix/plural", "fix/42", "fix/42-", "fix/42-Plural", "fix/42-saúde", "fix/42-a--b", "outro/42-plural", "42-plural"],
)
def test_refuses_a_branch_out_of_the_pattern(branch):
    assert find_branch_problems(branch, 42)


def test_refuses_the_branch_of_another_issue():
    assert find_branch_problems("fix/7-plural", 42) == ["a branch é da issue #7, mas o texto fecha a #42"]


def test_accepts_an_open_issue_with_a_title_in_the_pattern():
    assert find_issue_problems(OPEN_ISSUE, 42) == []


@pytest.mark.parametrize(
    "issue",
    [
        None,
        {**OPEN_ISSUE, "state": "closed"},
        {**OPEN_ISSUE, "title": "Plural errado"},
        {**OPEN_ISSUE, "pull_request": {}},
    ],
)
def test_refuses_an_issue_that_cannot_be_closed_by_the_change(issue):
    assert len(find_issue_problems(issue, 42)) == 1


@pytest.mark.parametrize("remote_ref", ["refs/heads/fix/42-plural", "refs/tags/v0.1.0"])
def test_allows_pushing_an_issue_branch_and_a_tag(remote_ref):
    assert find_push_problems(remote_ref) == []


def test_refuses_pushing_to_main():
    assert "só recebe pull requests" in find_push_problems("refs/heads/main")[0]


def test_push_hook_refuses_a_branch_out_of_the_pattern():
    result = run_script("--push", environment={"PRE_COMMIT_REMOTE_BRANCH": "refs/heads/teste"})
    assert result.returncode == 1
    assert "tipo/N-descricao" in result.stderr


def test_push_hook_does_not_pass_when_it_cannot_tell_the_branch():
    assert run_script("--push", environment={}).returncode == 2


def test_an_unknown_option_shows_the_usage():
    result = run_script("--pull", environment={})
    assert (result.returncode, result.stderr) == (2, "uso: check_flow.py --push | --pull-request\n")


def test_push_hook_accepts_a_branch_in_the_pattern():
    result = run_script("--push", environment={"PRE_COMMIT_REMOTE_BRANCH": "refs/heads/fix/42-plural-errado"})
    assert (result.returncode, result.stdout, result.stderr) == (0, "", "")


def test_pull_request_in_the_pattern_passes(check_pull_request, issue_server):
    result = check_pull_request()
    assert (result.returncode, result.stdout.strip()) == (0, "pull request no padrão")
    assert issue_server.requests == [(ISSUE_PATH, "Bearer test-token")]


def test_pull_request_without_text_is_refused(check_pull_request):
    result = check_pull_request(body=None)
    assert result.returncode == 1
    assert "começar por Closes #N" in result.stdout


@pytest.mark.parametrize("status", [404, 410])
def test_pull_request_of_a_missing_issue_is_refused(check_pull_request, issue_server, status):
    issue_server.issues[ISSUE_PATH] = (status, {})
    result = check_pull_request()
    assert result.returncode == 1
    assert "::error::a issue #42 não existe" in result.stdout


def test_issue_transferred_to_another_repository_is_refused(check_pull_request, issue_server):
    issue_server.issues[ISSUE_PATH] = (301, "/repositories/7/issues/1")
    issue_server.issues["/repositories/7/issues/1"] = (200, OPEN_ISSUE)
    result = check_pull_request()
    assert result.returncode == 1
    assert "::error::a issue #42 não existe" in result.stdout


def test_check_fails_when_github_cannot_be_read(check_pull_request, issue_server):
    issue_server.issues[ISSUE_PATH] = (500, {})
    result = check_pull_request()
    assert result.returncode == 1
    assert "não consegui ler a issue #42" in result.stdout


@pytest.mark.parametrize("head_repository", ["visitor/project", None])
def test_branch_out_of_the_pattern_is_only_a_warning_in_a_fork(check_pull_request, head_repository):
    here = check_pull_request(branch="patch-1")
    fork = check_pull_request(branch="patch-1", head_repository=head_repository)
    assert (here.returncode, fork.returncode) == (1, 0)
    assert "::error::a branch" in here.stdout
    assert "::warning::a branch" in fork.stdout


def test_fork_still_has_to_close_an_issue(check_pull_request):
    assert check_pull_request(body="Sem issue", head_repository="visitor/project").returncode == 1


def test_dependabot_is_recognized_by_its_author_and_not_by_the_branch(check_pull_request):
    dependabot = {"title": "Bump x", "body": "Bumps x", "branch": "dependabot/cargo/x-2"}
    assert check_pull_request(**dependabot, author="dependabot[bot]").returncode == 0
    assert check_pull_request(**dependabot).returncode == 1


def test_output_never_repeats_text_from_the_pull_request(check_pull_request):
    injected = "::warning::injetado"
    result = check_pull_request(title=injected, body=injected, branch=injected)
    assert result.returncode == 1
    assert "injetado" not in result.stdout + result.stderr
