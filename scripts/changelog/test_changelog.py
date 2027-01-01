from pathlib import Path

import pytest
from changelog import (
    NO_CHANGES_SUMMARY,
    PAGES_THAT_NAME_THE_LATEST_VERSION,
    build_index,
    check,
    main,
    names_only_the_version,
    parse,
    release,
    version_key,
    write_index,
)

UNRELEASED = """# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** O CLI ganha o comando novo.
  Segunda linha do resumo.

## Adicionado

### Um comando novo

O que muda.

**Por quê.** Faltava.

**Para quem usa:** o comando `wlbr novo` existe.

## Testes

### Cobertura do comando

Testes novos.
"""

PAGE_0_1_0 = """# 0.1.0

- **Data:** 2026-12-20
- **Situação:** Lançada
- **Resumo:** Primeira versão.
- **Base:** primeira versão do projeto

## Corrigido

### Um defeito antigo

Texto.

**Para quem usa:** o defeito sumiu.
"""

CARGO_TOML = '[workspace]\nmembers = ["a"]\n\n[workspace.package]\nversion = "0.1.0"\nedition = "2024"\n'
CARGO_LOCK = 'version = 4\n\n[[package]]\nname = "outro"\nversion = "9.9.9"\n\n[[package]]\nname = "wlbr"\nversion = "0.1.0"\n'


def make_project(tmp_path, unreleased=UNRELEASED, pages=None, index=True):
    releases = tmp_path / "docs" / "releases"
    releases.mkdir(parents=True)
    (releases / "unreleased.md").write_text(unreleased, encoding="utf-8")
    for name, text in (pages or {}).items():
        (releases / f"{name}.md").write_text(text, encoding="utf-8")
    (tmp_path / "Cargo.toml").write_text(CARGO_TOML, encoding="utf-8")
    (tmp_path / "Cargo.lock").write_text(CARGO_LOCK, encoding="utf-8")
    if index:
        write_index(tmp_path)
    return tmp_path


def test_parse_reads_fields_sections_and_entries():
    page = parse(UNRELEASED)
    assert page.title == "Não lançado"
    assert page.fields["Resumo"] == "O CLI ganha o comando novo. Segunda linha do resumo."
    assert [name for name, _ in page.sections] == ["Adicionado", "Testes"]
    assert page.sections[0][1][0].title == "Um comando novo"
    assert "Para quem usa" in page.sections[0][1][0].body


def test_valid_project_passes(tmp_path):
    assert check(make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})) == []


def test_index_lists_unreleased_first_then_versions_newest_first(tmp_path):
    page_new = PAGE_0_1_0.replace("0.1.0", "0.2.0").replace("2026-12-20", "2026-12-25")
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0, "0.2.0": page_new})
    rows = [ln for ln in build_index(root).splitlines() if ln.startswith("| [")]
    assert [ln.split("]")[0] for ln in rows] == ["| [Não lançado", "| [0.2.0", "| [0.1.0"]
    assert "25/12/2026" in rows[1]
    assert "Adicionado: 1<br>Testes: 1" in rows[0]


def test_release_candidate_sorts_below_the_release(tmp_path):
    assert version_key("1.0.0-rc.1") < version_key("1.0.0") < version_key("1.0.1")


def test_hand_edited_index_is_refused(tmp_path):
    root = make_project(tmp_path)
    index = root / "CHANGELOG.md"
    index.write_text(index.read_text(encoding="utf-8") + "linha à mão\n", encoding="utf-8")
    assert any("fora de sincronia" in e for e in check(root))


def test_missing_user_line_is_refused(tmp_path):
    without_user_line = UNRELEASED.replace("**Para quem usa:** o comando `wlbr novo` existe.\n", "")
    problems = check(make_project(tmp_path, unreleased=without_user_line, index=False))
    assert any("Para quem usa" in e for e in problems)


@pytest.mark.parametrize(
    "section,needs_the_line",
    [
        ("Adicionado", True),
        ("Alterado", True),
        ("Corrigido", True),
        ("Removido", True),
        ("Segurança", True),
        ("Build e publicação", False),
        ("Testes", False),
        ("Documentação", False),
    ],
)
def test_the_section_decides_whether_an_entry_needs_the_user_line(tmp_path, section, needs_the_line):
    page = (
        "# Não lançado\n\n- **Situação:** Em desenvolvimento\n- **Resumo:** r\n\n"
        f"## {section}\n\n### Uma mudança\n\nTexto.\n"
    )
    assert bool(check(make_project(tmp_path, unreleased=page))) == needs_the_line


