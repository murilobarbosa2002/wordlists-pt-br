use std::fs;
use std::path::Path;

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;

const URLS: &str = "https://loja.exemplo/cliente/529.982.247-25/boleto?id_pedido=1\n";

fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn target_writes_paths_and_parameters_side_by_side() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("urls.txt");
    fs::write(&source, URLS).unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("target")
        .arg("--urls")
        .arg(&source)
        .arg("--output")
        .arg(folder.path().join("alvo.txt"))
        .assert()
        .success()
        .stderr(
            predicate::str::contains("1 linhas com documento")
                .and(predicate::str::contains("numa URL: 1"))
                .and(predicate::str::contains("529").not()),
        );
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["boleto", "cliente", "boletos", "clientes"]
    );
    assert_eq!(
        read_lines(&folder.path().join("alvo-parameters.txt")),
        ["id_pedido", "idPedido", "idpedido"]
    );
    assert_eq!(fs::read_to_string(&source).unwrap(), URLS);
}

#[test]
fn target_says_the_line_of_a_password_and_never_the_password() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .write_stdin("https://loja.exemplo/painel\nhttps://loja.exemplo/entrar?senha=Abc123\n")
        .assert()
        .success()
        .stdout("")
        .stderr(
            predicate::str::contains(
                "1 linhas com documento, e-mail, conta ou senha numa URL: 2\n",
            )
            .and(predicate::str::contains("Abc123").not()),
        );
    assert_eq!(
        read_lines(&folder.path().join("alvo-parameters.txt")),
        ["senha"]
    );
}

#[test]
fn target_reads_the_output_of_other_tools_as_it_comes() {
    let plain = "https://loja.exemplo/pedidos?pagina=1&ordem=nome\nhttps://loja.exemplo/clientes\n";
    let httpx = r#"{"timestamp":"2026-12-27T17:00:00Z","url":"https://loja.exemplo/pedidos?pagina=1\u0026ordem=nome","input":"loja.exemplo","path":"/pedidos","status_code":200}
{"timestamp":"2026-12-27T17:00:01Z","url":"https://loja.exemplo/clientes","input":"loja.exemplo","path":"/clientes","status_code":200}
"#;
    let katana = r#"{"timestamp":"2026-12-27T17:00:00Z","request":{"method":"GET","endpoint":"https://loja.exemplo/pedidos?pagina=1\u0026ordem=nome","tag":"a","source":"https://loja.exemplo/"}}
{"timestamp":"2026-12-27T17:00:01Z","request":{"method":"GET","endpoint":"https://loja.exemplo/clientes","tag":"a","source":"https://loja.exemplo/"}}
"#;
    let table = "metodo,url,status\nGET,https://loja.exemplo/pedidos?pagina=1&ordem=nome,200\nGET,\"https://loja.exemplo/clientes\",200\n";
    let lists_of = |text: &str| {
        let folder = tempfile::tempdir().unwrap();
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", "alvo.txt"])
            .write_stdin(text)
            .assert()
            .success();
        ["alvo.txt", "alvo-parameters.txt"].map(|name| read_lines(&folder.path().join(name)))
    };
    let expected = lists_of(plain);
    assert_eq!(expected[1][..2], ["ordem", "pagina"]);
    for text in [httpx, katana, table] {
        assert_eq!(lists_of(text), expected, "{text}");
    }
}

#[test]
fn target_says_the_line_of_a_password_wherever_the_url_is() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .write_stdin(
            "metodo,url\nGET,https://loja.exemplo/conta?senha=Abc123\n\
             {\"url\":\"https://loja.exemplo/a\",\"origem\":\"https://loja.exemplo/b?senha=Abc123\"}\n",
        )
        .assert()
        .success()
        .stderr(
            predicate::str::ends_with(
                "3 URLs lidas, 1 linhas sem URL\n\
                 2 linhas com documento, e-mail, conta ou senha numa URL: 2, 3\n",
            )
            .and(predicate::str::contains("Abc123").not()),
        );
}

#[test]
fn target_reads_standard_input_and_skips_an_empty_list() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .write_stdin("https://loja.exemplo/painel\n")
        .assert()
        .success()
        .stdout("")
        .stderr("escrito alvo.txt (2 linhas)\n1 URLs lidas, 0 linhas sem URL\n");
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["painel", "paineis"]
    );
    assert!(!folder.path().join("alvo-parameters.txt").exists());
}

#[test]
fn target_without_an_output_is_a_usage_error() {
    cargo_bin_cmd!("wlbr")
        .arg("target")
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("--output"));
}

