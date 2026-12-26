use std::fs;

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

#[test]
fn generate_writes_the_lists_and_checks_sync() {
    let root = tempfile::tempdir().unwrap();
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
    let root = tempfile::tempdir().unwrap();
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
