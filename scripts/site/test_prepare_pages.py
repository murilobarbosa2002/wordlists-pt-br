from pathlib import Path

import pytest
from prepare_pages import PAGES_WITH_ANOTHER_PATH, REPOSITORY_URL, PageProblem, find_pages, rewrite_page, write_pages


@pytest.fixture
def root(tmp_path):
    for path in PAGES_WITH_ANOTHER_PATH:
        page = tmp_path / path
        page.parent.mkdir(parents=True, exist_ok=True)
        page.write_text("# Página\n", encoding="utf-8")
    (tmp_path / "docs" / "guide").mkdir()
    (tmp_path / "docs" / "guide" / "page.md").write_text("# Guia\n", encoding="utf-8")
    (tmp_path / "justfile").write_text("", encoding="utf-8")
    (tmp_path / "scripts").mkdir()
    return tmp_path


def rewrite(root, source, text):
    return rewrite_page(root, find_pages(root), source, text)


@pytest.mark.parametrize(
    ("source", "link", "expected"),
    [
        ("docs/guide/page.md", "../../SECURITY.md#prazos", "../security-policy.md#prazos"),
        ("docs/guide/page.md", "../README.md", "../map.md"),
        ("README.md", "docs/guide/page.md", "guide/page.md"),
        ("README.md", "lists/frameworks/README.md#cuidados", "lists/technology.md#cuidados"),
        ("third-party/raft/README.md", "../README.md", "third-party.md"),
        ("docs/guide/page.md", "../../justfile", f"{REPOSITORY_URL}/blob/main/justfile"),
        ("docs/guide/page.md", "../../scripts", f"{REPOSITORY_URL}/tree/main/scripts"),
        ("docs/guide/page.md", "https://exemplo.com.br/README.md", "https://exemplo.com.br/README.md"),
        ("docs/guide/page.md", "#prazos", "#prazos"),
    ],
)
def test_a_link_works_on_the_site(root, source, link, expected):
    assert rewrite(root, source, f"[texto]({link})") == f"[texto]({expected})"


@pytest.mark.parametrize("code", ["`[texto](../nada.md)`", "```md\n[texto](../nada.md)\n```", "````md\n```\n[a](../nada.md)\n```\n````", "~~~md\n[texto](../nada.md)\n~~~"])
def test_a_link_inside_code_stays_as_it_is(root, code):
    assert rewrite(root, "docs/guide/page.md", code) == code


def test_a_link_after_code_is_rewritten(root):
    text = "`código` e [regras](../../SECURITY.md)"
    assert rewrite(root, "docs/guide/page.md", text) == "`código` e [regras](../security-policy.md)"


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("| Linha | Passa |\n| --- | --- |\n| `a\\|b\\|c` | 1 |\n", "| Linha | Passa |\n| --- | --- |\n| `a|b|c` | 1 |\n"),
        ("| Linha |\n| --- |\n| `a` |\n| `b\\|c` |\n", "| Linha |\n| --- |\n| `a` |\n| `b|c` |\n"),
        ("> | Linha |\n> | --- |\n> | `a\\|b` |\n", "> | Linha |\n> | --- |\n> | `a|b` |\n"),
        ("| `a\\|b` | Passa |\n| :-- | --: |\n", "| `a|b` | Passa |\n| :-- | --: |\n"),
        ("Linha | Passa\n--- | ---\n``a\\|`b`` | 1\n", "Linha | Passa\n--- | ---\n``a|`b`` | 1\n"),
        ("- Um.\n\n    | Linha |\n    | --- |\n    | `a\\|b` |\n", "- Um.\n\n    | Linha |\n    | --- |\n    | `a|b` |\n"),
    ],
)
def test_a_bar_in_the_code_of_a_table_loses_its_backslash(root, text, expected):
    assert rewrite(root, "docs/guide/page.md", text) == expected


