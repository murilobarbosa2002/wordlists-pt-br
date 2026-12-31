mod links;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;

use links::link_folder;

const URLS: &str = "https://loja.exemplo/cliente/529.982.247-25/boleto?id_pedido=1\n";

#[cfg(windows)]
fn while_closed(path: &Path, check: impl FnOnce()) {
    use std::os::windows::fs::OpenOptionsExt;

    const OPENS_A_FOLDER_TOO: u32 = 0x0200_0000;
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .custom_flags(OPENS_A_FOLDER_TOO)
        .open(path)
        .unwrap();
    check();
    drop(lock);
}

#[cfg(unix)]
fn while_closed(path: &Path, check: impl FnOnce()) {
    use std::os::unix::fs::PermissionsExt;

    let set_mode = |mode| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o000);
    assert!(
        fs::File::open(path).is_err(),
        "o root abre qualquer arquivo: rode os testes com outro usuário"
    );
    check();
    set_mode(0o700);
}

fn shown(path: &str) -> String {
    path.split('/').collect::<PathBuf>().display().to_string()
}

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
            predicate::str::contains("1 linhas com CPF ou CNPJ")
                .and(predicate::str::contains(format!("{}: 1", source.display())))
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
            predicate::str::contains("1 linhas com senha: 2\n")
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
                "3 URLs lidas, 1 linhas sem URL\n\n\
                 2 linhas com senha: 2, 3\n",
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
fn target_shows_every_line_of_a_secret_and_only_the_first_of_what_looks_like_one() {
    let folder = tempfile::tempdir().unwrap();
    let token = "abc1".repeat(10);
    let key = format!("-----BEGIN {}-----", "PRIVATE KEY");
    let kinds = [
        ("https://loja.exemplo/a?senha=Abc123", "senha"),
        (&key, "chave privada"),
        ("https://loja.exemplo/a/529.982.247-25", "CPF ou CNPJ"),
        ("https://loja.exemplo/a/ana@loja.exemplo", "e-mail ou conta"),
        (
            "https://loja.exemplo/a;maria;Abc/xyz",
            "cara de credencial, com um pedaço fora da lista",
        ),
        (
            &format!("https://loja.exemplo/a/{token}"),
            "cara de token ou chave de API",
        ),
        ("https://loja.exemplo/a/11987654321", "cara de telefone"),
    ];
    let every_line = "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12\n";
    let first_lines = "1, 2, 3, 4, 5, 6, 7, 8, 9, 10...\n";
    for (number, (line, finding)) in kinds.into_iter().enumerate() {
        let shown = if number < 4 { every_line } else { first_lines };
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", &format!("alvo-{number}.txt")])
            .write_stdin(format!("{line}\n").repeat(12) + "https://loja.exemplo/a\n")
            .assert()
            .success()
            .stderr(predicate::str::contains(format!(
                "\n\n12 linhas com {finding}: {shown}"
            )));
    }
}

#[test]
fn target_shows_a_password_after_more_images_than_the_report_shows() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("urls.txt");
    let images = "https://loja.exemplo/img/logo@2x.png\n".repeat(120);
    let login = "https://loja.exemplo/entrar?senha=Abc123\n";
    fs::write(&source, images + login).unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("target")
        .arg("--urls")
        .arg(&source)
        .arg("--output")
        .arg(folder.path().join("alvo.txt"))
        .assert()
        .success()
        .stderr(predicate::str::contains(format!(
            "1 linhas com senha:\n  {}: 121\n",
            source.display()
        )));
}

#[test]
fn target_shows_a_token_after_more_ads_than_the_report_shows() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("urls.txt");
    let code = "abc1".repeat(10);
    let ads =
        format!("https://loja.exemplo/oferta?gad_campaignid=1234567890&gclid={code}\n").repeat(300);
    let token = format!("https://loja.exemplo/convite?token={code}\n");
    fs::write(&source, ads + &token).unwrap();
    cargo_bin_cmd!("wlbr")
        .arg("target")
        .arg("--urls")
        .arg(&source)
        .arg("--output")
        .arg(folder.path().join("alvo.txt"))
        .assert()
        .success()
        .stderr(predicate::str::contains(format!(
            "1 linhas com cara de token ou chave de API:\n  {}: 301\n",
            source.display()
        )));
}

