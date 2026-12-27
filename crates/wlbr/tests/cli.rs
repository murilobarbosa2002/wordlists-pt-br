use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use predicates::str::StartsWithPredicate;
use tempfile::TempDir;

const SOURCE_FOLDERS: [&str; 2] = ["vocabulary/sectors", "vocabulary/seeds"];
const LIST_FOLDERS: [&str; 6] = [
    "vocabulary/sectors",
    "vocabulary/seeds",
    "lists/content",
    "lists/parameters",
    "lists/frameworks",
    "lists/combined",
];

const NOT_GENERATED: &str = "o `wlbr generate` não gera (apague, ou mova para a pasta certa): ";
const NOT_COMBINED: &str = "o `wlbr combine` não gera (apague, ou mova para a pasta certa): ";

fn native(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}

fn root_with_a_list_in_every_folder() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for folder in LIST_FOLDERS {
        fs::create_dir_all(root.path().join(native(folder))).unwrap();
        fs::write(
            root.path().join(native(folder)).join("list.txt"),
            "boleto\n",
        )
        .unwrap();
    }
    root
}

#[test]
fn a_missing_or_empty_source_folder_stops_generate_before_it_writes() {
    for folder in SOURCE_FOLDERS {
        let root = root_with_a_list_in_every_folder();
        let source = root.path().join(native(folder));
        fs::remove_file(source.join("list.txt")).unwrap();
        let commands = [vec!["generate"], vec!["generate", "--check"]];
        for arguments in &commands {
            run_in(root.path(), arguments).code(1).stderr(format!(
                "erro: nenhum termo em {folder}/; confira a opção --root\n"
            ));
        }
        fs::remove_dir(&source).unwrap();
        for arguments in &commands {
            run_in(root.path(), arguments)
                .code(1)
                .stderr(error_about_folder(&source));
        }
        assert!(!root.path().join("lists/content/directories.txt").exists());
        assert!(!root.path().join("lists/parameters/parameters.txt").exists());
    }
}

#[test]
fn a_missing_or_empty_list_folder_fails_verify() {
    for folder in LIST_FOLDERS {
        let root = root_with_a_list_in_every_folder();
        let list_folder = root.path().join(native(folder));
        let verify = || {
            cargo_bin_cmd!("wlbr")
                .arg("--root")
                .arg(root.path())
                .arg("verify")
                .assert()
        };
        verify().success();
        fs::remove_file(list_folder.join("list.txt")).unwrap();
        verify()
            .code(1)
            .stderr(predicate::str::contains(list_folder.to_str().unwrap()));
        fs::remove_dir(&list_folder).unwrap();
        verify().code(1).stderr(error_about_folder(&list_folder));
    }
}

#[test]
fn verify_says_what_is_wrong_with_a_term_but_not_in_the_combined_list() {
    let terms = "# nota\nrelatório\nmeu painel\nhttps://loja.exemplo\n/admin\n";
    for (folder, has_comments) in [
        ("vocabulary/sectors", true),
        ("vocabulary/seeds", true),
        ("lists/content", false),
        ("lists/parameters", false),
        ("lists/frameworks", false),
    ] {
        let root = root_with_a_list_in_every_folder();
        let list = root.path().join(native(folder)).join("list.txt");
        fs::write(&list, terms).unwrap();
        let list = list.display();
        let (comment, count) = if has_comments {
            (String::new(), 4)
        } else {
            let problem = "linha 1: começa por #, e esta lista não tem comentários";
            (format!("{list}: {problem}\n"), 5)
        };
        run_in(root.path(), &["verify"]).code(1).stderr(format!(
            "{comment}\
             {list}: linha 2: tem acento, ou um caractere invisível ou fora do ASCII\n\
             {list}: linha 3: tem espaço no meio\n\
             {list}: linha 4: tem ://; escreva só o termo, sem o endereço\n\
             {list}: linha 5: tem barra no começo ou no fim\n\
             {count} problema(s) encontrado(s)\n"
        ));
    }
    let root = root_with_a_list_in_every_folder();
    fs::write(root.path().join("lists/combined/list.txt"), terms).unwrap();
    run_in(root.path(), &["verify"])
        .code(0)
        .stderr("listas ok\n");
}

#[test]
fn verify_refuses_what_is_outside_the_list_folders() {
    for parent in ["lists", "vocabulary"] {
        for outside in ["unknown/list.txt", "list.txt", "LIST.TXT"] {
            let root = root_with_a_list_in_every_folder();
            let parent = root.path().join(parent);
            let list = parent.join(native(outside));
            fs::create_dir_all(list.parent().unwrap()).unwrap();
            fs::write(&list, "boleto\n").unwrap();
            let refused = parent.join(native(outside).components().next().unwrap());
            run_in(root.path(), &["verify"])
                .code(1)
                .stdout("")
                .stderr(format!(
                    "{}: o verify não conhece este caminho; mova-o para uma das pastas de listas ou \
                     cadastre a pasta nova (veja docs/contributing/lists.md)\n\
                     1 problema(s) encontrado(s)\n",
                    refused.display()
                ));
        }
    }
}

