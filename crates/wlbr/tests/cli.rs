use std::path::Path;

use assert_cmd::cargo_bin_cmd;

const SITE: &str = "https://murilobarbosa2002.github.io/wordlists-pt-br/";

fn help_of(arguments: &[&str]) -> String {
    let assertion = cargo_bin_cmd!("wlbr")
        .args(arguments)
        .arg("--help")
        .assert()
        .success();
    String::from_utf8(assertion.get_output().stdout.clone()).unwrap()
}

#[test]
fn the_published_program_only_has_what_a_test_uses() {
    let help = help_of(&[]);
    let commands: Vec<&str> = help
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .map_while(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(commands, ["target", "help"]);
    for arguments in [
        ["generate", "--help"].as_slice(),
        &["verify", "--help"],
        &["combine", "--help"],
        &["diff", "--help"],
        &["--root", ".", "target", "--help"],
    ] {
        cargo_bin_cmd!("wlbr").args(arguments).assert().code(2);
    }
}

#[test]
fn help_describes_the_command() {
    let about = "Monta listas sob medida para um teste autorizado";
    assert!(help_of(&[]).contains(about));
    assert!(help_of(&["target"]).starts_with(about));
}

#[test]
fn help_says_that_the_program_makes_a_list_and_points_at_sensitive_data() {
    for arguments in [&[][..], &["target"]] {
        let help = help_of(arguments);
        let (about, _) = help.split_once("Usage").unwrap();
        for text in ["lista", "autorizado", "aponta", "senha", "não usa a rede"] {
            assert!(about.contains(text), "{arguments:?}: {text}");
        }
    }
    assert!(help_of(&["target"]).contains("não é um buscador de segredos"));
}

#[test]
fn help_describes_every_option() {
    let help = help_of(&["target"]);
    for (option, description) in [
        (
            "--urls ",
            "Arquivo com URLs, como sai do Burp, do httpx ou do katana",
        ),
        ("--host ", "Só aproveita os nomes deste site"),
        ("--max ", "Grava só os N primeiros nomes"),
        ("--output ", "Arquivo novo para os caminhos"),
    ] {
        assert!(
            help.lines()
                .any(|line| line.trim_start().starts_with(option) && line.contains(description)),
            "{option}"
        );
    }
}

#[test]
fn help_ends_with_the_address_of_a_page_that_exists() {
    let help = help_of(&["target"]);
    let address = help.lines().last().unwrap();
    let page = address.strip_prefix(SITE).unwrap().trim_end_matches('/');
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(format!("{page}.md"));
    assert!(file.is_file(), "{address}");
}
