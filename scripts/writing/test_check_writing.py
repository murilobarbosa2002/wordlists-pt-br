import pytest
from check_writing import find_problems, main


def excerpts(text):
    return [(line, excerpt) for line, excerpt, _ in find_problems(text)]


@pytest.mark.parametrize(
    "phrase",
    [
        "É importante notar que a lista muda.",
        "Vale a pena ressaltar o limite.",
        "O filtro tem um papel fundamental.",
        "O filtro é crucial.",
        "O cenário está em constante evolução.",
        "Um gerador inovador.",
        "Isso alavanca o teste.",
        "Em suma, rode o comando.",
        "Concluindo, rode o comando.",
        "Não é apenas uma lista, é uma ferramenta.",
        "Não se trata apenas de velocidade, mas de alcance.",
        "A verdade é que ninguém mede.",
        "Estudos mostram que funciona.",
        "Espero ter ajudado.",
        "O comando confere tudo, garantindo a qualidade.",
    ],
)
def test_a_stock_phrase_is_found(phrase):
    assert len(find_problems(f"Uma linha certa.\n\n{phrase}\n")) == 1
    assert find_problems(f"Uma linha certa.\n\n{phrase}\n")[0][0] == 3


@pytest.mark.parametrize("symbol", ["\u2014", "\u2192", "\u2705", "\U0001f680", "\u201c", "\u2019"])
def test_a_symbol_is_found_even_inside_quotes(symbol):
    assert excerpts(f'Diz "algo {symbol} mais".\n') == [(1, symbol)]


@pytest.mark.parametrize(
    "text",
    [
        "Compare com a tabela, e não com a memória.",
        "Não é uma lista: é um índice.",
        "O sumário fica em sumário.md, em resumos curtos.",
        "O comando apaga a versão antiga, dizendo qual foi.",
        "A garantia vem do teste, que falha sem o conserto.",
        "Não são só as listas que mudam.",
    ],
)
def test_a_text_that_only_looks_like_it_passes(text):
    assert find_problems(text) == []


def test_a_phrase_broken_by_the_line_is_found_where_it_starts():
    assert excerpts("Uma linha.\nAqui vale\n  notar o limite.\n") == [(2, "vale notar")]


def test_what_is_quoted_or_is_code_does_not_count():
    text = 'Corte "vale notar" e "em\nsuma".\n\n`estudos mostram`\n\n```text\nem suma \u2192 fim\n```\n'
    assert find_problems(text) == []


def test_the_front_matter_does_not_count():
    assert excerpts("---\ndescription: em suma \u2014 x\n---\n\nem suma\n") == [(5, "em suma")]


def test_a_dash_alone_in_a_cell_is_an_empty_cell():
    assert find_problems("| a | \u2014 | b |\n| \u2014 | \u2014 |\n") == []
    assert excerpts("| a \u2014 b |\n") == [(1, "\u2014")]


def test_the_command_says_the_file_the_line_and_what_to_do(tmp_path, capsys):
    clean = tmp_path / "clean.md"
    clean.write_text("Rode o comando.\n", encoding="utf-8")
    vague = tmp_path / "vague.md"
    vague.write_text("Certo.\n\nEm suma, rode.\n", encoding="utf-8")
    assert main(["check_writing", str(clean)]) == 0
    assert capsys.readouterr().err == ""
    assert main(["check_writing", str(clean), str(vague)]) == 1
    error = capsys.readouterr().err
    assert "docs/contributing/writing.md" in error
    assert f'{vague}:3: "Em suma": o texto já disse: corte o fecho' in error


def test_no_file_is_a_usage_error(capsys):
    with pytest.raises(SystemExit) as error:
        main(["check_writing"])
    assert error.value.code == 2
    assert "files" in capsys.readouterr().err