#[test]
fn verify_accepts_another_file_beside_the_list_folders() {
    let root = root_with_a_list_in_every_folder();
    fs::write(root.path().join("lists").join("README.md"), "# Listas\n").unwrap();
    run_in(root.path(), &["verify"])
        .code(0)
        .stderr("listas ok\n");
}

#[test]
fn verify_names_the_link_beside_the_list_folders_it_could_not_follow() {
    let root = root_with_a_list_in_every_folder();
    let link = root.path().join("lists").join("unknown");
    link_folder(&link, &root.path().join("missing"));
    run_in(root.path(), &["verify"])
        .code(1)
        .stderr(error_about("lendo", &link));
}

#[test]
fn generate_writes_the_lists_and_checks_sync() {
    let root = tempfile::tempdir().unwrap();
    for folder in SOURCE_FOLDERS {
        fs::create_dir_all(root.path().join(native(folder))).unwrap();
    }
    fs::write(
        root.path().join("vocabulary/sectors/finance.txt"),
        "# termos\nboleto\nnota-fiscal\npix\n",
    )
    .unwrap();
    fs::write(
        root.path().join("vocabulary/seeds/common.txt"),
        "id_cliente\n",
    )
    .unwrap();

    cargo_bin_cmd!("wlbr")
        .args(["--root"])
        .arg(root.path())
        .arg("generate")
        .assert()
        .success();

    let list = fs::read_to_string(root.path().join("lists/content/directories.txt")).unwrap();
    assert!(list.starts_with("boleto\nnota-fiscal\npix"));
    assert!(list.contains("nota_fiscal"));
    assert!(
        !root
            .path()
            .join("lists/content/directories-top1k.txt")
            .exists(),
        "lista pequena não precisa de top1k"
    );

    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .args(["generate", "--check"])
        .assert()
        .success();

    fs::write(
        root.path().join("lists/content/directories.txt"),
        "editado-a-mao",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root.path())
        .args(["generate", "--check"])
        .assert()
        .code(1)
        .stderr(format!(
            "fora de sincronia (rode `wlbr generate`): {}\n",
            native("lists/content").join("directories.txt").display()
        ));
}

fn run_in(root: &Path, arguments: &[&str]) -> assert_cmd::assert::Assert {
    cargo_bin_cmd!("wlbr")
        .arg("--root")
        .arg(root)
        .args(arguments)
        .assert()
}

fn error_about(action: &str, path: &Path) -> impl Predicate<str> {
    predicate::str::starts_with(format!("erro: {action} {}: ", path.display()))
}

fn error_about_folder(folder: &Path) -> StartsWithPredicate {
    predicate::str::starts_with(format!(
        "erro: abrindo a pasta {}; confira a opção --root: ",
        folder.display()
    ))
}

#[cfg(windows)]
fn while_unreadable(file: &Path, check: impl FnOnce()) {
    use std::os::windows::fs::OpenOptionsExt;

    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(file)
        .unwrap();
    check();
    drop(lock);
}

#[cfg(unix)]
fn while_unreadable(file: &Path, check: impl FnOnce()) {
    fs::remove_file(file).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", file).unwrap();
    check();
}

#[cfg(windows)]
fn link_folder(link: &Path, target: &Path) {
    let output = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.components().collect::<PathBuf>())
        .arg(target.components().collect::<PathBuf>())
        .output()
        .unwrap();
    assert!(output.status.success());
}

#[cfg(unix)]
fn link_folder(link: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

fn remove_link(link: &Path) {
    if cfg!(windows) {
        fs::remove_dir(link).unwrap();
    } else {
        fs::remove_file(link).unwrap();
    }
}

#[test]
fn generate_check_calls_a_missing_or_different_list_outdated() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    let relative = native("lists/content").join("directories.txt");
    let list = root.path().join(&relative);
    let outdated = format!(
        "fora de sincronia (rode `wlbr generate`): {}\n",
        relative.display()
    );
    for content in [None, Some("editado\n".as_bytes()), Some(&[0xff, b'\n'])] {
        run_in(root.path(), &["generate"]).success();
        match content {
            None => fs::remove_file(&list).unwrap(),
            Some(bytes) => fs::write(&list, bytes).unwrap(),
        }
        run_in(root.path(), &["generate", "--check"])
            .code(1)
            .stderr(outdated.clone());
    }
}