def test_internal_sections_do_not_need_the_user_line(tmp_path):
    assert check(make_project(tmp_path)) == []


def test_unknown_and_out_of_order_sections(tmp_path):
    text_with_unknown_section = UNRELEASED + "\n## Coisas\n\n### x\n\ny\n"
    assert any("seção desconhecida" in e for e in check(make_project(tmp_path, text_with_unknown_section, index=False)))
    swapped_sections = "# Não lançado\n\n- **Situação:** Em desenvolvimento\n- **Resumo:** r\n\n## Testes\n\n### a\n\nb\n\n## Adicionado\n\n### c\n\nd\n\n**Para quem usa:** e\n"
    assert any("fora da ordem" in e for e in check(make_project(tmp_path / "o", swapped_sections, index=False)))


def test_page_errors(tmp_path):
    page_with_bad_date = PAGE_0_1_0.replace("2026-12-20", "20/12/2026")
    assert any("AAAA-MM-DD" in e for e in check(make_project(tmp_path, pages={"0.1.0": page_with_bad_date}, index=False)))
    status = PAGE_0_1_0.replace("Lançada", "Pré-lançamento")
    assert any("situação" in e for e in check(make_project(tmp_path / "s", pages={"0.1.0": status}, index=False)))
    page_with_wrong_title = PAGE_0_1_0.replace("# 0.1.0", "# 0.9.0")
    assert any("título" in e for e in check(make_project(tmp_path / "t", pages={"0.1.0": page_with_wrong_title}, index=False)))


def test_a_version_page_says_every_problem_in_order(tmp_path):
    page = (
        "# 0.9.0\n\n- **Data:** 2026-13-01\n- **Situação:** Em desenvolvimento\n\n"
        "## Corrigido\n\nTexto solto.\n\n### Um defeito\n\nTexto.\n"
    )
    label = f"{Path('docs') / 'releases'}/0.1.0.md"
    assert check(make_project(tmp_path, pages={"0.1.0": page}, index=False)) == [
        f"{label}: o título deveria ser '# 0.1.0', mas é '# 0.9.0'",
        f"{label}: falta o campo 'Resumo'",
        f"{label}: o campo 'Data' não é uma data válida",
        f"{label}: a situação deveria ser 'Lançada'",
        f"{label}: falta o campo 'Base'",
        f"{label}: texto fora de uma entrada ('###'): Texto solto.",
        f"{label}: a entrada 'Um defeito' (Corrigido) precisa da linha '**Para quem usa:**'",
    ]


def test_the_unreleased_page_says_every_problem_in_order(tmp_path):
    page = "# Novidades\n\n- **Situação:** Lançada\n\n## Testes\n\n### \n"
    label = f"{Path('docs') / 'releases'}/unreleased.md"
    assert check(make_project(tmp_path, unreleased=page, index=False)) == [
        f"{label}: o título deveria ser '# Não lançado', mas é '# Novidades'",
        f"{label}: falta o campo 'Resumo'",
        f"{label}: a situação deveria ser 'Em desenvolvimento'",
        f"{label}: entrada sem título em 'Testes'",
        f"{label}: a entrada '' está sem texto",
    ]


def test_release_asks_for_the_summary(tmp_path):
    page = UNRELEASED.replace("O CLI ganha o comando novo.\n  Segunda linha do resumo.", "Nenhuma mudança ainda.")
    root = make_project(tmp_path, unreleased=page)
    assert release(root, "0.1.0", "2026-12-30") == ["escreva o 'Resumo' do unreleased.md antes de fechar a versão"]


def test_a_long_stray_line_is_cut(tmp_path):
    page = UNRELEASED + "\n## Documentação\n\n" + "a" * 61 + "\n\n### b\n\nc\n"
    problems = check(make_project(tmp_path, unreleased=page, index=False))
    assert [problem.split("): ")[1] for problem in problems] == ["a" * 60]


def test_the_index_keeps_a_version_without_date_or_entries(tmp_path):
    page = "# 0.1.0\n\n- **Situação:** Lançada\n- **Resumo:** a | b\n"
    index = build_index(make_project(tmp_path, pages={"0.1.0": page}, index=False))
    assert "| [0.1.0](docs/releases/0.1.0.md) |  | Lançada | a \\| b | — |\n" in index
    assert "| [Não lançado](docs/releases/unreleased.md) | — | Em desenvolvimento |" in index