#[test]
fn target_separates_the_warnings_and_says_what_it_did_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    fs::create_dir(&recon).unwrap();
    let token = "abc1".repeat(10);
    for (name, content) in [
        (
            "api.json",
            "{\"servers\":[{\"url\":\"https://loja.exemplo/api\"}],\
             \"paths\":{\"/entregas/{id}\":{},\"/pedidos\":{},\"/relatorios\":{}}}\n",
        ),
        (
            "app.js",
            "fetch(\"/fretes?senha=Abc123\")\n\nfetch('/cupons'); fetch('/trocas')\n",
        ),
        (
            "urls.txt",
            &format!(
                "https://loja.exemplo/pedidos\nhttps://loja.exemplo/entrar?senha=Abc123\n\
                 https://loja.exemplo/a/529.982.247-25\nhttps://loja.exemplo/a/ana@loja.exemplo\n\
                 https://loja.exemplo/a/11987654321\nhttps://loja.exemplo/a/{token}\n\
                 https://loja.exemplo/entrar;maria;Abc/xyz\nhttps://cdn.exemplo/js\n\
                 https://aviso.exemplo/b?senha=Abc123\n"
            ),
        ),
    ] {
        fs::write(recon.join(name), content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(
            predicate::str::ends_with(format!(
                "3 arquivos lidos, 1 sem nenhuma URL: {app}\n\n\
                 2 linhas com senha:\n  {urls}: 2, 9\n\
                 1 linhas com cara de credencial, com um pedaço fora da lista:\n  {urls}: 7\n\
                 1 linhas com cara de token ou chave de API:\n  {urls}: 6\n\
                 1 linhas com CPF ou CNPJ:\n  {urls}: 3\n\
                 1 linhas com e-mail ou conta:\n  {urls}: 4\n\
                 1 linhas com cara de telefone:\n  {urls}: 5\n\n\
                 5 caminhos entre aspas não deram nome:\n  \
                 {app}: 3, nas linhas 1, 3\n  {api}: 2, na linha 1\n\
                 sem o --host, entraram nomes de 3 sites:\n  \
                 loja.exemplo: 8 URLs\n  cdn.exemplo: 1 URLs\n  \
                 1 sites com o nome escondido: 1 URLs\n",
                api = shown("recon/api.json"),
                app = shown("recon/app.js"),
                urls = shown("recon/urls.txt"),
            ))
            .and(predicate::str::contains("Abc").not())
            .and(predicate::str::contains("aviso.exemplo").not()),
        );
}

#[test]
fn target_limits_the_sites_and_the_files_with_a_lost_path() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    fs::create_dir(&recon).unwrap();
    for (number, word) in ["um", "dois", "tres", "quatro", "cinco", "seis", "sete"]
        .into_iter()
        .enumerate()
    {
        let url = format!("https://{word}.exemplo/{word}\n");
        fs::write(recon.join(format!("{word}.txt")), url.repeat(9 - number)).unwrap();
    }
    for number in 10..22 {
        let lines: Vec<String> = (0..number)
            .map(|route| format!("fetch('/rota-{number}-{route}')\n\n"))
            .collect();
        fs::write(recon.join(format!("{number}.js")), lines.concat()).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(
            predicate::str::contains(format!(
                "\n  {}: 21, nas linhas 1, 3, 5, 7, 9, 11, 13, 15, 17, 19...\n",
                shown("recon/21.js")
            ))
            .and(predicate::str::contains(format!(
                "\n  {}: 12,",
                shown("recon/12.js")
            )))
            .and(predicate::str::contains(format!("\n  {}: 11,", shown("recon/11.js"))).not())
            .and(predicate::str::contains("\n  e mais 2 arquivos\n"))
            .and(predicate::str::contains(
                "nomes de 7 sites:\n  um.exemplo: 9 URLs\n",
            ))
            .and(predicate::str::ends_with(
                "\n  cinco.exemplo: 5 URLs\n  e mais 2 sites\n",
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
    fs::write(folder.path().join("urls.txt"), URLS).unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .args(["--urls", "urls.txt", "--urls", "missing.txt"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::starts_with("erro: lendo missing.txt: "));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn target_turns_a_folder_of_the_test_into_a_list_ready_to_use() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    for name in ["crawl/burp", ".git"] {
        fs::create_dir_all(recon.join(name)).unwrap();
    }
    for (name, content) in [
        (
            "crawl/katana.jsonl",
            b"{\"endpoint\":\"https://loja.exemplo/pedidos?ordem=1\"}\n\
              {\"endpoint\":\"https://api.loja.exemplo/pedidos/novo?senha=Abc123\"}\n"
                .as_slice(),
        ),
        (
            "crawl/burp/history",
            b"https://loja.exemplo/pedidos/lista\nhttps://outro.exemplo/coleta?senha=Abc123\n",
        ),
        ("usuarios.txt", b"maria.silva\npainel\nadmin/painel\n"),
        ("robots.txt", b"Disallow: /interno\n/privado\n"),
        ("tela.png", b"\x89PNG\0\0 https://loja.exemplo/imagem\n"),
        (".git/config", b"url = https://loja.exemplo/escondido\n"),
    ] {
        fs::write(recon.join(name), content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "recon", "--host", "loja.exemplo"])
        .args(["--max", "5", "--output", "alvo.txt"])
        .assert()
        .success()
        .stdout("")
        .stderr(format!(
            "escrito alvo.txt (5 linhas)\n\
             escrito alvo-parameters.txt (2 linhas)\n\
             4 nomes ficaram de fora pelo --max\n\
             6 URLs lidas, 3 linhas sem URL\n\
             1 URLs de outros sites ficaram fora da lista, e 2 caminhos sem o site entraram\n\
             4 arquivos lidos, 1 sem nenhuma URL: {}\n\
             pulados por não serem texto: 1 .png\n\
             não lidos:\n  {}: o nome começa com ponto\n\n\
             2 linhas com senha:\n  {}: 2\n  {}: 2\n",
            shown("recon/usuarios.txt"),
            shown("recon/.git"),
            shown("recon/crawl/burp/history"),
            shown("recon/crawl/katana.jsonl"),
        ));
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["pedidos", "interno", "lista", "novo", "privado"]
    );
    assert_eq!(
        read_lines(&folder.path().join("alvo-parameters.txt")),
        ["ordem", "senha"]
    );
}

#[test]
fn target_reads_each_file_once_and_a_chosen_file_with_every_word() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    fs::write(
        folder.path().join("recon").join("urls.txt"),
        "admin/painel\nhttps://loja.exemplo/a?senha=Abc123\n",
    )
    .unwrap();
    let chosen = Path::new("recon").join("urls.txt");
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .arg("--urls")
        .arg(&chosen)
        .arg("--urls")
        .arg(folder.path().join("recon").join("urls.txt"))
        .assert()
        .success()
        .stderr(predicate::str::ends_with(format!(
            "2 URLs lidas, 0 linhas sem URL\n1 arquivos lidos\n\n\
             1 linhas com senha:\n  {}: 2\n",
            chosen.display()
        )));
    assert!(read_lines(&folder.path().join("alvo.txt")).contains(&"painel".to_owned()));
}

#[test]
fn target_skips_a_copy_of_the_repository_inside_the_folder() {
    let folder = tempfile::tempdir().unwrap();
    let copy = folder.path().join("recon").join("listas");
    fs::create_dir_all(copy.join("crates").join("wlbr")).unwrap();
    for (path, content) in [
        (copy.join("crates").join("wlbr").join("Cargo.toml"), ""),
        (copy.join("urls.txt"), "https://loja.exemplo/da-copia\n"),
        (
            folder.path().join("recon").join("urls.txt"),
            "https://loja.exemplo/do-teste\n",
        ),
    ] {
        fs::write(path, content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(predicate::str::contains(format!(
            "não lidos:\n  {}: é o repositório das listas\n",
            Path::new("recon").join("listas").display()
        )));
    assert_eq!(read_lines(&folder.path().join("alvo.txt"))[0], "do-teste");
}

#[test]
fn target_goes_on_without_what_it_cannot_read_and_names_it() {
    for closed in ["recon/projeto.burp", "recon/restrita"] {
        let folder = tempfile::tempdir().unwrap();
        let recon = folder.path().join("recon");
        fs::create_dir_all(recon.join("restrita")).unwrap();
        for name in ["projeto.burp", "restrita/urls.txt"] {
            fs::write(recon.join(name), "https://loja.exemplo/fechado\n").unwrap();
        }
        fs::write(recon.join("urls.txt"), "https://loja.exemplo/painel\n").unwrap();
        link_folder(&recon.join("volta"), &recon);
        while_closed(&folder.path().join(closed), || {
            cargo_bin_cmd!("wlbr")
                .current_dir(folder.path())
                .args(["target", "--output", "alvo.txt", "--urls", "recon"])
                .assert()
                .success()
                .stderr(
                    predicate::str::contains("2 URLs lidas, 0 linhas sem URL\n2 arquivos lidos\n")
                        .and(predicate::str::contains(format!("\n  {}: ", shown(closed))))
                        .and(predicate::str::contains(format!(
                            "\n  {}: é um atalho",
                            shown("recon/volta")
                        ))),
                );
        });
        assert!(read_lines(&folder.path().join("alvo.txt")).contains(&"painel".to_owned()));
    }
}

#[test]
fn target_says_that_a_folder_is_empty_and_which_files_have_no_url() {
    let folder = tempfile::tempdir().unwrap();
    for name in ["recon", "evidencias"] {
        fs::create_dir(folder.path().join(name)).unwrap();
    }
    fs::write(folder.path().join("recon").join("urls.txt"), URLS).unwrap();
    for number in 10..21 {
        let notes = folder
            .path()
            .join("recon")
            .join(format!("nota-{number}.md"));
        fs::write(notes, "sem acesso\n").unwrap();
    }
    let names: Vec<String> = (10..20)
        .map(|number| shown(&format!("recon/nota-{number}.md")))
        .collect();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .args(["--urls", "recon", "--urls", "evidencias"])
        .assert()
        .success()
        .stderr(predicate::str::contains(format!(
            "12 arquivos lidos, 11 sem nenhuma URL: {}...\n\
             não lidos:\n  evidencias: nenhum arquivo para ler\n",
            names.join(", ")
        )));
}

#[test]
fn target_never_shows_the_query_in_the_name_of_a_file() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("espelho")).unwrap();
    let page = folder.path().join("espelho").join("entrar@senha=Abc123");
    fs::write(page, "https://loja.exemplo/entrar?senha=Abc123\n").unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "espelho"])
        .assert()
        .success()
        .stderr(
            predicate::str::contains(format!("\n  {}...: 1\n", shown("espelho/entrar")))
                .and(predicate::str::contains("Abc123").not()),
        );
}

#[test]
fn target_reads_a_long_file_of_a_folder_to_the_end() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    let mut urls = "https://loja.exemplo/painel\n".repeat(1_000);
    urls.push_str("https://loja.exemplo/ultimo\n");
    fs::write(folder.path().join("recon").join("urls.txt"), urls).unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(predicate::str::contains("1001 URLs lidas"));
    assert!(read_lines(&folder.path().join("alvo.txt")).contains(&"ultimo".to_owned()));
}

