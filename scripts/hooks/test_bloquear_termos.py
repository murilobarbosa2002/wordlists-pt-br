from bloquear_termos import dobrar, encontrar, ler_termos


def test_le_termos_ignorando_comentarios_e_vazias():
    assert ler_termos("# clientes\n\nAcme Corp  # exemplo\nFlorianópolis\n") == ["acme corp", "florianopolis"]


def test_ignora_caixa_e_acentos():
    assert dobrar("Florianópolis") == "florianopolis"
    assert encontrar("rota /FLORIANOPOLIS/admin", ["florianopolis"]) == ["florianopolis"]


def test_nada_encontrado():
    assert encontrar("painel administrativo", ["acme"]) == []


def test_varios_termos_sem_repetir():
    assert encontrar("acme e acme e beta", ["beta", "acme"]) == ["acme", "beta"]
