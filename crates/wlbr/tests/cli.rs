//! Testes de integração: o CLI inteiro contra uma raiz temporária.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

fn raiz_com_config() -> TempDir {
    let d = tempfile::tempdir().unwrap();
    let config = d.path().join("config");
    fs::create_dir_all(&config).unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config");
    for f in ["coleta.toml", "dominios.toml", "stoplist.txt"] {
        fs::copy(repo.join(f), config.join(f)).unwrap();
    }
    d
}

#[test]
fn gerar_cria_listas_e_verifica_sincronia() {
    let d = raiz_com_config();
    fs::create_dir_all(d.path().join("setores")).unwrap();
    fs::write(
        d.path().join("setores/financeiro.txt"),
        "# termos\nboleto\nnota-fiscal\npix\n",
    )
    .unwrap();

    cargo_bin_cmd!("wlbr")
        .args(["--raiz"])
        .arg(d.path())
        .arg("gerar")
        .assert()
        .success();

    let lista = fs::read_to_string(d.path().join("conteudo/diretorios.txt")).unwrap();
    assert!(lista.starts_with("boleto\nnota-fiscal\npix"));
    assert!(lista.contains("nota_fiscal"));
    assert!(
        !d.path().join("conteudo/diretorios-top1k.txt").exists(),
        "lista pequena não precisa de top1k"
    );

    cargo_bin_cmd!("wlbr")
        .arg("--raiz")
        .arg(d.path())
        .args(["gerar", "--verificar"])
        .assert()
        .success();

    fs::write(d.path().join("conteudo/diretorios.txt"), "editado-a-mao").unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--raiz")
        .arg(d.path())
        .args(["gerar", "--verificar"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("fora de sincronia"));
}

#[test]
fn verificar_acusa_duplicada_e_dado_pessoal() {
    let d = raiz_com_config();
    fs::create_dir_all(d.path().join("setores")).unwrap();
    fs::write(
        d.path().join("setores/saude.txt"),
        "paciente\npaciente\n529.982.247-25\n",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--raiz")
        .arg(d.path())
        .arg("verificar")
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("duplicada").and(predicate::str::contains("dado pessoal")),
        );
}

#[test]
fn coletar_recusa_sem_dominios_configurados() {
    let d = raiz_com_config();
    cargo_bin_cmd!("wlbr")
        .arg("--raiz")
        .arg(d.path())
        .arg("coletar")
        .assert()
        .failure()
        .stderr(predicate::str::contains("nenhum domínio configurado"));
}

#[test]
fn pipeline_normaliza_ranqueia_e_gera() {
    let d = raiz_com_config();
    let brutos = d.path().join("dados/brutos");
    fs::create_dir_all(&brutos).unwrap();
    let mut tsv = String::new();
    for dominio in ["a.gov.br", "b.gov.br", "c.gov.br"] {
        for _ in 0..2 {
            writeln!(tsv, "{dominio}\tcaminho\tPainel-Administrativo").unwrap();
            writeln!(tsv, "{dominio}\tparametro\tpedido_id").unwrap();
            writeln!(tsv, "{dominio}\tcaminho\t2024-03-12").unwrap();
        }
    }
    fs::write(brutos.join("governo.tsv"), tsv).unwrap();

    for comando in ["normalizar", "ranquear", "gerar"] {
        cargo_bin_cmd!("wlbr")
            .arg("--raiz")
            .arg(d.path())
            .arg(comando)
            .assert()
            .success();
    }
    let ranking = fs::read_to_string(d.path().join("ranking/ranking.tsv")).unwrap();
    assert!(ranking.contains("caminho\tpainel-administrativo\t6\t3"));
    assert!(!ranking.contains("2024"));
    let lista = fs::read_to_string(d.path().join("conteudo/diretorios.txt")).unwrap();
    assert!(lista.starts_with("painel-administrativo"));
    assert!(!lista.contains("2024"));
}

#[test]
fn benchmark_avisa_que_nao_esta_implementado() {
    cargo_bin_cmd!("wlbr")
        .arg("benchmark")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("não implementado"));
}

fn root_with_three_lists() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, content) in [
        ("conteudo/diretorios.txt", "login\npainel\n"),
        (
            "third-party/raft/raft-medium-directories.txt",
            "images\nlogin\nAdmin\n",
        ),
        ("third-party/seclists/common_pt-br.txt", "painel\nportal\n"),
    ] {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }
    root
}

#[test]
fn combine_writes_the_three_lists_in_order_and_checks_sync() {
    let root = root_with_three_lists();
    let run = |arguments: &[&str]| {
        cargo_bin_cmd!("wlbr")
            .arg("--raiz")
            .arg(root.path())
            .args(arguments)
            .assert()
    };
    run(&["combine", "--check"]).failure();
    run(&["combine"]).success();
    let combined = root.path().join("combined/directories.txt");
    assert_eq!(
        fs::read_to_string(&combined).unwrap(),
        "login\npainel\nimages\nAdmin\nportal\n"
    );
    run(&["combine", "--check"]).success();
    fs::write(&combined, "login\n").unwrap();
    run(&["combine", "--check"])
        .code(1)
        .stderr(predicate::str::contains("fora de sincronia"));
}

#[test]
fn combine_names_the_missing_list() {
    let root = root_with_three_lists();
    fs::remove_file(root.path().join("third-party/seclists/common_pt-br.txt")).unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--raiz")
        .arg(root.path())
        .arg("combine")
        .assert()
        .failure()
        .stderr(predicate::str::contains("common_pt-br.txt"));
}
