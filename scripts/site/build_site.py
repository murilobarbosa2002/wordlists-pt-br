from __future__ import annotations

import importlib.util
import os
import shutil
import subprocess
import sys
from pathlib import Path

from prepare_pages import PageProblem, write_pages

PROBLEMS_FOUND = 1
REPOSITORY = Path(__file__).resolve().parents[2]
SITE = Path("target") / "site"
PAGES = SITE / "docs"
HTML = SITE / "html"
GENERATOR = "zensical"
INSTALL_GENERATOR = "python -m pip install --require-hashes --only-binary=:all: -r scripts/site/requirements.txt"
SEARCH_CODE = "assets/javascripts/workers/search.*.js"
SEARCH_WITH_ACCENTS = 't.normalize("NFKD").toLowerCase()'
SEARCH_WITHOUT_ACCENTS = 't.normalize("NFKD").replace(/\\p{M}/gu,"").toLowerCase()'


class SiteProblem(Exception):
    pass


def generate_html(root: Path) -> None:
    if importlib.util.find_spec(GENERATOR) is None:
        raise SiteProblem(f"falta o Zensical, que monta o site. Rode: {INSTALL_GENERATOR}")
    if (root / HTML).exists():
        shutil.rmtree(root / HTML)
    result = subprocess.run([sys.executable, "-m", GENERATOR, "build", "--strict", "--clean"], cwd=root, check=False)
    if result.returncode != 0:
        raise SiteProblem("o Zensical recusou o site: o motivo está acima")


def make_search_ignore_accents(html: Path) -> None:
    files = list(html.glob(SEARCH_CODE))
    if len(files) != 1 or files[0].read_text(encoding="utf-8").count(SEARCH_WITH_ACCENTS) != 1:
        raise SiteProblem(
            "o código da busca do Zensical mudou. Veja se ela já ignora acentos: se sim, apague make_search_ignore_accents"
        )
    code = files[0].read_text(encoding="utf-8")
    files[0].write_text(code.replace(SEARCH_WITH_ACCENTS, SEARCH_WITHOUT_ACCENTS), encoding="utf-8", newline="")


def main() -> int:
    try:
        total = write_pages(REPOSITORY, REPOSITORY / PAGES)
        generate_html(REPOSITORY)
        make_search_ignore_accents(REPOSITORY / HTML)
    except (PageProblem, SiteProblem) as error:
        print(error, file=sys.stderr)
        return PROBLEMS_FOUND
    print(f"{total} páginas em {HTML.as_posix()}")
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main())