#[test]
fn generate_check_refuses_a_list_that_generate_does_not_write() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    run_in(root.path(), &["generate"]).success();
    for leftover in [
        native("lists/content").join("old-name.txt"),
        native("lists/content").join("directories-top100.txt"),
        native("lists/parameters").join("parameters-first-pass.txt"),
        native("lists/content").join("parameters.txt"),
        native("lists/content").join("old").join("directories.txt"),
        native("lists/parameters").join("old-name.TXT"),
    ] {
        let list = root.path().join(&leftover);
        fs::create_dir_all(list.parent().unwrap()).unwrap();
        fs::write(&list, "boleto\n").unwrap();
        run_in(root.path(), &["generate"]).success();
        run_in(root.path(), &["generate", "--check"])
            .code(1)
            .stdout("")
            .stderr(format!("{NOT_GENERATED}{}\n", leftover.display()));
        fs::remove_file(&list).unwrap();
        run_in(root.path(), &["generate", "--check"]).success();
    }
}

#[test]
fn generate_check_says_what_is_outdated_and_what_is_left_over() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    run_in(root.path(), &["generate"]).success();
    let content = native("lists/content");
    let parameters = native("lists/parameters");
    for (from, to) in [
        (
            content.join("directories.txt"),
            content.join("old-name.txt"),
        ),
        (
            parameters.join("parameters.txt"),
            parameters.join("old-name.txt"),
        ),
    ] {
        fs::rename(root.path().join(from), root.path().join(to)).unwrap();
    }
    let in_subfolder = content.join("a").join("list.txt");
    fs::create_dir(root.path().join(content.join("a"))).unwrap();
    fs::write(root.path().join(&in_subfolder), "boleto\n").unwrap();
    run_in(root.path(), &["generate", "--check"])
        .code(1)
        .stderr(format!(
            "fora de sincronia (rode `wlbr generate`): {}, {}\n{NOT_GENERATED}{}, {}, {}\n",
            content.join("directories.txt").display(),
            parameters.join("parameters.txt").display(),
            in_subfolder.display(),
            content.join("old-name.txt").display(),
            parameters.join("old-name.txt").display()
        ));
}

#[test]
fn generate_check_says_what_is_outdated_before_a_leftover_it_could_not_read() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    run_in(root.path(), &["generate"]).success();
    let list = native("lists/content").join("directories.txt");
    fs::write(root.path().join(&list), "editado\n").unwrap();
    let broken = root
        .path()
        .join(native("lists/content"))
        .join("old-name.txt");
    link_folder(&broken, &root.path().join("missing"));
    run_in(root.path(), &["generate", "--check"])
        .code(1)
        .stderr(
            predicate::str::starts_with(format!(
                "fora de sincronia (rode `wlbr generate`): {}\n",
                list.display()
            ))
            .and(predicate::str::contains(format!(
                "erro: lendo {}",
                broken.display()
            ))),
        );
}

#[test]
fn generate_check_accepts_another_file_beside_the_generated_lists() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    run_in(root.path(), &["generate"]).success();
    fs::write(root.path().join("lists/content/README.md"), "notas\n").unwrap();
    run_in(root.path(), &["generate", "--check"]).success();
}

#[test]
fn generate_check_calls_the_lists_of_a_missing_folder_outdated() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 1);
    run_in(root.path(), &["generate"]).success();
    fs::remove_dir_all(root.path().join("lists/content")).unwrap();
    run_in(root.path(), &["generate", "--check"])
        .code(1)
        .stderr(format!(
            "fora de sincronia (rode `wlbr generate`): {}\n",
            native("lists/content").join("directories.txt").display()
        ));
}

#[test]
fn generate_check_names_the_list_it_could_not_read() {
    let root = root_with_a_list_in_every_folder();
    let list = root
        .path()
        .join(native("lists/content"))
        .join("directories.txt");
    run_in(root.path(), &["generate"]).success();
    fs::remove_file(&list).unwrap();
    fs::create_dir(&list).unwrap();
    run_in(root.path(), &["generate", "--check"])
        .code(1)
        .stderr(error_about("lendo", &list));
}

#[test]
fn a_misspelled_directive_stops_generate_before_it_writes_and_fails_verify() {
    let problem = "linha 2: diretiva desconhecida; só existem `#! literal`, `#! no-plural`, `#! technology` e `#! action`";
    for folder in SOURCE_FOLDERS {
        let root = root_with_a_list_in_every_folder();
        let list = root.path().join(native(folder)).join("list.txt");
        fs::write(&list, "# marcas\n#!literal\nCorpore.Net\n").unwrap();
        for arguments in [vec!["generate"], vec!["generate", "--check"]] {
            run_in(root.path(), &arguments)
                .code(1)
                .stdout("")
                .stderr(format!("erro: {}: {problem}\n", list.display()));
        }
        assert!(!root.path().join("lists/content/directories.txt").exists());
        assert!(!root.path().join("lists/parameters/parameters.txt").exists());
        run_in(root.path(), &["verify"]).code(1).stderr(format!(
            "{}: {problem}\n1 problema(s) encontrado(s)\n",
            list.display()
        ));
    }
}

