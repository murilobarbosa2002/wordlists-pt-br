from __future__ import annotations

import json
import os
import re
import sys
import urllib.error
import urllib.request
from collections.abc import Mapping
from dataclasses import dataclass
from http import HTTPStatus
from pathlib import Path
from typing import Any

from check_commit import find_ai_attribution
from exit_codes import PROBLEMS_FOUND, WRONG_USAGE

CHANGE_TYPES = ("feat", "fix", "docs", "refactor", "test", "chore", "style", "perf", "build", "ci", "revert")
MAX_TITLE_LENGTH = 110
API_TIMEOUT_SECONDS = 20
DEPENDABOT = "dependabot[bot]"
BRANCH_REF_PREFIX = "refs/heads/"
MAIN_BRANCH = "main"
GUIDE = "docs/contributing/issues-branches-and-pull-requests.md"

ANY_TYPE = "|".join(CHANGE_TYPES)
TITLE = re.compile(rf"(?:{ANY_TYPE})(?:\([a-z0-9][a-z0-9-]*\))?!?: \S.*")
BRANCH = re.compile(rf"(?:{ANY_TYPE})/([1-9][0-9]*)-[a-z0-9]+(?:-[a-z0-9]+)*")
CLOSING_LINE = re.compile(r"Closes #([1-9][0-9]*)\b")


@dataclass(frozen=True)
class PullRequest:
    title: str
    body: str
    branch: str
    author: str
    is_from_fork: bool


def find_title_problems(title: str, owner: str) -> list[str]:
    problems = []
    if not TITLE.fullmatch(title):
        problems.append(
            f"o título {owner} precisa ser tipo(escopo): descrição, com o escopo opcional, em minúsculas e sem "
            f"acento, e um destes tipos: {', '.join(CHANGE_TYPES)}"
        )
    if len(title) > MAX_TITLE_LENGTH:
        problems.append(f"o título {owner} tem {len(title)} caracteres (máximo {MAX_TITLE_LENGTH})")
    return problems


def read_branch_issue(branch: str) -> int | None:
    match = BRANCH.fullmatch(branch)
    return int(match[1]) if match else None


def read_closed_issue(body: str) -> int | None:
    match = CLOSING_LINE.match(body.lstrip())
    return int(match[1]) if match else None


def find_text_problems(pull_request: PullRequest) -> list[str]:
    problems = find_title_problems(pull_request.title, "do pull request")
    if read_closed_issue(pull_request.body) is None:
        problems.append("o texto do pull request precisa começar por Closes #N, com o número da issue")
    attribution = find_ai_attribution(f"{pull_request.title}\n{pull_request.body}")
    if attribution:
        problems.append(f"o pull request não pode ter {attribution}")
    return problems


def find_branch_problems(branch: str, closed_issue: int | None) -> list[str]:
    branch_issue = read_branch_issue(branch)
    if branch_issue is None:
        return ["a branch precisa se chamar tipo/N-descricao, em minúsculas, sem acento e com hífens"]
    if closed_issue is not None and branch_issue != closed_issue:
        return [f"a branch é da issue #{branch_issue}, mas o texto fecha a #{closed_issue}"]
    return []


def find_issue_problems(issue: Mapping[str, Any] | None, number: int) -> list[str]:
    if issue is None:
        return [f"a issue #{number} não existe neste repositório"]
    if "pull_request" in issue:
        return [f"#{number} é um pull request, e não uma issue"]
    problems = find_title_problems(issue["title"], f"da issue #{number}")
    if issue["state"] != "open":
        problems.append(f"a issue #{number} já está fechada")
    return problems


def find_push_problems(remote_ref: str) -> list[str]:
    if not remote_ref.startswith(BRANCH_REF_PREFIX):
        return []
    branch = remote_ref.removeprefix(BRANCH_REF_PREFIX)
    if branch == MAIN_BRANCH:
        return [f"a {MAIN_BRANCH} só recebe pull requests: envie a branch da issue"]
    return find_branch_problems(branch, None)


def fetch_issue(number: int, environment: Mapping[str, str]) -> Mapping[str, Any] | None:
    request = urllib.request.Request(
        f"{environment['GITHUB_API_URL']}/repos/{environment['GITHUB_REPOSITORY']}/issues/{number}",
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {environment['GH_TOKEN']}",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=API_TIMEOUT_SECONDS) as response:
            was_transferred = response.url != request.full_url
            return None if was_transferred else json.load(response)
    except urllib.error.HTTPError as error:
        if error.code in (HTTPStatus.NOT_FOUND, HTTPStatus.GONE):
            return None
        raise


def read_pull_request(event: Mapping[str, Any]) -> PullRequest:
    pull_request = event["pull_request"]
    head = pull_request["head"]
    head_repository = head["repo"]["full_name"] if head["repo"] else None
    return PullRequest(
        title=pull_request["title"],
        body=pull_request["body"] or "",
        branch=head["ref"],
        author=pull_request["user"]["login"],
        is_from_fork=head_repository != event["repository"]["full_name"],
    )


def check_pull_request(environment: Mapping[str, str]) -> int:
    event_file = Path(environment["GITHUB_EVENT_PATH"])
    pull_request = read_pull_request(json.loads(event_file.read_text(encoding="utf-8")))
    if pull_request.author == DEPENDABOT:
        print("pull request do Dependabot: não tem issue nem branch no padrão, e nada foi conferido")
        return os.EX_OK

    closed_issue = read_closed_issue(pull_request.body)
    problems = find_text_problems(pull_request)
    branch_problems = find_branch_problems(pull_request.branch, closed_issue)
    if pull_request.is_from_fork:
        for problem in branch_problems:
            print(f"::warning::{problem}. Num fork isto é só um aviso: não renomeie a branch, isso fecha o PR")
    else:
        problems += branch_problems

    if closed_issue is not None:
        try:
            issue = fetch_issue(closed_issue, environment)
        except (OSError, ValueError) as error:
            problems.append(
                f"não consegui ler a issue #{closed_issue} no GitHub ({type(error).__name__}): rode o job de novo"
            )
        else:
            problems += find_issue_problems(issue, closed_issue)

    for problem in problems:
        print(f"::error::{problem}")
    if problems:
        print(f"Como corrigir: {GUIDE}")
        return PROBLEMS_FOUND
    print("pull request no padrão")
    return os.EX_OK


def check_push(environment: Mapping[str, str]) -> int:
    remote_ref = environment.get("PRE_COMMIT_REMOTE_BRANCH")
    if remote_ref is None:
        print("check_flow.py --push só funciona no hook de push do pre-commit", file=sys.stderr)
        return WRONG_USAGE
    problems = find_push_problems(remote_ref)
    if problems:
        print("Envio recusado:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        print(f"Como corrigir: {GUIDE}", file=sys.stderr)
        return PROBLEMS_FOUND
    return os.EX_OK


def main(argv: list[str]) -> int:
    if argv[1:] == ["--pull-request"]:
        return check_pull_request(os.environ)
    if argv[1:] == ["--push"]:
        return check_push(os.environ)
    print("uso: check_flow.py --push | --pull-request", file=sys.stderr)
    return WRONG_USAGE


if __name__ == "__main__":
    sys.exit(main(sys.argv))
