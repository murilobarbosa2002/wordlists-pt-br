use crate::target::credentials::LOG_LEVELS;
use crate::target::field_values::QUOTES;
use crate::target::secrets::COLUMN_SEPARATORS;
use crate::target::urls::REQUEST_METHODS;

pub fn path_in_columns(line: &str) -> Option<String> {
    COLUMN_SEPARATORS
        .into_iter()
        .find_map(|separator| path_after_a_method(&columns_of(line, separator)))
}

fn columns_of(line: &str, separator: char) -> Vec<&str> {
    line.split(separator)
        .flat_map(method_and_path_in)
        .map(without_quotes)
        .filter(|column| !column.is_empty())
        .collect()
}

fn method_and_path_in(column: &str) -> [&str; 2] {
    without_quotes(column)
        .split_once(char::is_whitespace)
        .filter(|(method, path)| is_a_method(method) && path.trim_start().starts_with(QUOTES))
        .map_or([column, ""], |(method, path)| [method, path])
}

fn without_quotes(column: &str) -> &str {
    column.trim_matches(|sign: char| sign.is_whitespace() || QUOTES.contains(&sign))
}

fn path_after_a_method(columns: &[&str]) -> Option<String> {
    let method = columns
        .windows(2)
        .position(|pair| is_a_method(pair[0]) && pair[1].starts_with('/'))?;
    let path = without_other_columns(columns[method + 1]);
    let next = columns.get(method + 2).copied().unwrap_or_default();
    let can_be_a_password_and_its_path =
        next.starts_with('/') && !next.contains(char::is_whitespace);
    if can_be_a_password_and_its_path {
        None
    } else if next.starts_with('?') && next.contains('=') {
        Some(format!("{path}{next}"))
    } else {
        Some(path.to_owned())
    }
}

fn without_other_columns(path: &str) -> &str {
    let before_the_query = path.split('?').next().unwrap_or_default();
    match before_the_query.find(COLUMN_SEPARATORS) {
        Some(end) => &path[..end],
        None => path,
    }
}

fn is_a_method(column: &str) -> bool {
    REQUEST_METHODS.contains(&column) && !LOG_LEVELS.contains(&column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_after_a_method_is_found() {
        for line in [
            "10.0.0.5|POST|/painel;maria;/Abc123|401",
            "10.0.0.5|POST|/painel,maria,/Abc123|401",
            "10.0.0.5;POST;/painel|maria|/Abc123;401",
            "GET|/painel",
            "10.0.0.5|GET|/painel|200",
            "10.0.0.5;GET;/painel;200",
            "10.0.0.5,GET,/painel,200",
            "10.0.0.5 | GET | /painel | 200",
            "| 10.0.0.5 | GET | /painel | 200 |",
            "10.0.0.5||GET||/painel||200",
            "\"10.0.0.5\";\"GET\";\"/painel\";\"200\"",
            "'10.0.0.5','GET','/painel','200'",
            "[30/Dec/2026:10:20:30 -0300]|maria|POST|/painel|200",
            "2026-12-30 10:20:30|TRACE|GET|/painel|200",
            "GET|HEAD|/painel|200",
            r#"[GIN] 2026/12/30 - 10:20:30 | 200 | 10.0.0.5 | GET      "/painel""#,
            r#"200;"GET ""/painel""";maria"#,
            r#""10.0.0.5","GET","/painel","/painel: esta pasta abre""#,
            "10.0.0.5|GET|/painel|302|/entrar",
            "maria|/Abc123|GET|/painel|200",
        ] {
            assert_eq!(path_in_columns(line).as_deref(), Some("/painel"), "{line}");
        }
    }

    #[test]
    fn a_query_in_the_next_column_comes_with_the_path() {
        for (line, expected) in [
            ("GET|/painel?a=1,2;3&b=4|200", "/painel?a=1,2;3&b=4"),
            ("GET|/painel|?a=1&b=2|200", "/painel?a=1&b=2"),
            ("GET|/painel|?Abc123|200", "/painel"),
            ("GET|/painel|a=1|200", "/painel"),
            ("GET|/painel|200|?a=1", "/painel"),
        ] {
            assert_eq!(path_in_columns(line).as_deref(), Some(expected), "{line}");
        }
    }

    #[test]
    fn a_column_that_can_be_a_password_is_not_a_path() {
        for line in [
            "10.0.0.5|maria|/Abc123|/entrar",
            "10.0.0.5;ssh;maria;/Abc123",
            "10.0.0.5|123456|/Abc123|200",
            "2026-12-30|10.0.0.5|rui.luz|/Abc123|401",
            "| 10.0.0.5 | /Abc123 |",
            "GET|maria|/Abc123",
            "10.0.0.5|POST|52998224725|/Abc123|401",
            "10.0.0.5|POST|/Abc123|/entrar|401",
        ] {
            assert_eq!(path_in_columns(line), None, "{line}");
        }
    }

    #[test]
    fn a_line_without_a_method_and_a_path_in_columns_gives_nothing() {
        for line in [
            "10.0.0.5|GET|-|400",
            "10.0.0.5|GET|painel|200",
            "10.0.0.5|get|/painel|200",
            "10.0.0.5 GET /painel 200",
            "GET /a,b/painel HTTP/1.1",
            "2026-12-30|ERROR|/var/www/painel.php|42",
            "2026-12-30|TRACE|/var/www/painel.php|42",
            "",
        ] {
            assert_eq!(path_in_columns(line), None, "{line}");
        }
    }
}
