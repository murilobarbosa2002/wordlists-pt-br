import pytest
from changelog import release, write_index
from release_notes import build_notes, main
from test_changelog import PAGE_0_1_0, UNRELEASED, make_project


def close(root, version, unreleased=None):
    if unreleased is not None:
        (root / "docs/releases/unreleased.md").write_text(unreleased, encoding="utf-8")
        write_index(root)
    assert release(root, version, "2026-12-20") == []


def write_unreleased(summary, sections):
    text = f"# Não lançado\n\n- **Situação:** Em desenvolvimento\n- **Resumo:** {summary}\n"
    for section, bodies in sections:
        text += f"\n## {section}\n"
        for body in bodies:
            text += f"\n### Um título com `caminho/interno`\n\nDetalhe técnico.\n\n{body}\n"
    return text


def test_the_notes_have_the_summary_and_the_user_lines(tmp_path):
    root = make_project(tmp_path)
    close(root, "0.1.0")
    assert build_notes(root, "0.1.0") == (
        "O CLI ganha o comando novo. Segunda linha do resumo.\n\n"
        "## Adicionado\n\n"
        "- O comando `wlbr novo` existe.\n"
    )


def test_a_user_line_that_wraps_comes_whole_and_stops_at_the_blank_line(tmp_path):
    body = "**Para quem usa:** primeira parte,\nsegunda parte\ne o fim.\n\nOutro parágrafo técnico."
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("r", [("Corrigido", [body])]))
    assert build_notes(root, "0.1.0") == "r\n\n## Corrigido\n\n- Primeira parte, segunda parte e o fim.\n"


def test_an_entry_that_does_not_show_stays_out_with_its_section(tmp_path):
    hidden = "**Para quem usa:** não aparece, porque é uma regra interna."
    also_hidden = "**Para quem usa:** Não aparece: só muda o código."
    shown = "**Para quem usa:** a lista mudou."
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("r", [("Alterado", [hidden, shown]), ("Segurança", [also_hidden])]))
    assert build_notes(root, "0.1.0") == "r\n\n## Alterado\n\n- A lista mudou.\n"


@pytest.mark.parametrize(
    "line",
    [
        "não aparece mais o aviso falso do `verify`.",
        "não aparecem mais caminhos repetidos.",
        "não aparece no topo da lista o que ninguém usa.",
    ],
)
def test_a_change_that_starts_almost_like_the_mark_is_shown(tmp_path, line):
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("r", [("Corrigido", [f"**Para quem usa:** {line}"])]))
    assert build_notes(root, "0.1.0") == f"r\n\n## Corrigido\n\n- N{line[1:]}\n"


@pytest.mark.parametrize("line", ["não aparece", "não aparece.", "Não aparece porque é interno.", "não aparece; só o código muda."])
def test_the_other_ways_of_writing_the_mark_also_hide(tmp_path, line):
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("r", [("Corrigido", [f"**Para quem usa:** {line}"])]))
    assert build_notes(root, "0.1.0") == "r\n"


def test_the_internal_sections_stay_out_even_with_a_user_line(tmp_path):
    line = "**Para quem usa:** não devia sair."
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("r", [("Build e publicação", [line]), ("Testes", [line])]))
    assert build_notes(root, "0.1.0") == "r\n"


def test_the_final_version_adds_its_prereleases_from_the_oldest(tmp_path):
    root = make_project(tmp_path)
    first = write_unreleased("um", [("Adicionado", ["**Para quem usa:** a."]), ("Segurança", ["**Para quem usa:** b."])])
    second = write_unreleased("dois", [("Adicionado", ["**Para quem usa:** c."])])
    final = write_unreleased("três", [("Adicionado", ["**Para quem usa:** d."]), ("Corrigido", ["**Para quem usa:** e."])])
    close(root, "0.1.0-rc.0", first)
    close(root, "0.1.0-rc.1", second)
    close(root, "0.1.0", final)
    assert build_notes(root, "0.1.0") == (
        "três\n\n## Adicionado\n\n- A.\n- C.\n- D.\n\n## Corrigido\n\n- E.\n\n## Segurança\n\n- B.\n"
    )
    assert build_notes(root, "0.1.0-rc.1") == "dois\n\n## Adicionado\n\n- C.\n"


def test_another_version_stays_out(tmp_path):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    close(root, "0.1.1-rc.0")
    close(root, "0.1.1")
    close(root, "0.1.10", UNRELEASED.replace("`wlbr novo`", "`wlbr outro`"))
    assert "wlbr novo" in build_notes(root, "0.1.1")
    assert "wlbr outro" not in build_notes(root, "0.1.1") and "o defeito sumiu" not in build_notes(root, "0.1.1")


def run_main(capfdbinary, root, version):
    code = main(["release_notes", "--root", str(root), version])
    output = capfdbinary.readouterr()
    return code, output.out, output.err


def test_the_command_writes_utf_8_with_lf(tmp_path, capfdbinary):
    root = make_project(tmp_path)
    close(root, "0.1.0", write_unreleased("ação", [("Removido", ["**Para quem usa:** não há mais."])]))
    expected = "ação\n\n## Removido\n\n- Não há mais.\n".encode("utf-8")
    assert run_main(capfdbinary, root, "0.1.0") == (0, expected, b"")


def test_a_version_without_a_page_is_refused(tmp_path, capfdbinary):
    code, output, error = run_main(capfdbinary, make_project(tmp_path), "0.9.0")
    assert (code, output) == (1, b"")
    assert "docs/releases" in error.decode("utf-8", errors="replace") and b"0.9.0" in error
