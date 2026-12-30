use assert_cmd::cargo_bin_cmd;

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