@pytest.mark.parametrize(
    "text",
    [
        "Rode `grep 'a\\|b'`.\n",
        "| Linha |\n| --- |\n| `a` |\n\nRode `grep 'a\\|b'`.\n",
        "| Linha |\n| --- |\n| a\\|b |\n",
        "```bash\ngrep 'a\\|b' | sort\n```\n",
        "```md\n| Linha |\n| --- |\n| `a\\|b` |\n```\n",
        "Um `a\\|b`\n---\n",
        "- Rode `grep 'a\\|b'`.\n- Rode `sort | uniq`.\n",
    ],
)
def test_a_bar_outside_the_code_of_a_table_stays_as_it_is(root, text):
    assert rewrite(root, "docs/guide/page.md", text) == text


def test_a_passage_only_for_github_leaves_the_site(root):
    text = "Um.\n\n<!-- só no GitHub -->\nLeia no site.\n<!-- fim -->\n\nDois.\n"
    assert rewrite(root, "README.md", text) == "Um.\n\nDois.\n"


def test_a_link_to_a_missing_file_is_refused(root):
    with pytest.raises(PageProblem, match="docs/guide/page.md: o link ../nada.md"):
        rewrite(root, "docs/guide/page.md", "[texto](../nada.md)")


@pytest.mark.parametrize(
    ("text", "advice"),
    [
        ("1. Um.\n   - Dentro.\n", "4 espaços"),
        ("- Um.\n\n  ```bash\n  ls\n  ```\n", "4 espaços"),
        ("1. Um.\n\n    Mais.\n2. Dois.\n", "linha em branco"),
        ("![tela](tela.png)", "imagem"),
        ("[segurança](/SECURITY.md)", "relativo"),
        ('[segurança](../../SECURITY.md "Política")', "título"),
        ("<!-- só no GitHub -->\nUm.\n\n## Dois\n", "par"),
        ("Um.\n<!-- fim -->\n", "par"),
        ("<!-- só no GitHub -->\nUm.\n\nDois.\n\n<!-- só no GitHub -->\nTrês.\n<!-- fim -->\n", "par"),
    ],
)
def test_what_would_break_on_the_site_is_refused(root, text, advice):
    with pytest.raises(PageProblem, match=advice):
        rewrite(root, "docs/guide/page.md", text)


@pytest.mark.parametrize("text", ["1. Um.\n\n    Mais.\n\n2. Dois\n    itens.\n3. Três.\n", "- Desde\n  2025. Nada mudou.\n", "```yaml\nnav:\n  - Início: index.md\n```\n", "![selo](https://exemplo.com.br/selo.svg)"])
def test_what_works_on_the_site_stays_as_it_is(root, text):
    assert rewrite(root, "docs/guide/page.md", text) == text


def test_a_page_that_changed_place_is_refused(root, tmp_path):
    (root / "SECURITY.md").unlink()
    with pytest.raises(PageProblem, match="falta SECURITY.md"):
        write_pages(root, tmp_path / "site")


def test_a_page_that_left_the_repository_leaves_the_site(root, tmp_path):
    destination = tmp_path / "site"
    write_pages(root, destination)
    (root / "docs" / "guide" / "page.md").unlink()
    write_pages(root, destination)
    assert not (destination / "guide" / "page.md").exists()
    assert (destination / "index.md").exists()


def test_a_broken_link_keeps_the_previous_pages(root, tmp_path):
    destination = tmp_path / "site"
    write_pages(root, destination)
    (root / "docs" / "guide" / "page.md").write_text("[texto](../nada.md)\n", encoding="utf-8")
    with pytest.raises(PageProblem):
        write_pages(root, destination)
    assert (destination / "guide" / "page.md").read_text(encoding="utf-8") == "# Guia\n"


def test_two_files_never_become_the_same_page():
    pages = find_pages(Path(__file__).resolve().parents[2])
    assert len(set(pages.values())) == len(pages)
