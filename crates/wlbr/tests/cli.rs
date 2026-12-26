use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

fn root_with_config() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("config");
    fs::create_dir_all(&config).unwrap();
    let repository_config = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config");
    for file in ["collection.toml", "domains.toml", "stoplist.txt"] {
        fs::copy(repository_config.join(file), config.join(file)).unwrap();
    }
    root
}

#[test]
fn generate_writes_the_lists_and_checks_sync() {
    let root = root_with_config();
    fs::create_dir_all(root.path().join("sectors")).unwrap();
    fs::write(
        root.path().join("sectors/finance.txt"),
        "# termos\nboleto\nnota-fiscal\npix\n",
    )
    .unwrap();

    cargo_bin_cmd!("wlbr")
        .args(["--root"])
        .arg(root.path())
        .arg("generate")
        .assert()
        .success();

    let list = fs::read_to_string(root.path().join("content/directories.txt")).unwrap();
    assert!(list.starts_with("boleto\nnota-fiscal\npix"));
    assert!(list.contains("nota_fiscal"));
    assert!(
        !root.path().join("content/directories-top1k.txt").exists(),
        "lista pequena não precisa de top1k"
    );

    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .args(["generate", "--check"])
        .assert()
        .success();

    fs::write(root.path().join("content/directories.txt"), "editado-a-mao").unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .args(["generate", "--check"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("fora de sincronia"));
}

#[test]
fn verify_reports_duplicates_and_personal_data() {
    let root = root_with_config();
    fs::create_dir_all(root.path().join("sectors")).unwrap();
    fs::write(
        root.path().join("sectors/health.txt"),
        "paciente\npaciente\n529.982.247-25\n",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .arg("verify")
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("duplicada").and(predicate::str::contains("dado pessoal")),
        );
}

#[test]
fn collect_refuses_an_empty_domain_sample() {
    let root = root_with_config();
    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .arg("collect")
        .assert()
        .failure()
        .stderr(predicate::str::contains("nenhum domínio configurado"));
}

#[test]
fn collect_refuses_a_sector_name_that_leaves_the_raw_folder() {
    let root = root_with_config();
    fs::write(
        root.path().join("config/domains.toml"),
        "[[sector]]\nname = \"../../outside\"\nquota = 1\ndomains = [\"exemplo.com.br\"]\n",
    )
    .unwrap();
    let outside = root.path().join("outside.tsv");
    fs::write(&outside, "conteúdo anterior").unwrap();

    let result = cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .args(["collect", "--base-url", "http://127.0.0.1:9/cdx"])
        .assert();

    assert_eq!(fs::read_to_string(&outside).unwrap(), "conteúdo anterior");
    assert!(!root.path().join("data").exists());
    result
        .code(1)
        .stderr(predicate::str::contains("nome de setor inválido"));
}

#[test]
fn pipeline_normalizes_ranks_and_generates() {
    let root = root_with_config();
    let raw = root.path().join("data/raw");
    fs::create_dir_all(&raw).unwrap();
    let mut tsv = String::new();
    for domain in ["a.gov.br", "b.gov.br", "c.gov.br"] {
        for _ in 0..2 {
            writeln!(tsv, "{domain}\tpath\tPainel-Administrativo").unwrap();
            writeln!(tsv, "{domain}\tparameter\tpedido_id").unwrap();
            writeln!(tsv, "{domain}\tpath\t2024-03-12").unwrap();
        }
    }
    fs::write(raw.join("government.tsv"), tsv).unwrap();

    for command in ["normalize", "rank", "generate"] {
        cargo_bin_cmd!("wlbr")
            .arg("--root")
            .arg(root.path())
            .arg(command)
            .assert()
            .success();
    }
    let ranking = fs::read_to_string(root.path().join("ranking/ranking.tsv")).unwrap();
    assert!(ranking.contains("path\tpainel-administrativo\t6\t3"));
    assert!(!ranking.contains("2024"));
    let list = fs::read_to_string(root.path().join("content/directories.txt")).unwrap();
    assert!(list.starts_with("painel-administrativo"));
    assert!(!list.contains("2024"));
}

#[test]
fn benchmark_says_it_is_not_implemented() {
    cargo_bin_cmd!("wlbr")
        .arg("benchmark")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("não implementado"));
}

fn root_with_three_lists() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, content) in [
        ("content/directories.txt", "login\npainel\n"),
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
            .arg("--root")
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
        .arg("--root")
        .arg(root.path())
        .arg("combine")
        .assert()
        .failure()
        .stderr(predicate::str::contains("common_pt-br.txt"));
}