#[test]
fn generate_refuses_a_subfolder_in_the_sources() {
    for folder in SOURCE_FOLDERS {
        let root = root_with_a_list_in_every_folder();
        let source = root.path().join(native(folder));
        let subfolder = source.join("br");
        fs::create_dir(&subfolder).unwrap();
        fs::write(subfolder.join("list.txt"), "pix\n").unwrap();
        for arguments in [vec!["generate"], vec!["generate", "--check"]] {
            run_in(root.path(), &arguments).code(1).stderr(format!(
                "erro: {} é uma subpasta, que o generate não lê; ponha as listas direto em {}\n",
                subfolder.display(),
                source.display()
            ));
        }
        assert!(!root.path().join("lists/content/directories.txt").exists());
    }
}

#[test]
fn generate_names_the_link_it_could_not_follow() {
    let root = root_with_a_list_in_every_folder();
    let link = root.path().join(native("vocabulary/sectors")).join("br");
    link_folder(&link, &root.path().join("missing"));
    run_in(root.path(), &["generate"])
        .code(1)
        .stderr(error_about("lendo", &link));
}

#[test]
fn a_list_with_an_uppercase_extension_is_read() {
    let root = root_with_a_list_in_every_folder();
    let list = root
        .path()
        .join(native("vocabulary/sectors"))
        .join("HEALTH.TXT");
    fs::write(&list, "paciente\npaciente\n").unwrap();
    run_in(root.path(), &["verify"]).code(1).stderr(format!(
        "{}: linha 2: duplicada\n1 problema(s) encontrado(s)\n",
        list.display()
    ));
    run_in(root.path(), &["generate"]).success();
    let generated = fs::read_to_string(root.path().join("lists/content/directories.txt")).unwrap();
    assert!(generated.starts_with("paciente\n"), "{generated}");
    cargo_bin_cmd!("wlbr")
        .current_dir(root.path())
        .args([
            "diff",
            "--seclists",
            "vocabulary/sectors",
            "--list",
            "vocabulary/sectors/HEALTH.TXT",
        ])
        .assert()
        .success()
        .stdout(predicate::str::ends_with(
            "| `vocabulary/sectors/HEALTH.TXT` | 2 | 2 | 0 | 100.0% |\n",
        ));
}

#[test]
fn generate_names_the_source_it_could_not_read() {
    let root = root_with_a_list_in_every_folder();
    let source = root
        .path()
        .join(native("vocabulary/sectors"))
        .join("list.txt");
    fs::write(&source, b"relat\xf3rio\n").unwrap();
    run_in(root.path(), &["generate"])
        .code(1)
        .stderr(error_about("lendo", &source));
    assert!(!root.path().join("lists/content/directories.txt").exists());
}

#[test]
fn generate_names_the_list_or_the_folder_it_could_not_write() {
    let root = root_with_a_list_in_every_folder();
    let folder = root.path().join(native("lists/content"));
    let list = folder.join("directories.txt");
    fs::create_dir(&list).unwrap();
    run_in(root.path(), &["generate"])
        .code(1)
        .stderr(error_about("escrevendo", &list));

    fs::remove_dir_all(&folder).unwrap();
    fs::write(&folder, "").unwrap();
    run_in(root.path(), &["generate"])
        .code(1)
        .stderr(error_about("criando a pasta", &folder));
}

#[test]
fn verify_names_the_list_it_could_not_read() {
    let root = root_with_a_list_in_every_folder();
    let list = root.path().join(native("lists/content")).join("list.txt");
    while_unreadable(&list, || {
        run_in(root.path(), &["verify"])
            .code(1)
            .stderr(error_about("lendo", &list));
    });
}

