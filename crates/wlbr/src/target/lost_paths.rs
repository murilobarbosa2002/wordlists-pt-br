use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::urls::{FoundUrl, parse_address};
use crate::target::{NameUsage, TextReport, clean_names_in, is_a_static_file};
use crate::terms::TermKind;

const QUOTES: [char; 3] = ['"', '\'', '`'];
const FOLDERS_OF_A_SYSTEM: [&str; 9] = [
    "etc", "mnt", "opt", "proc", "root", "sys", "tmp", "usr", "var",
];
const STARTS_OF_A_VALUE: [&str; 2] = ["/9j/", "/Date("];

static PATH_BETWEEN_QUOTES: LazyLock<Regex> = LazyLock::new(|| {
    let quotes = String::from_iter(QUOTES);
    let parameter = r"<[\w.:-]+>";
    let variable = format!(r"\$\{{[^{{}}{quotes}\s]*\}}");
    Regex::new(&format!(
        r"[{quotes}](?:{variable})?(/(?:[\w{{:@$.]|{parameter})(?:[^{quotes}\s<>\\]|{parameter})*)[{quotes}]"
    ))
    .unwrap()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostPath {
    line: usize,
    names: Vec<String>,
}

#[must_use]
pub fn lost_paths_in(line: usize, text: &str, urls: &[FoundUrl]) -> Vec<LostPath> {
    let paths = paths_between_quotes(text);
    if paths.is_empty() {
        return Vec::new();
    }
    let known_names: HashSet<(TermKind, String)> = urls
        .iter()
        .flat_map(|found| clean_names_in(&found.url))
        .collect();
    paths
        .into_iter()
        .map(|path| LostPath {
            line,
            names: names_of_a_path(path)
                .filter(|name| !known_names.contains(name))
                .map(|(_, name)| name)
                .collect(),
        })
        .filter(|path| !path.names.is_empty())
        .collect()
}

#[must_use]
pub fn line_of_each_lost_path(reports: &[&TextReport], usage: &NameUsage) -> Vec<Vec<usize>> {
    let mut lost_names = HashSet::new();
    reports
        .iter()
        .map(|report| {
            report
                .lost_paths
                .iter()
                .filter(|path| {
                    let new_names = path
                        .names
                        .iter()
                        .filter(|name| !usage.paths.contains_key(*name))
                        .filter(|name| lost_names.insert(name.as_str()));
                    new_names.count() > 0
                })
                .map(|path| path.line)
                .collect()
        })
        .collect()
}

fn paths_between_quotes(text: &str) -> Vec<&str> {
    if !text.contains(QUOTES) {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    PATH_BETWEEN_QUOTES
        .captures_iter(text)
        .filter(|groups| !is_the_end_of_an_expression(text, groups.get_match().start()))
        .filter_map(|groups| groups.get(1))
        .map(|path| path.as_str())
        .filter(|path| !is_in_a_folder_of_a_system(path))
        .filter(|path| {
            !STARTS_OF_A_VALUE
                .iter()
                .any(|start| path.starts_with(start))
        })
        .filter(|path| seen.insert(*path))
        .collect()
}

fn is_the_end_of_an_expression(text: &str, quote: usize) -> bool {
    text[..quote].ends_with('/')
}

fn is_in_a_folder_of_a_system(path: &str) -> bool {
    path[1..]
        .split_once('/')
        .is_some_and(|(folder, _)| FOLDERS_OF_A_SYSTEM.contains(&folder))
}

fn names_of_a_path(path: &str) -> impl Iterator<Item = (TermKind, String)> {
    let names = parse_address(path)
        .filter(|url| !url.path().rsplit('/').next().is_some_and(is_a_static_file))
        .map(|url| clean_names_in(&url))
        .unwrap_or_default();
    names
        .into_iter()
        .filter(|(kind, _)| *kind == TermKind::Path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::target::sites::Site;
    use crate::target::{LoneWord, count_names};

    fn read<'text>(texts: &[&'text str]) -> (Vec<TextReport>, NameUsage) {
        let mut usage = NameUsage::default();
        let reports = texts
            .iter()
            .map(|text: &&'text str| count_names(text, LoneWord::IsAPath, &[], &mut usage))
            .collect();
        (reports, usage)
    }

    fn lines_in(texts: &[&str]) -> Vec<Vec<usize>> {
        let (reports, usage) = read(texts);
        line_of_each_lost_path(&reports.iter().collect::<Vec<_>>(), &usage)
    }

    #[test]
    fn a_path_is_found_between_any_quotes() {
        for (text, expected) in [
            (r#"{"/pedidos/{id}":{"get":{}}}"#, vec!["/pedidos/{id}"]),
            ("fetch('/api/pedidos')", vec!["/api/pedidos"]),
            ("get(`/api/${id}`)", vec!["/api/${id}"]),
            (r#"<a href="/conta/sair">"#, vec!["/conta/sair"]),
            (r#"{"a":"/a","b":"/b","c":"/a"}"#, vec!["/a", "/b"]),
            ("@app.route('/a/<int:id>/b')", vec!["/a/<int:id>/b"]),
            ("@app.route('/<nome>')", vec!["/<nome>"]),
            (r#"fetch("/Users/{id}")"#, vec!["/Users/{id}"]),
            ("fetch(`${API}/pedidos/${id}`)", vec!["/pedidos/${id}"]),
            ("push(`/${idioma}/conta`)", vec!["/${idioma}/conta"]),
            (r#""/.well-known/jwks""#, vec!["/.well-known/jwks"]),
        ] {
            assert_eq!(paths_between_quotes(text), expected, "{text}");
        }
    }

    #[test]
    fn what_is_not_a_route_is_not_found() {
        for text in [
            r#""painel""#,
            r#""//cdn.exemplo/a.js""#,
            r#""/""#,
            r#""/ um texto""#,
            r#""/>""#,
            r#""/usr/share/dict/words""#,
            r#""/Date(1609459200000)/""#,
            r#""/9j/4AAQSkZJRgABAQ""#,
            r#"t.replace(/"/g,"&quot;")"#,
            r#"path:"pedidos/:id""#,
            "/painel",
            "https://loja.exemplo/painel",
        ] {
            assert_eq!(paths_between_quotes(text), Vec::<&str>::new(), "{text}");
        }
    }

    #[test]
    fn a_path_is_lost_if_a_name_of_it_did_not_reach_the_list() {
        for (text, expected) in [
            (r#"{"/pedidos/{id}":{},"/clientes":{}}"#, vec![1, 1]),
            ("\n\nfetch('/pedidos')", vec![3]),
            (
                r#"{"url":"https://loja.exemplo/painel","path":"/painel"}"#,
                vec![],
            ),
            ("fetch('/pedidos')\nhttps://loja.exemplo/pedidos", vec![]),
            (r#"<img src="/img/logo.png">"#, vec![]),
            (r#"DB_PASSWORD="/Abc/xyz""#, vec![]),
            (r#""/pedidos/1042""#, vec![1]),
            (r#""/1042""#, vec![]),
        ] {
            assert_eq!(lines_in(&[text]), [expected], "{text}");
        }
    }

    #[test]
    fn a_path_with_the_names_of_a_url_in_the_same_line_is_not_lost() {
        let mut usage = NameUsage::default();
        let sites = [Site::parse("loja.exemplo").unwrap()];
        let text = [
            r#"{"url":"https://outra.exemplo/conta","path":"/conta"}"#,
            r#"<a href="/pedidos">"#,
        ]
        .join("\n");
        let report = count_names(&text, LoneWord::IsAPath, &sites, &mut usage);
        assert_eq!(line_of_each_lost_path(&[&report], &usage), [[2]]);
    }

    #[test]
    fn a_name_lost_in_many_files_is_counted_once() {
        let menu = r#"<a href="/conta"> <a href="/pedidos">"#;
        let routes = r#"{"/pedidos":{},"/faturas":{}}"#;
        assert_eq!(
            lines_in(&[menu, menu, routes]),
            [vec![1, 1], vec![], vec![1]]
        );
        assert_eq!(
            lines_in(&[menu, routes, "https://loja.exemplo/conta/faturas"]),
            [vec![1], vec![], vec![]]
        );
    }
}
