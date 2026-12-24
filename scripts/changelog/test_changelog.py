import pytest
from changelog import (
    NO_CHANGES_SUMMARY,
    build_index,
    check,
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


def test_release_refuses_when_the_check_fails_and_changes_nothing(tmp_path):
    without_user_line = UNRELEASED.replace("**Para quem usa:** o comando `wlbr novo` existe.\n", "")
    root = make_project(tmp_path, unreleased=without_user_line, index=False)
    problems = release(root, "0.1.0", "2026-12-30")
    assert problems[0].startswith("a conferência reprovou")
    assert not (root / "docs/releases/0.1.0.md").exists()
    assert 'version = "0.1.0"' in (root / "Cargo.toml").read_text(encoding="utf-8")
