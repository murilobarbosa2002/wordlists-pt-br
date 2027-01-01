use std::fs;
use std::path::PathBuf;

use wlbr::target::lost_paths::line_of_each_lost_path;
use wlbr::target::{LoneWord, NameUsage, SensitiveData, build_target_lists, count_names};

const LINES: &str = "lines.txt";
const EXPECTED_LINES: &str = "lines-expected.txt";
const TOOL_OUTPUTS: &str = "tools";
const EXPECTED_TOOL_OUTPUTS: &str = "tools-expected.txt";
const GROUP_START: &str = "## ";
const KNOWN_LIMITS: &str = "## Limites conhecidos";
const LINE_BREAK: &str = "¶";
const KIND_OF_KEY: (&str, &str) = ("§", "PRIVATE KEY");
const PIECES_OF_A_SECRET: [&str; 10] = [
    "abc", "xyz", "ab3", "de6g", "fgh", "ghi", "qrs", "tuv", "flamengo", "cora",
];
const INDENT: &str = "    ";
const BETWEEN_PARTS: &str = "; ";
const PATHS: &str = "nomes: ";
const PARAMETERS: &str = "parâmetros: ";

fn recorded(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/reading")
        .join(name)
}

fn text_of(case: &str) -> String {
    case.replace(LINE_BREAK, "\n")
        .replace(KIND_OF_KEY.0, KIND_OF_KEY.1)
}

fn describe_one_way(text: &str, lone_word: LoneWord) -> String {
    let mut usage = NameUsage::default();
    let found = count_names(text, lone_word, &[], &mut usage);
    let lost_paths = line_of_each_lost_path(&[&found], &usage)[0].len();
    let lists = build_target_lists(usage, None);
    let mut parts = vec![format!("URLs: {}", found.urls)];
    for (label, names) in [(PATHS, lists.paths), (PARAMETERS, lists.parameters)] {
        if !names.is_empty() {
            parts.push(format!("{label}{}", names.join(" ")));
        }
    }
    for (label, data) in [
        ("senha", SensitiveData::Password),
        ("chave privada", SensitiveData::PrivateKey),
        ("CPF ou CNPJ", SensitiveData::Document),
        ("e-mail ou conta", SensitiveData::EmailOrAccount),
        ("token", SensitiveData::Token),
        ("telefone", SensitiveData::Phone),
        (
            "cara de credencial",
            SensitiveData::WhatLooksLikeACredential,
        ),
    ] {
        let lines = found.lines_with(data);
        if !lines.is_empty() {
            let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
            parts.push(format!("aviso de {label}: {}", lines.join(" ")));
        }
    }
    if lost_paths > 0 {
        parts.push(format!("caminhos sem nome: {lost_paths}"));
    }
    parts.join(BETWEEN_PARTS)
}

fn describe_reading(title: &str, text: &str) -> String {
    let alone = describe_one_way(text, LoneWord::IsAPath);
    let in_a_folder = describe_one_way(text, LoneWord::IsIgnored);
    if alone == in_a_folder {
        format!("{title}\n{INDENT}arquivo e pasta: {alone}\n")
    } else {
        format!("{title}\n{INDENT}arquivo: {alone}\n{INDENT}pasta: {in_a_folder}\n")
    }
}

fn is_a_case(line: &str) -> bool {
    !line.is_empty() && !line.starts_with(GROUP_START)
}

fn describe_line(line: &str) -> String {
    if is_a_case(line) {
        describe_reading(line, &text_of(line))
    } else {
        format!("{line}\n")
    }
}

fn readings_in(text: &str) -> Vec<String> {
    let mut readings: Vec<String> = Vec::new();
    for line in text.lines() {
        match readings.last_mut() {
            Some(reading) if line.starts_with(INDENT) => {
                reading.push('\n');
                reading.push_str(line);
            }
            _ => readings.push(line.to_owned()),
        }
    }
    readings
}

fn only_in(some: &[String], others: &[String]) -> String {
    let missing: Vec<&str> = some
        .iter()
        .filter(|reading| !others.contains(reading))
        .map(String::as_str)
        .collect();
    missing.join("\n")
}