#[test]
fn verify_says_every_problem_with_the_file_and_the_line() {
    let root = root_with_a_list_in_every_folder();
    let folder = root.path().join(native("vocabulary/sectors"));
    let list = folder.join("health.txt");
    let latin_1 = folder.join("latin-1.txt");
    fs::write(
        &list,
        "paciente\npaciente\n\n  \n\n exame\n529.982.247-25\nclinica\nmedico\nlaudo \nreceita\r\nalta",
    )
    .unwrap();
    fs::write(&latin_1, b"relat\xf3rio\n").unwrap();
    let (list, latin_1) = (list.display(), latin_1.display());
    run_in(root.path(), &["verify"])
        .code(1)
        .stdout("")
        .stderr(format!(
            "{list}: contém CR (use quebra de linha LF)\n\
             {list}: linha 10: espaços nas pontas\n\
             {list}: linha 2: duplicada\n\
             {list}: linha 3: vazia\n\
             {list}: linha 4: vazia\n\
             {list}: linha 5: vazia\n\
             {list}: linha 6: espaços nas pontas\n\
             {list}: linha 7: parece conter dado pessoal\n\
             {list}: sem quebra de linha no final\n\
             {latin_1}: não é UTF-8 válido\n\
             10 problema(s) encontrado(s)\n"
        ));
}

fn root_with_three_lists() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, content) in [
        ("lists/content/directories.txt", "login\npainel\n"),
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
    let combined = root.path().join("lists/combined/directories.txt");
    assert_eq!(
        fs::read_to_string(&combined).unwrap(),
        "login\npainel\nimages\nAdmin\nportal\n"
    );
    run(&["combine", "--check"]).success();
    fs::write(&combined, "login\n").unwrap();
    run(&["combine", "--check"])
        .code(1)
        .stderr("fora de sincronia (rode `wlbr combine`): lists/combined/directories.txt\n");
}

#[test]
fn combine_names_each_source_it_could_not_read() {
    for source in [
        "lists/content/directories.txt",
        "third-party/raft/raft-medium-directories.txt",
        "third-party/seclists/common_pt-br.txt",
    ] {
        let root = root_with_three_lists();
        let source = root.path().join(native(source));
        fs::remove_file(&source).unwrap();
        run_in(root.path(), &["combine"])
            .code(1)
            .stderr(error_about("lendo", &source));
    }
}

#[test]
fn combine_names_the_list_or_the_folder_it_could_not_write() {
    let root = root_with_three_lists();
    let folder = root.path().join(native("lists/combined"));
    let list = root.path().join(native("lists/combined/directories.txt"));
    fs::create_dir_all(&list).unwrap();
    run_in(root.path(), &["combine"])
        .code(1)
        .stderr(error_about("escrevendo", &list));

    fs::remove_dir_all(&folder).unwrap();
    fs::write(&folder, "").unwrap();
    run_in(root.path(), &["combine"])
        .code(1)
        .stderr(error_about("criando a pasta", &folder));
}

#[test]
fn combine_check_calls_a_missing_or_different_list_outdated() {
    let root = root_with_three_lists();
    let list = root.path().join(native("lists/combined/directories.txt"));
    for content in [None, Some("editado\n".as_bytes()), Some(&[0xff, b'\n'])] {
        run_in(root.path(), &["combine"]).success();
        match content {
            None => fs::remove_file(&list).unwrap(),
            Some(bytes) => fs::write(&list, bytes).unwrap(),
        }
        run_in(root.path(), &["combine", "--check"])
            .code(1)
            .stderr("fora de sincronia (rode `wlbr combine`): lists/combined/directories.txt\n");
    }
}

#[test]
fn combine_check_refuses_a_list_that_combine_does_not_write() {
    let root = root_with_three_lists();
    run_in(root.path(), &["combine"]).success();
    let folder = native("lists/combined");
    for leftover in [
        folder.join("old-name.txt"),
        folder.join("old").join("directories.txt"),
    ] {
        let list = root.path().join(&leftover);
        fs::create_dir_all(list.parent().unwrap()).unwrap();
        fs::write(&list, "boleto\n").unwrap();
        run_in(root.path(), &["combine"]).success();
        run_in(root.path(), &["combine", "--check"])
            .code(1)
            .stdout("")
            .stderr(format!("{NOT_COMBINED}{}\n", leftover.display()));
        fs::remove_file(&list).unwrap();
        run_in(root.path(), &["combine", "--check"])
            .success()
            .stderr("lista combinada em sincronia\n");
    }
}

#[test]
fn combine_check_says_that_a_renamed_list_is_outdated_and_left_over() {
    let root = root_with_three_lists();
    run_in(root.path(), &["combine"]).success();
    let folder = native("lists/combined");
    let old_name = folder.join("old-name.txt");
    fs::rename(
        root.path().join(&folder).join("directories.txt"),
        root.path().join(&old_name),
    )
    .unwrap();
    run_in(root.path(), &["combine", "--check"])
        .code(1)
        .stderr(format!(
            "fora de sincronia (rode `wlbr combine`): lists/combined/directories.txt\n\
             {NOT_COMBINED}{}\n",
            old_name.display()
        ));
}

