from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

PROBLEMS_FOUND = 1
GUIDE = "docs/contributing/writing.md"

PATTERNS = [
    (r"é importante (?:notar|destacar|ressaltar|lembrar|observar|mencionar|salientar)", "corte a abertura e diga o fato"),
    (r"vale (?:a pena )?(?:notar|destacar|ressaltar|lembrar|mencionar)", "corte a abertura e diga o fato"),
    (
        r"(?:tem|têm|desempenha|desempenham|exerce|exercem) um papel (?:fundamental|importante|essencial|central)",
        "diga o que acontece sem isso",
    ),
    (r"no mundo (?:atual|de hoje|moderno)|em constante (?:evolução|transformação)", "corte o contexto genérico"),
    (r"crucia(?:l|is)|pivotal|multifacetad[oa]s?|inovador(?:a|es|as)?|sinergia|alavanc\w+|potencializ\w+", "ponha a medida ou o fato"),
    (r"em suma|em resumo|em conclusão|concluindo(?=,)", "o texto já disse: corte o fecho"),
    (r"não (?:é|são|se trata) (?:apenas|só|somente) [^.!?]{1,80}?,\s+(?:mas|é|são)", "diga só o que é"),
    (r"a verdade é que|aqui está o (?:ponto|segredo)|o que realmente importa", "vá direto ao ponto"),
    (r"(?:estudos|pesquisas) (?:mostram|apontam|indicam)|especialistas (?:dizem|afirmam|apontam)", "cite a fonte com link"),
    (r"espero ter ajudado|fico à disposição|ótima pergunta|conforme solicitado", "resto de conversa: corte"),
]
FINAL_GERUND = re.compile(
    r",\s+(?:garantindo|promovendo|fomentando|reforçando|destacando|ressaltando|evidenciando|possibilitando|proporcionando)\b",
    re.IGNORECASE,
)
PHRASES = [(re.compile(rf"\b(?:{pattern.replace(' ', r'\s+')})\b", re.IGNORECASE), advice) for pattern, advice in PATTERNS]
SYMBOLS = [
    (re.compile("[\U0001f000-\U0001faff\u2600-\u27bf\u2190-\u21ff]"), "sem emoji nem seta"),
    (re.compile("[\u201c\u201d\u2018\u2019]"), "use aspas retas"),
    (re.compile("\u2014"), "use vírgula, dois-pontos ou outra frase"),
]
FRONT_MATTER = re.compile(r"\A---\n.*?\n---\n", re.DOTALL)
CODE = re.compile(r"```.*?```|`[^`\n]*`", re.DOTALL)
QUOTE = re.compile(r'"[^"]{1,200}"')
EMPTY_CELL = re.compile("\\|\\s*\u2014\\s*(?=\\|)")


def blank(match: re.Match[str]) -> str:
    return re.sub(r"[^\n]", " ", match[0])


def find_problems(text: str) -> list[tuple[int, str, str]]:
    prose = text
    for ignored in (FRONT_MATTER, CODE, EMPTY_CELL):
        prose = ignored.sub(blank, prose)
    unquoted = QUOTE.sub(blank, prose)
    checks = [(prose, SYMBOLS), (unquoted, [*PHRASES, (FINAL_GERUND, "conte o efeito em outra frase, se ele for real")])]
    found = [
        (source.count("\n", 0, match.start()) + 1, " ".join(match[0].split()), advice)
        for source, patterns in checks
        for pattern, advice in patterns
        for match in pattern.finditer(source)
    ]
    return sorted(found)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="check_writing")
    parser.add_argument("files", nargs="+", type=Path)
    files = parser.parse_args(argv[1:]).files
    problems = [
        f'{path}:{line}: "{excerpt}": {advice}'
        for path in files
        for line, excerpt, advice in find_problems(path.read_text(encoding="utf-8"))
    ]
    if not problems:
        return os.EX_OK
    print(f"Texto a rever (veja {GUIDE}):", file=sys.stderr)
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    return PROBLEMS_FOUND


if __name__ == "__main__":
    sys.exit(main(sys.argv))