#[test]
fn target_limits_the_lines_of_each_file_and_names_every_file() {
    let folder = tempfile::tempdir().unwrap();
    let token = "https://loja.exemplo/app.js?id=9f86d081884c7d659a2feaa0c55ad015\n";
    for (name, lines) in [("a.txt", 10), ("b.txt", 11), ("c.txt", 1)] {
        fs::write(folder.path().join(name), token.repeat(lines)).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .args(["--urls", "a.txt", "--urls", "b.txt", "--urls", "c.txt"])
        .assert()
        .success()
        .stderr(predicate::str::ends_with(
            "22 linhas com cara de token ou chave de API:\n  \
             a.txt: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10\n  \
             b.txt: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10...\n  \
             c.txt: 1\n",
        ));
}

#[test]
fn target_points_at_every_leaked_credential_of_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    for (name, content) in [
        (
            "vazadas.txt",
            "https://loja.exemplo/entrar:maria:Abc123\nloja.exemplo/entrar:maria:Abc123\n\
             loja.exemplo:maria:Abc123\n",
        ),
        ("passwd", "root:x:0:0:root:/root:/bin/bash\n"),
        ("estilo.css", "a.btn:hover{color:red;margin:0}\n"),
        (
            "busca.txt",
            "./rotas/web.php:12:Route::get('/a','b');\nconta/entrar:maria:Abc123\n",
        ),
        ("urls.txt", "https://loja.exemplo/painel\n"),
    ] {
        fs::write(folder.path().join("recon").join(name), content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(
            predicate::str::ends_with(format!(
                "3 linhas com senha:\n  {}: 1, 2, 3\n\n\
                 1 caminhos entre aspas não deram nome:\n  {}: 1, na linha 1\n",
                shown("recon/vazadas.txt"),
                shown("recon/busca.txt")
            ))
            .and(predicate::str::contains("Abc123").not()),
        );
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["entrar", "painel", "paineis"]
    );
}

#[test]
fn target_points_at_the_password_of_a_form_saved_in_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    fs::write(
        folder.path().join("recon").join("burp.xml"),
        "<url><![CDATA[https://loja.exemplo/entrar]]></url>\n\
         <request base64=\"false\"><![CDATA[POST /entrar HTTP/1.1\n\
         Host: loja.exemplo\n\nusuario=ana.silva&senha=Abc/xyz]]></request>\n",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(
            predicate::str::ends_with(format!(
                "1 linhas com senha:\n  {}: 5\n",
                shown("recon/burp.xml")
            ))
            .and(predicate::str::contains("Abc").not()),
        );
    assert_eq!(read_lines(&folder.path().join("alvo.txt")), ["entrar"]);
    assert_eq!(
        read_lines(&folder.path().join("alvo-parameters.txt")),
        ["senha", "usuario"]
    );
}

#[test]
fn target_reads_a_history_of_burp_with_an_image_in_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    let start = "<?xml version=\"1.0\"?>\n<items burpVersion=\"2026.1\">\n\
                 <response base64=\"false\"><![CDATA[HTTP/1.1 200 OK\r\n\r\n";
    let end = "\n/Abc/xyz]]></response>\n\
               <request base64=\"false\"><![CDATA[GET /painel HTTP/1.1\n\n]]></request>\n</items>\n";
    let image = b"\x89PNG\r\n\x1a\n\0\0\0\r";
    fs::write(
        folder.path().join("recon").join("burp.xml"),
        [start.as_bytes(), image, end.as_bytes()].concat(),
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success();
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["painel", "paineis"]
    );
}