#[test]
fn target_reads_every_byte_order_mark() {
    let utf_16_with = |mark: [u8; 2], to_bytes: fn(u16) -> [u8; 2]| {
        let mut bytes = mark.to_vec();
        bytes.extend(URLS.encode_utf16().flat_map(to_bytes));
        bytes
    };
    let mut utf_8 = vec![0xef, 0xbb, 0xbf];
    utf_8.extend(b"/boleto/cliente\n");
    for bytes in [
        utf_16_with([0xff, 0xfe], u16::to_le_bytes),
        utf_16_with([0xfe, 0xff], u16::to_be_bytes),
        utf_8,
    ] {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("urls.txt"), bytes).unwrap();
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--urls", "urls.txt", "--output", "alvo.txt"])
            .assert()
            .success();
        assert_eq!(
            read_lines(&folder.path().join("alvo.txt")),
            ["boleto", "cliente", "boletos", "clientes"]
        );
    }
}

#[test]
fn target_shows_every_document_line_and_only_the_first_token_lines() {
    let folder = tempfile::tempdir().unwrap();
    let mut urls = "https://loja.exemplo/app.js?id=9f86d081884c7d659a2feaa0c55ad015\n".repeat(12);
    urls.push_str(&"https://loja.exemplo/cliente/529.982.247-25\n".repeat(12));
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .write_stdin(urls)
        .assert()
        .success()
        .stderr(
            predicate::str::contains(
                "12 linhas com documento, e-mail, conta ou senha numa URL: 13, 14, 15, 16, \
                 17, 18, 19, 20, 21, 22, 23, 24\n",
            )
            .and(predicate::str::contains(
                "12 linhas com cara de token longo ou telefone numa URL: 1, 2, 3, 4, 5, 6, \
                 7, 8, 9, 10...",
            )),
        );
}

#[test]
fn target_reads_a_file_in_latin_1() {
    let folder = tempfile::tempdir().unwrap();
    let bytes = b"https://loja.exemplo/relat\xf3rio\nhttps://loja.exemplo/painel\n";
    fs::write(folder.path().join("urls.txt"), bytes).unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "urls.txt", "--output", "alvo.txt"])
        .assert()
        .success();
    assert!(read_lines(&folder.path().join("alvo.txt")).contains(&"relatorio".to_owned()));
}

#[test]
fn target_names_the_file_of_urls_it_could_not_read() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("folder")).unwrap();
    for source in ["missing.txt", "folder"] {
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", "alvo.txt", "--urls", source])
            .assert()
            .code(1)
            .stdout("")
            .stderr(predicate::str::starts_with(format!(
                "erro: lendo {source}: "
            )));
    }
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn target_recognizes_this_repository() {
    let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    cargo_bin_cmd!("wlbr")
        .current_dir(&inside)
        .args(["target", "--output", "target-list-that-must-not-exist.txt"])
        .write_stdin(URLS)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("dentro do repositório"));
    assert!(!inside.join("target-list-that-must-not-exist.txt").exists());
}

#[test]
fn target_refuses_to_read_urls_kept_inside_the_repository() {
    let repository = tempfile::tempdir().unwrap();
    let package = repository.path().join("crates").join("wlbr");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("Cargo.toml"), "").unwrap();
    let source = repository.path().join("urls.txt");
    fs::write(&source, URLS).unwrap();
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls"])
        .arg(&source)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("mova-o para fora"));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn target_refuses_to_write_inside_the_repository() {
    let repository = tempfile::tempdir().unwrap();
    let package = repository.path().join("crates").join("wlbr");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("Cargo.toml"), "").unwrap();
    let inside = repository.path().join("data");
    fs::create_dir(&inside).unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(&inside)
        .args(["target", "--output", "alvo.txt"])
        .write_stdin(URLS)
        .assert()
        .code(1)
        .stderr(predicate::str::contains("dentro do repositório"));
    assert_eq!(fs::read_dir(&inside).unwrap().count(), 0);
}

#[test]
fn target_never_replaces_a_file() {
    for existing in ["alvo.txt", "alvo-parameters.txt"] {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(existing), "anterior").unwrap();
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", "alvo.txt"])
            .write_stdin(URLS)
            .assert()
            .code(1)
            .stderr(predicate::str::contains("já existe"));
        assert_eq!(
            fs::read_to_string(folder.path().join(existing)).unwrap(),
            "anterior"
        );
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }
}

#[test]
fn target_fails_without_a_useful_name() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .write_stdin("https://loja.exemplo/123\n")
        .assert()
        .code(1)
        .stderr(predicate::str::contains("nenhum nome aproveitável"));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}
