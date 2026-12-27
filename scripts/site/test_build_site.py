import re
from pathlib import Path

import build_site
import pytest
from build_site import (
    HTML,
    PROBLEMS_FOUND,
    SiteProblem,
    generate_html,
    main,
    make_search_ignore_accents,
)
from prepare_pages import PAGES_WITH_ANOTHER_PATH

SEARCH_CODE = 't.normalize("NFKD").toLowerCase()'
SEARCH_CODE_WITHOUT_ACCENTS = r't.normalize("NFKD").replace(/\p{M}/gu,"").toLowerCase()'


@pytest.fixture
def search_code(tmp_path):
    path = tmp_path / "assets" / "javascripts" / "workers" / "search.0a1b2c.min.js"
    path.parent.mkdir(parents=True)
    path.write_text(f"function f(t){{return {SEARCH_CODE}}}", encoding="utf-8")
    return path


def test_the_search_ignores_accents(tmp_path, search_code):
    make_search_ignore_accents(tmp_path)
    assert search_code.read_text(encoding="utf-8") == f"function f(t){{return {SEARCH_CODE_WITHOUT_ACCENTS}}}"


@pytest.mark.parametrize("code", ["", SEARCH_CODE * 2, SEARCH_CODE_WITHOUT_ACCENTS])
def test_a_search_code_that_changed_is_refused(tmp_path, search_code, code):
    search_code.write_text(code, encoding="utf-8")
    with pytest.raises(SiteProblem, match="mudou"):
        make_search_ignore_accents(tmp_path)


def test_a_site_without_search_code_is_refused(tmp_path):
    with pytest.raises(SiteProblem, match="mudou"):
        make_search_ignore_accents(tmp_path)


def test_a_missing_generator_says_what_to_install(tmp_path, monkeypatch):
    monkeypatch.setattr(build_site, "GENERATOR", "generator_that_does_not_exist")
    with pytest.raises(SiteProblem, match="requirements.txt"):
        generate_html(tmp_path)


@pytest.fixture
def use_generator(tmp_path, monkeypatch):
    def install(code):
        package = tmp_path / "fake_generator"
        package.mkdir()
        (package / "__init__.py").write_text("", encoding="utf-8")
        (package / "__main__.py").write_text(code, encoding="utf-8")
        monkeypatch.syspath_prepend(tmp_path)
        monkeypatch.setenv("PYTHONPATH", str(tmp_path))
        monkeypatch.setattr(build_site, "GENERATOR", "fake_generator")

    return install


def test_a_generator_that_fails_fails_the_site(tmp_path, use_generator):
    use_generator("raise SystemExit(1)")
    with pytest.raises(SiteProblem, match="recusou"):
        generate_html(tmp_path)


def test_the_whole_build(tmp_path, monkeypatch, use_generator):
    for path in PAGES_WITH_ANOTHER_PATH:
        page = tmp_path / path
        page.parent.mkdir(parents=True, exist_ok=True)
        page.write_text("# Página\n", encoding="utf-8")
    old_page = tmp_path / HTML / "page-that-left.html"
    old_page.parent.mkdir(parents=True)
    old_page.write_text("", encoding="utf-8")
    use_generator(
        "import sys\n"
        "from pathlib import Path\n"
        "code = Path('target/site/html/assets/javascripts/workers/search.0a1b2c.min.js')\n"
        "code.parent.mkdir(parents=True)\n"
        f"code.write_text({SEARCH_CODE!r}, encoding='utf-8')\n"
        "sys.exit('--strict' not in sys.argv)\n"
    )
    monkeypatch.setattr(build_site, "REPOSITORY", tmp_path)
    assert main() == 0
    assert not old_page.exists()
    [code] = (tmp_path / HTML).rglob("search.*.js")
    assert code.read_text(encoding="utf-8") == SEARCH_CODE_WITHOUT_ACCENTS


@pytest.fixture
def repository(tmp_path, monkeypatch):
    for path in PAGES_WITH_ANOTHER_PATH:
        page = tmp_path / path
        page.parent.mkdir(parents=True, exist_ok=True)
        page.write_text("# Página\n", encoding="utf-8")
    monkeypatch.setattr(build_site, "REPOSITORY", tmp_path)
    return tmp_path


def test_a_broken_link_stops_before_the_generator(repository, monkeypatch, capsys):
    (repository / "SECURITY.md").write_text("[texto](nada.md)\n", encoding="utf-8")
    monkeypatch.setattr(build_site, "generate_html", lambda root: pytest.fail("o site foi montado"))
    assert main() == PROBLEMS_FOUND
    assert "SECURITY.md: o link nada.md" in capsys.readouterr().err


def test_a_missing_generator_is_a_message_and_not_a_traceback(repository, monkeypatch, capsys):
    monkeypatch.setattr(build_site, "GENERATOR", "generator_that_does_not_exist")
    assert main() == PROBLEMS_FOUND
    assert "falta o Zensical" in capsys.readouterr().err


def test_every_folder_in_the_menu_has_a_title():
    menu = (Path(__file__).resolve().parents[2] / "mkdocs.yml").read_text(encoding="utf-8")
    assert re.findall(r"^ *- \S+/$", menu, re.MULTILINE) == []
    assert len(re.findall(r"^ *- [^:\n]+: \S+/$", menu, re.MULTILINE)) == 4