def run_main(capsys, root, *arguments):
    code = main(["changelog", "--root", str(root), *arguments])
    output = capsys.readouterr()
    return code, output.out, output.err


def test_the_commands_say_what_they_did(tmp_path, capsys):
    root = make_project(tmp_path, index=False)
    assert run_main(capsys, root, "index") == (0, "CHANGELOG.md atualizado\n", "")
    assert run_main(capsys, root, "check") == (0, "changelog ok\n", "")
    closed = (
        "versão 0.1.0 fechada: página criada, unreleased.md zerado, registro de bugs com o número e índice refeito. "
        "Falta trocar a versão em README.md e docs/guide/using-the-lists.md\n"
    )
    assert run_main(capsys, root, "release", "0.1.0", "--date", "2026-12-20") == (0, closed, "")


def test_the_commands_fail_with_the_reason(tmp_path, capsys):
    root = make_project(tmp_path, index=False)
    refused = (
        "Changelog recusado (veja docs/releases/README.md):\n"
        "  - CHANGELOG.md: fora de sincronia com as páginas; rode `just changelog-index`\n"
    )
    assert run_main(capsys, root, "check") == (1, "", refused)
    invalid = "'abc' não é uma versão válida (X.Y.Z ou X.Y.Z-sufixo)\n"
    assert run_main(capsys, root, "release", "abc") == (1, "", invalid)


LINK = "[0.1.0](https://github.com/a/b/releases/tag/v0.1.0)"


@pytest.mark.parametrize("text", ["v0.1.0", "`v0.1.0`", LINK, "tags/v0.1.0.zip", "a v0.1.0.\nA outra", "v0.1.0, até a `0.0.9`"])
def test_a_page_names_the_latest_version_in_a_link_or_in_a_command(text):
    assert names_only_the_version(text, "0.1.0")


@pytest.mark.parametrize(
    "text",
    [
        "v0.1.0-rc.4", "v0.1.01", "v0.1.0.1", "v0.0.9", "0.1.0", "v0a1b0", "xv0.1.0", "",
        "v0.1.0 e tags/v0.0.9.zip", "v0.1.0 e v0.1.0-rc.4", LINK.replace("[0.1.0]", "[0.0.9]"),
    ],
)
def test_a_page_with_another_version_is_not_up_to_date(text):
    assert not names_only_the_version(text, "0.1.0")


def write_pages(root, text):
    for page in PAGES_THAT_NAME_THE_LATEST_VERSION:
        (root / page).parent.mkdir(parents=True, exist_ok=True)
        (root / page).write_text(text, encoding="utf-8")


def test_the_check_refuses_a_page_left_with_the_version_before(tmp_path, capsys):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    write_pages(root, "v0.1.0")
    assert run_main(capsys, root, "check") == (0, "changelog ok\n", "")
    assert run_main(capsys, root, "release", "0.2.0", "--date", "2026-12-21")[0] == 0
    (root / "docs/guide/using-the-lists.md").unlink()
    refused = (
        "Changelog recusado (veja docs/releases/README.md):\n"
        "  - README.md: não cita a v0.2.0, ou cita também outra versão; troque nele a versão atual\n"
        "  - docs/guide/using-the-lists.md: não cita a v0.2.0, ou cita também outra versão; troque nele a versão atual\n"
    )
    assert run_main(capsys, root, "check") == (1, "", refused)


def test_file_name_must_be_a_version(tmp_path):
    problems = check(make_project(tmp_path, pages={"notas": PAGE_0_1_0}, index=False))
    assert any("não é uma versão" in e for e in problems)


def test_empty_section_is_refused(tmp_path):
    with_empty_section = UNRELEASED + "\n## Removido\n"
    assert any("vazia" in e for e in check(make_project(tmp_path, with_empty_section, index=False)))