#[test]
fn target_points_at_the_passwords_of_an_env_file_in_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    fs::write(
        folder.path().join("recon").join("producao.env"),
        "APP_URL=https://loja.exemplo/painel\nDB_PASSWORD=Abc.123/xyz\n\n\
         export SMTP_PASSWORD=\"Abc 123\"\nDATABASE_URL=mysql://root:Abc123@127.0.0.1:3306/loja\n\
         AWS_SECRET_ACCESS_KEY=Abc/xyz\n",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--urls", "recon"])
        .assert()
        .success()
        .stderr(
            predicate::str::ends_with(format!(
                "3 linhas com senha:\n  {}: 2, 4, 5\n",
                shown("recon/producao.env")
            ))
            .and(predicate::str::contains("Abc").not()),
        );
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["painel", "paineis"]
    );
}

#[test]
fn target_refuses_a_host_that_is_not_only_a_site() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt"])
        .args(["--host", "loja.exemplo", "--host", "https://loja.exemplo/"])
        .write_stdin(URLS)
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains(
            "\"https://loja.exemplo/\" não é um site",
        ));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn target_says_what_it_read_when_nothing_is_left_for_the_list() {
    let folder = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--output", "alvo.txt", "--host", "loja.exemplo"])
        .write_stdin("https://outro.exemplo/entrar?senha=Abc123\n")
        .assert()
        .code(1)
        .stderr(
            "erro: nenhum nome aproveitável; 1 URLs lidas, 0 linhas sem URL\n\
             1 URLs de outros sites ficaram fora da lista, e 0 caminhos sem o site entraram\n\n\
             1 linhas com senha: 1\n",
        );
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn target_with_a_limit_of_zero_is_a_usage_error() {
    cargo_bin_cmd!("wlbr")
        .args(["target", "--output", "alvo.txt", "--max", "0"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--max"));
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
    let recon = repository.path().join("recon");
    fs::create_dir(&recon).unwrap();
    fs::write(recon.join("urls.txt"), URLS).unwrap();
    let folder = tempfile::tempdir().unwrap();
    for source in [recon.join("urls.txt"), recon] {
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", "alvo.txt", "--urls"])
            .arg(&source)
            .assert()
            .code(1)
            .stderr(predicate::str::contains("mova para fora"));
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }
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
fn target_refuses_a_broken_link_in_the_place_of_a_list() {
    for existing in ["alvo.txt", "alvo-parameters.txt"] {
        let folder = tempfile::tempdir().unwrap();
        link_folder(
            &folder.path().join(existing),
            &folder.path().join("missing"),
        );
        cargo_bin_cmd!("wlbr")
            .current_dir(folder.path())
            .args(["target", "--output", "alvo.txt"])
            .write_stdin(URLS)
            .assert()
            .code(1)
            .stderr(predicate::str::contains("já existe"));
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

#[test]
fn target_reads_a_log_a_robots_file_and_a_document_in_a_folder() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    fs::create_dir(&recon).unwrap();
    for (name, content) in [
        (
            "app.log",
            "level=info http.url=https://loja.exemplo/pedidos?senha=Abc123 status=200\n",
        ),
        ("clientes.txt", "529.982.247-25\n10.100.100.180\n"),
        (
            "robots.txt",
            "Disallow:/interno\nDisallow: /privado # nota\n",
        ),
    ] {
        fs::write(recon.join(name), content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "recon", "--host", "loja.exemplo"])
        .args(["--output", "alvo.txt"])
        .assert()
        .success()
        .stdout("")
        .stderr(format!(
            "escrito alvo.txt (5 linhas)\n\
             escrito alvo-parameters.txt (1 linhas)\n\
             3 URLs lidas, 2 linhas sem URL\n\
             0 URLs de outros sites ficaram fora da lista, e 2 caminhos sem o site entraram\n\
             3 arquivos lidos, 1 sem nenhuma URL: {}\n\n\
             1 linhas com senha:\n  {}: 1\n1 linhas com CPF ou CNPJ:\n  {}: 1\n",
            shown("recon/clientes.txt"),
            shown("recon/app.log"),
            shown("recon/clientes.txt"),
        ));
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["interno", "pedidos", "privado", "internos", "privados"]
    );
}

#[test]
fn target_says_what_to_do_with_the_screen_of_ffuf() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    fs::create_dir(&recon).unwrap();
    let screen = "painel                  [Status: 200, Size: 12, Words: 1, Lines: 1, Duration: 1ms]\n\
                  Abc123                  [Status: 302, Size: 36, Words: 1, Lines: 1, Duration: 1ms]\n";
    fs::write(recon.join("ffuf.txt"), screen).unwrap();
    fs::write(recon.join("urls.txt"), "https://loja.exemplo/pedidos\n").unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "recon", "--output", "alvo.txt"])
        .assert()
        .success()
        .stderr(predicate::str::contains(format!(
            "palavras da tela do ffuf ficaram de fora, porque ela não diz se são caminhos ou senhas; \
             passe o arquivo do -of csv no lugar de: {}\n",
            shown("recon/ffuf.txt")
        )));
    assert_eq!(read_lines(&folder.path().join("alvo.txt")), ["pedidos"]);
}

#[test]
fn target_leaves_every_piece_of_a_password_out_of_the_list() {
    let folder = tempfile::tempdir().unwrap();
    let recon = folder.path().join("recon");
    fs::create_dir(&recon).unwrap();
    let kind = "RSA PRIVATE KEY";
    let body = "/Abc/xyz+D3f0uVw".repeat(4);
    for (name, content) in [
        ("config.sh", "DB_PASSWORD='Abc/xyz/w';\nAPI_KEY=abc/xyz;\n"),
        (
            "pedido.txt",
            "Content-Disposition: form-data; name=\"senha\"\r\n\r\n/Abc/xyz\r\n--Limite--\r\n",
        ),
        (
            "vazadas.csv",
            "https://loja.exemplo/entrar;maria;Abc/xyz\nhttps://loja.exemplo/pedidos;302;/conta\n",
        ),
        (
            "id_rsa",
            &format!("-----BEGIN {kind}-----\n{body}\n{body}\n/Ghi/jkl==\n-----END {kind}-----\n"),
        ),
    ] {
        fs::write(recon.join(name), content).unwrap();
    }
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "recon", "--output", "alvo.txt"])
        .assert()
        .success()
        .stdout("")
        .stderr(format!(
            "escrito alvo.txt (4 linhas)\n\
             3 URLs lidas, 9 linhas sem URL\n\
             4 arquivos lidos, 2 sem nenhuma URL: {}, {}\n\n\
             2 linhas com senha:\n  {}: 1\n  {}: 3\n\
             1 linhas com chave privada:\n  {}: 1\n\
             1 linhas com cara de credencial, com um pedaço fora da lista:\n  {}: 1\n",
            shown("recon/config.sh"),
            shown("recon/id_rsa"),
            shown("recon/config.sh"),
            shown("recon/pedido.txt"),
            shown("recon/id_rsa"),
            shown("recon/vazadas.csv"),
        ));
    assert_eq!(
        read_lines(&folder.path().join("alvo.txt")),
        ["conta", "entrar", "pedidos", "contas"]
    );
}

