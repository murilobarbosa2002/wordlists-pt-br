from hooks.verificar_commit import verificar

CORPO = "Explica o que mudou e por que essa mudança foi necessária para o projeto."


def msg(cabecalho: str, corpo: str = CORPO, rodape: str = "") -> str:
    texto = f"{cabecalho}\n\n{corpo}"
    return f"{texto}\n\n{rodape}" if rodape else texto


def test_mensagem_valida():
    assert verificar(msg("feat(setores): adiciona termos de saude")) == []


def test_corpo_obrigatorio():
    erros = verificar("feat(setores): adiciona termos de saude")
    assert any("corpo" in e for e in erros)


def test_corpo_curto_recusado():
    erros = verificar(msg("fix: corrige", corpo="curto"))
    assert any("corpo" in e for e in erros)


def test_exige_linha_em_branco_antes_do_corpo():
    erros = verificar(f"feat: algo\n{CORPO}")
    assert any("linha em branco" in e for e in erros)


def test_cabecalho_longo():
    erros = verificar(msg("feat: " + "a" * 80))
    assert any("cabeçalho" in e for e in erros)


def test_coautor_recusado_em_qualquer_caixa():
    for rodape in ("Co-Authored-By: Alguem <a@b.c>", "co-authored-by: Alguem <a@b.c>"):
        erros = verificar(msg("feat: algo", rodape=rodape))
        assert any("Co-Authored-By" in e for e in erros)


def test_atribuicao_de_ia_recusada():
    erros = verificar(msg("feat: algo", rodape="Generated with [Claude Code](https://x)"))
    assert erros


def test_email_anthropic_recusado():
    erros = verificar(msg("feat: algo", rodape="Assinado: noreply@anthropic.com"))
    assert erros


def test_mensagem_vazia():
    assert verificar("# só comentário") == ["a mensagem de commit está vazia"]


def test_merge_e_ignorado():
    assert verificar("Merge branch 'main' into feature") == []
