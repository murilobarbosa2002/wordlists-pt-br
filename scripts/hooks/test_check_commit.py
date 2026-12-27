from check_commit import find_problems, main

BODY = (
    "Explica o que mudou, por que a mudança foi necessária para o projeto e o que "
    "ficou de fora dela, para quem ler o histórico depois."
)


def build_message(header: str, body: str = BODY, footer: str = "") -> str:
    text = f"{header}\n\n{body}"
    return f"{text}\n\n{footer}" if footer else text


def test_accepts_a_valid_message():
    assert find_problems(build_message("feat(setores): adiciona termos de saude")) == []


def test_body_is_required():
    problems = find_problems("feat(setores): adiciona termos de saude")
    assert any("corpo" in problem for problem in problems)


def test_refuses_a_short_body():
    problems = find_problems(build_message("fix: corrige", body="curto"))
    assert any("corpo" in problem for problem in problems)


def test_the_shortest_accepted_body_has_one_hundred_characters():
    assert find_problems(build_message("fix: corrige", body="a" * 100)) == []
    assert any("corpo" in problem for problem in find_problems(build_message("fix: corrige", body="a" * 99)))


def test_requires_a_blank_line_before_the_body():
    problems = find_problems(f"feat: algo\n{BODY}")
    assert any("linha em branco" in problem for problem in problems)


def test_refuses_a_long_header():
    problems = find_problems(build_message("feat: " + "a" * 80))
    assert any("cabeçalho" in problem for problem in problems)


def test_refuses_a_coauthor_in_any_case():
    for footer in ("Co-Authored-By: Alguem <a@b.c>", "co-authored-by: Alguem <a@b.c>"):
        problems = find_problems(build_message("feat: algo", footer=footer))
        assert any("Co-Authored-By" in problem for problem in problems)


def test_refuses_ai_attribution():
    assert find_problems(build_message("feat: algo", footer="Generated with [Claude Code](https://x)"))


def test_refuses_the_anthropic_address():
    assert find_problems(build_message("feat: algo", footer="Assinado: noreply@anthropic.com"))


def test_refuses_an_empty_message():
    assert find_problems("# só comentário") == ["a mensagem de commit está vazia"]


def test_skips_merge_messages():
    assert find_problems("Merge branch 'main' into feature") == []


def test_the_exit_code_says_whether_the_message_passed(tmp_path, capsys):
    message = tmp_path / "message.txt"
    message.write_text(build_message("fix: corrige"), encoding="utf-8")
    assert main(["check_commit.py", str(message)]) == 0
    assert main(["check_commit.py", "--message", "fix: corrige"]) == 1
    assert capsys.readouterr().err.startswith("Mensagem de commit recusada:\n  - o corpo do commit é obrigatório")
    assert main(["check_commit.py"]) == 2
    assert capsys.readouterr().err == "uso: check_commit.py <arquivo> | --message <texto>\n"