def test_release_creates_page_resets_unreleased_and_bumps_versions(tmp_path):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    assert release(root, "0.2.0", "2026-12-30") == []

    released_page = (root / "docs/releases/0.2.0.md").read_text(encoding="utf-8")
    assert released_page.startswith("# 0.2.0\n\n- **Data:** 2026-12-30\n- **Situação:** Lançada\n")
    assert "- **Base:** [0.1.0](0.1.0.md)" in released_page
    assert "### Um comando novo" in released_page and "## Testes" in released_page
    assert NO_CHANGES_SUMMARY in (root / "docs/releases/unreleased.md").read_text(encoding="utf-8")
    assert 'version = "0.2.0"' in (root / "Cargo.toml").read_text(encoding="utf-8")
    lock = (root / "Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "wlbr"\nversion = "0.2.0"' in lock
    assert 'name = "outro"\nversion = "9.9.9"' in lock
    assert "[0.2.0](docs/releases/0.2.0.md)" in (root / "CHANGELOG.md").read_text(encoding="utf-8")
    assert check(root) == []


def test_release_writes_the_version_of_the_bugs_that_had_none(tmp_path):
    root = make_project(tmp_path)
    bugs = root / "docs/bugs"
    bugs.mkdir()
    guide = '- **Versão:** `X.Y.Z`, "ainda não lançada" ou "não há"\n'
    (bugs / "README.md").write_text(guide, encoding="utf-8")
    entries = "## Um\n\n- **Versão:** ainda não lançada\n\n## Dois\n\n- **Versão:** `0.0.9`\n\nA versão ainda não lançada.\n"
    (bugs / "lists.md").write_bytes((entries + "\n## Três\n\n- **Versão:** ainda não lançada\n").encode("utf-8"))
    assert release(root, "0.1.0", "2026-12-20") == []
    assert (bugs / "lists.md").read_bytes().decode("utf-8") == (
        entries.replace("**Versão:** ainda não lançada", "**Versão:** `0.1.0`") + "\n## Três\n\n- **Versão:** `0.1.0`\n"
    )
    assert (bugs / "README.md").read_text(encoding="utf-8") == guide


def test_a_refused_release_leaves_the_bugs_as_they_were(tmp_path):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    (root / "docs/bugs").mkdir()
    page = root / "docs/bugs/lists.md"
    page.write_text("- **Versão:** ainda não lançada\n", encoding="utf-8")
    assert release(root, "0.1.0", "2026-12-20") != []
    assert page.read_text(encoding="utf-8") == "- **Versão:** ainda não lançada\n"


def test_first_release_has_no_previous_base(tmp_path):
    root = make_project(tmp_path)
    assert release(root, "0.1.0", "2026-12-20") == []
    assert "primeira versão do projeto" in (root / "docs/releases/0.1.0.md").read_text(encoding="utf-8")


def test_release_candidate_gets_prerelease_status(tmp_path):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    assert "Pré-lançamento" in (root / "docs/releases/0.1.0-rc.0.md").read_text(encoding="utf-8")


@pytest.mark.parametrize(
    "version,release_date,expected",
    [("abc", "2026-12-30", "versão válida"), ("0.2.0", "30/12/2026", "AAAA-MM-DD")],
)
def test_release_validates_arguments(tmp_path, version, release_date, expected):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    assert any(expected in e for e in release(root, version, release_date))


def test_release_refuses_existing_or_lower_versions(tmp_path):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    assert any("já existe" in e for e in release(root, "0.1.0", "2026-12-30"))
    assert any("não é maior" in e for e in release(root, "0.0.9", "2026-12-30"))


def test_release_refuses_without_changes(tmp_path):
    empty_unreleased = "# Não lançado\n\n- **Situação:** Em desenvolvimento\n- **Resumo:** Nenhuma mudança ainda.\n"
    root = make_project(tmp_path, unreleased=empty_unreleased)
    assert any("não há mudanças" in e for e in release(root, "0.1.0", "2026-12-30"))
    assert not (root / "docs/releases/0.1.0.md").exists()


NOTHING_FOR_USERS = [
    "# Não lançado\n\n- **Situação:** Em desenvolvimento\n- **Resumo:** Nenhuma mudança ainda.\n",
    UNRELEASED[: UNRELEASED.index("## Adicionado")] + UNRELEASED[UNRELEASED.index("## Testes") :],
    UNRELEASED.replace("o comando `wlbr novo` existe.", "não aparece, porque é interno."),
    UNRELEASED[: UNRELEASED.index("## Adicionado")] + "## Testes\n\n### Um teste\n\nA.\n\n**Para quem usa:** nada.\n",
]


def write_unreleased(root, text):
    (root / "docs/releases/unreleased.md").write_text(text, encoding="utf-8")
    write_index(root)


@pytest.mark.parametrize("unreleased", NOTHING_FOR_USERS)
def test_the_final_version_needs_a_text_of_its_own(tmp_path, unreleased):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    write_unreleased(root, unreleased)
    assert release(root, "0.1.0", "2026-12-21") == [
        "a versão final 0.1.0 precisa do texto dela em docs/releases/unreleased.md: o 'Resumo', que apresenta o projeto, "
        "e uma linha '**Para quem usa:**' que apareça na release, em Adicionado, Alterado, Corrigido, Removido, Segurança, "
        "para cada coisa que ela traz. Nada é copiado dos pré-lançamentos"
    ]
    assert not (root / "docs/releases/0.1.0.md").exists()


def test_the_final_version_closes_with_the_text_written_for_it(tmp_path):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    write_unreleased(root, UNRELEASED.replace("O CLI ganha o comando novo.\n  Segunda linha do resumo.", "As listas."))
    assert release(root, "0.1.0", "2026-12-21") == []
    page = (root / "docs/releases/0.1.0.md").read_text(encoding="utf-8")
    assert "- **Resumo:** As listas.\n- **Base:** [0.1.0-rc.0](0.1.0-rc.0.md)\n" in page
    assert check(root) == []


def with_a_line_in(section, line):
    return UNRELEASED.replace("\n## Testes\n", f"\n## {section}\n\n### Outra mudança\n\nA.\n\n**Para quem usa:** {line}\n\n## Testes\n")


@pytest.mark.parametrize("section", ["Alterado", "Corrigido", "Removido"])
def test_the_first_final_version_does_not_tell_what_changed_since_a_prerelease(tmp_path, section):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    write_unreleased(root, with_a_line_in(section, "o defeito do ensaio sumiu."))
    assert release(root, "0.1.0", "2026-12-21") == [
        f"a 0.1.0 é a primeira versão final, e não há outra antes dela para comparar: em '{section}', comece cada linha "
        "'**Para quem usa:**' por 'não aparece, porque' e diga o motivo"
    ]
    write_unreleased(root, with_a_line_in(section, "não aparece, porque só um pré-lançamento tinha o defeito."))
    assert release(root, "0.1.0", "2026-12-21") == []


@pytest.mark.parametrize("section", ["Alterado", "Corrigido", "Removido", "Segurança"])
def test_a_final_version_after_another_tells_what_changed(tmp_path, section):
    root = make_project(tmp_path, pages={"0.1.0": PAGE_0_1_0})
    assert release(root, "0.2.0-rc.0", "2026-12-21") == []
    write_unreleased(root, with_a_line_in(section, "o defeito da 0.1.0 sumiu."))
    assert release(root, "0.2.0", "2026-12-22") == []


@pytest.mark.parametrize("unreleased", NOTHING_FOR_USERS[1:])
def test_a_prerelease_closes_without_a_line_for_users(tmp_path, unreleased):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    write_unreleased(root, unreleased)
    assert release(root, "0.1.0-rc.1", "2026-12-21") == []


def test_new_changes_after_a_prerelease_still_need_a_summary(tmp_path):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    page = UNRELEASED.replace("O CLI ganha o comando novo.\n  Segunda linha do resumo.", NO_CHANGES_SUMMARY)
    (root / "docs/releases/unreleased.md").write_text(page, encoding="utf-8")
    write_index(root)
    assert release(root, "0.1.0", "2026-12-21") == ["escreva o 'Resumo' do unreleased.md antes de fechar a versão"]


@pytest.mark.parametrize("version", ["0.1.0-rc.1", "0.1.1", "0.2.0"])
def test_a_version_without_prereleases_of_its_own_needs_changes(tmp_path, version):
    root = make_project(tmp_path)
    assert release(root, "0.1.0-rc.0", "2026-12-20") == []
    assert release(root, version, "2026-12-21") == ["não há mudanças em docs/releases/unreleased.md para fechar"]


def test_release_refuses_when_the_check_fails_and_changes_nothing(tmp_path):
    without_user_line = UNRELEASED.replace("**Para quem usa:** o comando `wlbr novo` existe.\n", "")
    root = make_project(tmp_path, unreleased=without_user_line, index=False)
    problems = release(root, "0.1.0", "2026-12-30")
    assert problems[0].startswith("a conferência reprovou")
    assert not (root / "docs/releases/0.1.0.md").exists()
    assert 'version = "0.1.0"' in (root / "Cargo.toml").read_text(encoding="utf-8")
