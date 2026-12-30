import sys
from pathlib import Path

import pytest

from cli_snapshot import CASES, EXIT_CODES_FILE, PROGRAMS, REPOSITORY, compare, main, record

CASES_OF_THE_FAKE = (("wlbr-lists generate", 0), ("wlbr-lists verify", 1))


def write_fake_program(
    folder: Path, word: str = "ok", verify_code: int = 1, output: str = "list.out"
) -> dict[str, list[str]]:
    folder.mkdir(parents=True, exist_ok=True)
    script = folder / f"fake-{word}-{verify_code}-{output}.py"
    script.write_text(
        "import pathlib, sys\n"
        f"print('{word}', sys.argv[1])\n"
        f"pathlib.Path('{output}').write_text('{word}')\n"
        f"sys.exit({verify_code} if sys.argv[1] == 'verify' else 0)\n",
        encoding="utf-8",
    )
    return {"wlbr-lists": [sys.executable, str(script)]}


def record_fake(tmp_path: Path, name: str, **changes: object) -> tuple[Path, list[str]]:
    folder = tmp_path / name
    program = write_fake_program(tmp_path / "programs", **changes)
    return folder, record(program, folder, CASES_OF_THE_FAKE)


def test_the_same_program_changes_nothing(tmp_path):
    before, before_problems = record_fake(tmp_path, "before")
    after, after_problems = record_fake(tmp_path, "after")
    assert (before_problems, after_problems) == ([], [])
    assert compare(before, after) == []


def test_a_changed_message_and_file_are_reported(tmp_path):
    before, _ = record_fake(tmp_path, "before")
    after, _ = record_fake(tmp_path, "after", word="other")
    assert compare(before, after) == ["mudou: 01.stdout", "mudou: 02.stdout", "mudou: list.out"]


def test_a_file_that_moves_is_reported_on_both_sides(tmp_path):
    before, _ = record_fake(tmp_path, "before")
    after, _ = record_fake(tmp_path, "after", output="renamed.out")
    assert compare(before, after) == ["sumiu: list.out", "apareceu: renamed.out"]


def test_an_unexpected_exit_code_is_a_problem_and_a_difference(tmp_path):
    before, _ = record_fake(tmp_path, "before")
    after, problems = record_fake(tmp_path, "after", verify_code=0)
    assert problems == ["o caso 02 (wlbr-lists verify) saiu com 0, e não com 1"]
    assert compare(before, after) == [f"mudou: {EXIT_CODES_FILE}"]


def test_a_second_recording_replaces_the_first(tmp_path):
    record_fake(tmp_path, "after", output="old.out")
    after, problems = record_fake(tmp_path, "after")
    assert problems == []
    assert not (after / "old.out").exists()


def test_a_folder_that_is_not_a_recording_is_left_alone(tmp_path):
    other = tmp_path / "other"
    other.mkdir()
    (other / "notes.txt").write_text("importante", encoding="utf-8")
    _, problems = record_fake(tmp_path, "other")
    assert len(problems) == 1 and "não é uma gravação" in problems[0]
    assert (other / "notes.txt").read_text(encoding="utf-8") == "importante"


def test_recording_inside_the_repository_is_refused(tmp_path):
    folder = REPOSITORY / "snapshot-that-must-not-exist"
    problems = record(write_fake_program(tmp_path), folder, CASES_OF_THE_FAKE)
    assert len(problems) == 1 and "fora do repositório" in problems[0]
    assert not folder.exists()


def test_comparing_something_else_is_refused(tmp_path):
    before, _ = record_fake(tmp_path, "before")
    assert compare(before, tmp_path) == [f"{tmp_path} não é uma gravação"]


@pytest.mark.parametrize(
    ("program", "command"),
    [
        ("wlbr-lists", "generate"),
        ("wlbr-lists", "combine"),
        ("wlbr-lists", "verify"),
        ("wlbr-lists", "diff"),
        ("wlbr", "target"),
    ],
)
def test_every_command_has_a_success_a_failure_and_its_help(program, command):
    lines = [(words[1:], code) for words, code in ((line.split(), code) for line, code in CASES) if words[0] == program]
    assert any(command in words and "--help" not in words and code == 0 for words, code in lines)
    assert any(command in words and code != 0 for words, code in lines)
    assert any(words == [command, "--help"] for words, _ in lines)


def test_each_case_goes_to_the_program_it_names(tmp_path):
    programs = {
        name: write_fake_program(tmp_path / name, word=name.replace("-", "_"))["wlbr-lists"] for name in PROGRAMS
    }
    folder = tmp_path / "before"
    assert record(programs, folder, (("wlbr target", 0), ("wlbr-lists generate", 0))) == []
    assert (folder / "01.stdout").read_text(encoding="utf-8") == "wlbr target\n"
    assert (folder / "02.stdout").read_text(encoding="utf-8") == "wlbr_lists generate\n"


def test_the_exit_code_says_whether_something_changed(tmp_path, capsys):
    before, _ = record_fake(tmp_path, "before")
    same, _ = record_fake(tmp_path, "same")
    other, _ = record_fake(tmp_path, "other", word="other")
    assert main(["cli_snapshot.py", "compare", str(before), str(same)]) == 0
    assert capsys.readouterr().out == "nada mudou\n"
    assert main(["cli_snapshot.py", "compare", str(before), str(other)]) == 1
    assert capsys.readouterr().err == "mudou: 01.stdout\nmudou: 02.stdout\nmudou: list.out\n"


def test_record_refuses_a_program_that_does_not_exist(tmp_path, capsys):
    programs = tmp_path / "missing"
    assert main(["cli_snapshot.py", "record", str(programs), str(tmp_path / "before")]) == 1
    assert capsys.readouterr().err == f"não encontrei o programa {programs / 'wlbr'}\n"