#[test]
fn combine_check_says_what_is_outdated_before_a_leftover_it_could_not_read() {
    let root = root_with_three_lists();
    run_in(root.path(), &["combine"]).success();
    let folder = root.path().join(native("lists/combined"));
    fs::write(folder.join("directories.txt"), "editado\n").unwrap();
    let broken = folder.join("old-name.txt");
    link_folder(&broken, &root.path().join("missing"));
    run_in(root.path(), &["combine", "--check"]).code(1).stderr(
        predicate::str::starts_with(
            "fora de sincronia (rode `wlbr combine`): lists/combined/directories.txt\n",
        )
        .and(predicate::str::contains(format!(
            "erro: lendo {}",
            broken.display()
        ))),
    );
}

#[test]
fn combine_check_names_the_list_it_could_not_read() {
    let root = root_with_three_lists();
    let list = root.path().join(native("lists/combined/directories.txt"));
    fs::create_dir_all(&list).unwrap();
    run_in(root.path(), &["combine", "--check"])
        .code(1)
        .stderr(error_about("lendo", &list));
}

#[test]
fn combine_check_names_the_list_it_could_not_reach() {
    let root = root_with_three_lists();
    let folder = root.path().join(native("lists/combined"));
    link_folder(&folder, &folder);
    run_in(root.path(), &["combine", "--check"])
        .code(1)
        .stderr(error_about(
            "lendo",
            &root.path().join(native("lists/combined/directories.txt")),
        ));
}

#[test]
fn diff_names_the_seclists_file_it_could_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let seclists = folder.path().join("seclists");
    let file = seclists.join("common.txt");
    let list = folder.path().join("list.txt");
    fs::create_dir(&seclists).unwrap();
    fs::write(&file, "admin\n").unwrap();
    fs::write(&list, "admin\n").unwrap();
    while_unreadable(&file, || {
        cargo_bin_cmd!("wlbr")
            .arg("diff")
            .arg("--seclists")
            .arg(&seclists)
            .arg("--list")
            .arg(&list)
            .assert()
            .code(1)
            .stdout("")
            .stderr(error_about("lendo", &file));
    });
}

#[test]
fn verify_and_diff_name_the_link_they_could_not_follow() {
    let root = root_with_a_list_in_every_folder();
    let folder = root.path().join(native("lists/frameworks"));
    let subfolder = folder.join("br");
    let list = folder.join("list.txt");
    for target in [subfolder.clone(), folder.join("missing")] {
        link_folder(&subfolder, &target);
        run_in(root.path(), &["verify"])
            .code(1)
            .stderr(error_about("lendo", &subfolder));
        cargo_bin_cmd!("wlbr")
            .arg("diff")
            .arg("--seclists")
            .arg(&folder)
            .arg("--list")
            .arg(&list)
            .assert()
            .code(1)
            .stdout("")
            .stderr(error_about("lendo", &subfolder));
        remove_link(&subfolder);
    }
}

fn written_line(folder: &str, name: &str, lines: usize) -> String {
    let path = native(folder).join(format!("{name}.txt"));
    format!("escrito {} ({lines} linhas)\n", path.display())
}

fn write_sources(root: &Path, terms: usize) -> Vec<String> {
    let lines: Vec<String> = (0..terms).map(|number| format!("termo-{number}")).collect();
    for (folder, content) in [
        (
            "vocabulary/sectors",
            format!("#! literal\n{}\n", lines.join("\n")),
        ),
        ("vocabulary/seeds", "id\n".to_owned()),
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("list.txt"), content).unwrap();
    }
    lines
}

#[test]
fn a_cut_that_the_list_no_longer_reaches_is_outdated_and_removed() {
    let root = tempfile::tempdir().unwrap();
    let list = native("lists/content").join("directories.txt");
    write_sources(root.path(), 10_001);
    run_in(root.path(), &["generate"]).success();
    for (terms, unused) in [(10_000, "directories-top10k"), (1_000, "directories-top1k")] {
        let unused = native("lists/content").join(format!("{unused}.txt"));
        write_sources(root.path(), terms);
        run_in(root.path(), &["generate", "--check"])
            .code(1)
            .stderr(format!(
                "fora de sincronia (rode `wlbr generate`): {}, {}\n",
                list.display(),
                unused.display()
            ));
        run_in(root.path(), &["generate"])
            .success()
            .stdout("")
            .stderr(predicate::str::ends_with(format!(
                "\napagado {} (a lista é curta demais para ele)\n",
                unused.display()
            )));
        assert!(!root.path().join(&unused).exists());
        run_in(root.path(), &["generate", "--check"]).success();
    }
}