fn assert_is_as_recorded(read: &str, expected_file: &str) {
    let expected = fs::read_to_string(recorded(expected_file)).unwrap();
    let new_file = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(expected_file);
    fs::write(&new_file, read).unwrap();
    let (before, now) = (readings_in(&expected), readings_in(read));
    assert!(
        read == expected,
        "a leitura mudou\n\nantes:\n{}\n\nagora:\n{}\n\nse é o que você queria, copie {} por cima de {}",
        only_in(&before, &now),
        only_in(&now, &before),
        new_file.display(),
        recorded(expected_file).display()
    );
}

fn names_in(readings: &str) -> Vec<String> {
    readings
        .lines()
        .filter(|line| line.starts_with(INDENT))
        .flat_map(|line| line.split(BETWEEN_PARTS))
        .filter(|part| [PATHS, PARAMETERS].iter().any(|label| part.contains(label)))
        .map(str::to_lowercase)
        .collect()
}

fn has_a_piece_of_a_secret(names: &str) -> bool {
    PIECES_OF_A_SECRET.iter().any(|piece| names.contains(piece))
}

#[test]
fn every_line_is_read_as_recorded() {
    let lines = fs::read_to_string(recorded(LINES)).unwrap();
    let read: String = lines.lines().map(describe_line).collect();
    assert_is_as_recorded(&read, EXPECTED_LINES);
}

#[test]
fn every_tool_output_is_read_as_recorded() {
    let folder = recorded(TOOL_OUTPUTS);
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let read: String = names
        .iter()
        .map(|name| describe_reading(name, &fs::read_to_string(folder.join(name)).unwrap()))
        .collect();
    assert_is_as_recorded(&read, EXPECTED_TOOL_OUTPUTS);
}

#[test]
fn the_history_of_burp_gives_the_same_with_and_without_base64() {
    let [plain, in_base64] = ["burp-xml.txt", "burp-xml-base64.txt"].map(|name| {
        let text = fs::read_to_string(recorded(TOOL_OUTPUTS).join(name)).unwrap();
        let reading = describe_reading("", &text);
        let without_the_lines = |part: &str| match part.split_once(": ") {
            Some((title, _)) if title.starts_with("aviso") => title.to_owned(),
            _ => part.to_owned(),
        };
        Vec::from_iter(reading.split(BETWEEN_PARTS).map(without_the_lines))
    });
    assert!(plain.iter().any(|part| part == "aviso de senha"));
    assert_eq!(in_base64, plain);
}

#[test]
fn the_xml_of_nmap_gives_the_names_of_the_normal_output() {
    let names = |name: &str| {
        let text = fs::read_to_string(recorded(TOOL_OUTPUTS).join(name)).unwrap();
        names_in(&describe_reading("", &text))
    };
    let from_the_normal_output = names("nmap-7.98.txt");
    assert_ne!(from_the_normal_output, Vec::<String>::new());
    assert_eq!(names("nmap-7.98-xml.txt"), from_the_normal_output);
}

#[test]
fn the_colors_of_grep_do_not_change_what_is_read() {
    let read = |name: &str| {
        let text = fs::read_to_string(recorded(TOOL_OUTPUTS).join(name)).unwrap();
        describe_reading("", &text)
    };
    assert_eq!(read("grep-3.12-cor.txt"), read("grep-3.12-n.txt"));
}

#[test]
fn no_password_reaches_the_list_outside_the_known_limits() {
    let lines = fs::read_to_string(recorded(EXPECTED_LINES)).unwrap();
    let tool_outputs = fs::read_to_string(recorded(EXPECTED_TOOL_OUTPUTS)).unwrap();
    let (guarded, limits) = lines.split_once(KNOWN_LIMITS).unwrap();
    assert!(!limits.contains(GROUP_START));
    let leaks: Vec<String> = [names_in(guarded), names_in(&tool_outputs)]
        .concat()
        .into_iter()
        .filter(|names| has_a_piece_of_a_secret(names))
        .collect();
    assert_eq!(leaks, Vec::<String>::new());
    assert!(
        names_in(limits)
            .iter()
            .any(|names| has_a_piece_of_a_secret(names))
    );
}
