use std::fs;
use std::path::Path;

use assert_cmd::cargo::cargo_bin_cmd;

const START_OF_THE_EXAMPLE: &str = "## O `wlbr`";
const START_OF_THE_NEXT_SECTION: &str = "\n## ";
const START_OF_A_TEXT: &str = "```text\n";
const END_OF_A_TEXT: &str = "```";

fn example() -> String {
    let readme = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md");
    let text = fs::read_to_string(readme).unwrap();
    let (_, rest) = text
        .split_once(START_OF_THE_EXAMPLE)
        .expect("o README.md não tem a seção do wlbr, de onde sai o exemplo");
    let (example, _) = rest.split_once(START_OF_THE_NEXT_SECTION).unwrap();
    example.to_owned()
}

fn names_in_the_row_of(example: &str, file: &str) -> Vec<String> {
    let start = format!("| `{file}`");
    let row = example
        .lines()
        .find(|line| line.starts_with(&start))
        .unwrap();
    let names = row.split('|').nth(2).unwrap();
    names
        .split(',')
        .map(|name| name.trim().trim_matches('`').to_owned())
        .collect()
}

#[test]
fn the_example_of_the_readme_is_what_the_program_does() {
    let example = example();
    let texts: Vec<&str> = example
        .split(START_OF_A_TEXT)
        .skip(1)
        .map(|text| text.split(END_OF_A_TEXT).next().unwrap())
        .collect();
    let [urls, report] = texts[..] else {
        panic!("o exemplo tem as URLs e o relato");
    };
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("recon")).unwrap();
    fs::write(folder.path().join("recon/urls.txt"), urls).unwrap();
    let command = "wlbr target --urls recon --host loja.exemplo --output alvo.txt";
    assert!(
        example.contains(command),
        "o comando do README.md não é mais: {command}"
    );
    let run = cargo_bin_cmd!("wlbr")
        .current_dir(folder.path())
        .args(command.split(' ').skip(1))
        .assert()
        .success();
    let shown = String::from_utf8_lossy(&run.get_output().stderr).replace('\\', "/");
    assert!(
        shown.ends_with(report),
        "o README.md mostra:\n{report}\no programa mostra:\n{shown}"
    );
    for file in ["alvo.txt", "alvo-parameters.txt"] {
        let written = fs::read_to_string(folder.path().join(file)).unwrap();
        let written: Vec<&str> = written.lines().collect();
        assert_eq!(names_in_the_row_of(&example, file), written, "{file}");
    }
}