#[test]
fn a_first_pass_that_the_list_no_longer_needs_is_outdated_and_removed() {
    let root = tempfile::tempdir().unwrap();
    let first_pass = native("lists/content").join("directories-first-pass.txt");
    write_sources(root.path(), 151);
    run_in(root.path(), &["generate"]).success();
    assert!(root.path().join(&first_pass).exists());
    write_sources(root.path(), 150);
    run_in(root.path(), &["generate", "--check"])
        .code(1)
        .stderr(predicate::str::ends_with(format!(
            ", {}\n",
            first_pass.display()
        )));
    run_in(root.path(), &["generate"])
        .success()
        .stderr(predicate::str::ends_with(format!(
            "\napagado {} (a lista é curta demais para ele)\n",
            first_pass.display()
        )));
    assert!(!root.path().join(&first_pass).exists());
    run_in(root.path(), &["generate", "--check"]).success();
}

#[test]
fn the_first_pass_follows_the_marks_of_each_file() {
    let root = tempfile::tempdir().unwrap();
    write_sources(root.path(), 200);
    let sectors = root.path().join(native("vocabulary/sectors"));
    fs::write(
        sectors.join("1-actions.txt"),
        "#! no-plural\n#! action\nlogout\n",
    )
    .unwrap();
    fs::write(
        sectors.join("2-technology.txt"),
        "#! literal\n#! technology\nlogout\n.env\n",
    )
    .unwrap();
    run_in(root.path(), &["generate"]).success();
    let read = |name: &str| {
        fs::read_to_string(root.path().join(native("lists/content")).join(name)).unwrap()
    };
    let first_pass = read("directories-first-pass.txt");
    assert_eq!(first_pass.lines().count(), 150);
    assert_eq!(first_pass.lines().last(), Some(".env"));
    assert!(!first_pass.lines().any(|term| term == "logout"));
    assert!(read("directories.txt").lines().any(|term| term == "logout"));
}

#[test]
fn generate_removes_nothing_but_its_own_cuts() {
    let root = root_with_a_list_in_every_folder();
    let content = root.path().join(native("lists/content"));
    for name in [
        "directories-top1k.txt",
        "directories-first-pass.txt",
        "directories-top100.txt",
        "notes.md",
    ] {
        fs::write(content.join(name), "boleto\n").unwrap();
    }
    let parameters_cut = root.path().join("lists/parameters/parameters-top10k.txt");
    fs::write(&parameters_cut, "id\n").unwrap();
    run_in(root.path(), &["generate"]).success();
    let mut left: Vec<String> = fs::read_dir(&content)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "directories-top100.txt",
            "directories.txt",
            "list.txt",
            "notes.md"
        ]
    );
    assert!(!parameters_cut.exists());
    assert!(root.path().join("lists/parameters/list.txt").exists());
}

#[test]
fn generate_names_the_cut_it_could_not_remove() {
    let root = root_with_a_list_in_every_folder();
    let cut = root
        .path()
        .join(native("lists/content"))
        .join("directories-top1k.txt");
    fs::create_dir(&cut).unwrap();
    run_in(root.path(), &["generate"])
        .code(1)
        .stderr(predicate::str::contains(format!(
            "\nerro: apagando {}: ",
            cut.display()
        )));
}

#[test]
fn generate_writes_a_cut_only_when_the_list_passes_its_limit() {
    let cases: [(usize, &[(&str, usize)]); 6] = [
        (150, &[("directories", 150)]),
        (
            151,
            &[("directories", 151), ("directories-first-pass", 150)],
        ),
        (
            1_000,
            &[("directories", 1_000), ("directories-first-pass", 150)],
        ),
        (
            1_001,
            &[
                ("directories", 1_001),
                ("directories-top1k", 1_000),
                ("directories-first-pass", 150),
            ],
        ),
        (
            10_000,
            &[
                ("directories", 10_000),
                ("directories-top1k", 1_000),
                ("directories-first-pass", 150),
            ],
        ),
        (
            10_001,
            &[
                ("directories", 10_001),
                ("directories-top10k", 10_000),
                ("directories-top1k", 1_000),
                ("directories-first-pass", 150),
            ],
        ),
    ];
    for (terms, written) in cases {
        let root = tempfile::tempdir().unwrap();
        let lines = write_sources(root.path(), terms);
        let mut messages: String = written
            .iter()
            .map(|(name, count)| written_line("lists/content", name, *count))
            .collect();
        messages.push_str(&written_line("lists/parameters", "parameters", 1));

        cargo_bin_cmd!("wlbr")
            .arg("--root")
            .arg(root.path())
            .arg("generate")
            .assert()
            .success()
            .stdout("")
            .stderr(messages);

        assert_eq!(
            fs::read_dir(root.path().join(native("lists/content")))
                .unwrap()
                .count(),
            written.len()
        );
        for (name, count) in written {
            let list = root
                .path()
                .join(native("lists/content"))
                .join(format!("{name}.txt"));
            let expected = format!("{}\n", lines[..*count].join("\n"));
            assert_eq!(fs::read_to_string(list).unwrap(), expected, "{name}");
        }
    }
}

