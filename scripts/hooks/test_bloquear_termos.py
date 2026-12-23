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


import os
import subprocess
import sys
from pathlib import Path

SCRIPT = Path(__file__).parent / "bloquear_termos.py"
AMBIENTE = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
GIT = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]


def executar(*argumentos, pasta):
    return subprocess.run(
        [*GIT, *argumentos],
        cwd=pasta,
        check=True,
        env=AMBIENTE,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def criar_repositorio_com_worktree(base):
    principal = base / "principal"
    principal.mkdir()
    executar("init", "-q", pasta=principal)
    executar("commit", "-q", "--allow-empty", "-m", "inicio", pasta=principal)
    worktree = base / "worktree"
    executar("worktree", "add", "-q", "-b", "outra", str(worktree), pasta=principal)
    return principal, worktree


def rodar_hook(pasta):
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--staged"],
        cwd=pasta,
        env=AMBIENTE,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def test_hook_bloqueia_numa_worktree_sem_copiar_a_lista(tmp_path):
    principal, worktree = criar_repositorio_com_worktree(tmp_path)
    (principal / ".git" / "bloqueio-clientes.txt").write_text("acme\n", encoding="utf-8")
    (worktree / "lista.txt").write_text("rota acme admin\n", encoding="utf-8")
    executar("add", "lista.txt", pasta=worktree)

    resultado = rodar_hook(worktree)

    assert resultado.returncode == 1
    assert "acme" in resultado.stderr


def test_hook_bloqueia_no_repositorio_principal(tmp_path):
    principal, _ = criar_repositorio_com_worktree(tmp_path)
    (principal / ".git" / "bloqueio-clientes.txt").write_text("acme\n", encoding="utf-8")
    (principal / "lista.txt").write_text("acme\n", encoding="utf-8")
    executar("add", "lista.txt", pasta=principal)

    assert rodar_hook(principal).returncode == 1


def test_hook_avisa_sem_bloquear_quando_a_lista_nao_existe(tmp_path):
    principal, worktree = criar_repositorio_com_worktree(tmp_path)
    (worktree / "lista.txt").write_text("acme\n", encoding="utf-8")
    executar("add", "lista.txt", pasta=worktree)

    resultado = rodar_hook(worktree)

    assert resultado.returncode == 0
    assert "aviso" in resultado.stderr