#[test]
fn target_reads_a_long_line_without_spaces_in_little_time() {
    let folder = tempfile::tempdir().unwrap();
    let lines: Vec<String> = [
        ",loja:estoque/web:1",
        "\"image\":\"loja:estoque/web:latest\",",
        "PWD=/a/",
    ]
    .iter()
    .map(|piece| piece.repeat(300_000 / piece.len()))
    .collect();
    fs::write(
        folder.path().join("urls.txt"),
        lines.join("\n") + "\n/conta",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "urls.txt", "--output", "alvo.txt"])
        .timeout(Duration::from_secs(30))
        .assert()
        .success();
}

#[test]
fn target_reads_many_ends_of_a_key_in_little_time() {
    let folder = tempfile::tempdir().unwrap();
    let base64 = "aB3/".repeat(16);
    let end = "-----END CERTIFICATE-----";
    let lines: Vec<String> = [
        format!("{base64}\\n{end}"),
        format!("+ \"\\n{end}\\n\""),
        format!("{base64}\n{end}"),
        format!("Private-Lines: 99999\\n{base64}"),
    ]
    .iter()
    .map(|line| format!("{line}\n").repeat(3_000))
    .collect();
    fs::write(
        folder.path().join("urls.txt"),
        lines.concat() + &"Private-Lines: 1 ".repeat(20_000) + "\nhttps://loja.exemplo/conta\n",
    )
    .unwrap();
    cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(["target", "--urls", "urls.txt", "--output", "alvo.txt"])
        .timeout(Duration::from_secs(60))
        .assert()
        .success();
}