#[test]
fn every_check_says_that_it_passed() {
    let root = root_with_three_lists();
    for folder in SOURCE_FOLDERS.into_iter().chain(["lists/frameworks"]) {
        fs::create_dir_all(root.path().join(native(folder))).unwrap();
        fs::write(
            root.path().join(native(folder)).join("list.txt"),
            "boleto\n",
        )
        .unwrap();
    }
    let run = |arguments: &[&str]| {
        cargo_bin_cmd!("wlbr")
            .arg("--root")
            .arg(root.path())
            .args(arguments)
            .assert()
            .success()
            .stdout("")
    };
    run(&["generate"]);
    run(&["generate", "--check"]).stderr("listas geradas em sincronia\n");
    run(&["combine"]).stderr("escrito lists/combined/directories.txt (7 linhas)\n");
    run(&["combine", "--check"]).stderr("lista combinada em sincronia\n");
    run(&["verify"]).stderr("listas ok\n");
}

#[test]
fn diff_prints_a_table_with_what_seclists_already_has() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("seclists/web")).unwrap();
    fs::write(
        folder.path().join("seclists/web/common.txt"),
        "# lista\nadmin\n/Login\n",
    )
    .unwrap();
    fs::write(
        folder.path().join("list.txt"),
        "admin\nlogin\npainel\nboleto\npix\n",
    )
    .unwrap();
    let diff = |seclists: &str, list: &str| {
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["diff", "--seclists", seclists, "--list", list])
            .assert()
    };
    diff("seclists", "list.txt").success().stderr("").stdout(
        "| Lista | Termos | Já no `SecLists` | Novos | Sobreposição |\n\
         | --- | --- | --- | --- | --- |\n\
         | `list.txt` | 5 | 2 | 3 | 40.0% |\n",
    );
    diff("missing", "list.txt")
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains("lendo missing"));
    diff("seclists", "missing.txt")
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains("lendo missing.txt"));
}

#[test]
fn diff_refuses_a_seclists_folder_without_lists() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("seclists/web")).unwrap();
    fs::write(folder.path().join("seclists/README.md"), "admin\n").unwrap();
    fs::write(folder.path().join("list.txt"), "admin\n").unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["diff", "--seclists", "seclists", "--list", "list.txt"])
        .assert()
        .code(1)
        .stdout("")
        .stderr("erro: nenhuma lista em seclists; confira a opção --seclists\n");
}

#[test]
fn diff_reads_a_seclists_file_that_is_not_utf_8() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("seclists")).unwrap();
    fs::write(
        folder.path().join("seclists/latin-1.txt"),
        b"relat\xf3rio\nadmin\n",
    )
    .unwrap();
    fs::write(folder.path().join("list.txt"), "admin\npainel\npix\n").unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["diff", "--seclists", "seclists", "--list", "list.txt"])
        .assert()
        .success()
        .stdout(predicate::str::ends_with(
            "| `list.txt` | 3 | 1 | 2 | 33.3% |\n",
        ));
}

fn help_has_line(arguments: &[&str], start: &str, description: &str) -> bool {
    let assertion = cargo_bin_cmd!("wlbr").args(arguments).assert().success();
    String::from_utf8_lossy(&assertion.get_output().stdout)
        .lines()
        .any(|line| line.trim_start().starts_with(start) && line.contains(description))
}

#[test]
fn help_describes_every_command() {
    for (command, about) in [
        ("generate", "Gera as listas finais"),
        ("verify", "Checagens de qualidade das listas"),
        ("combine", "Junta a lista própria, o raft e o SecLists"),
        ("target", "Monta listas sob medida para um teste autorizado"),
        ("diff", "Compara uma lista com o SecLists"),
    ] {
        assert!(help_has_line(&["--help"], command, about), "{command}");
        assert!(help_has_line(&[command, "--help"], about, ""), "{command}");
    }
}

#[test]
fn help_describes_every_option() {
    for (command, option, description) in [
        ("generate", "--root ", "Raiz do repositório das listas"),
        ("generate", "--check ", "arquivos commitados"),
        ("combine", "--check ", "arquivo commitado"),
        (
            "target",
            "--urls ",
            "Arquivo com URLs, como sai do Burp, do httpx ou do katana",
        ),
        ("target", "--output ", "Arquivo novo para os caminhos"),
        ("diff", "--seclists ", "Pasta local do SecLists"),
        ("diff", "--list ", "Arquivo de lista a comparar"),
    ] {
        assert!(
            help_has_line(&[command, "--help"], option, description),
            "{command} {option}"
        );
    }
}
