use std::sync::LazyLock;

use regex::Regex;

use crate::target::is_a_password_name;

const FOLDERS_OF_THE_SHELL: [&str; 2] = ["OLDPWD", "PWD"];

pub const SHELL_PREFIX: &str =
    r"(?: (?: arg | declare \s+ -x | env | export | set ) \s+ | \$env: )";

static SETTING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?xi)
        ^ [\s\#;%-]* {SHELL_PREFIX}?
        (["'])? ( [\w.\[\]-]+ ) \s* = \s*
        (?: "([^"]+)" | '([^']+)' | ( [^\s"'=] \S* ) )
        (?: \s+ [\#;] .* )? \s* $
        "#
    ))
    .unwrap()
});

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Quoting {
    Quoted,
    Bare,
}

pub struct Setting<'line> {
    pub name: &'line str,
    pub value: &'line str,
    pub quoting: Quoting,
}

pub fn setting_in(line: &str) -> Option<Setting<'_>> {
    let groups = SETTING.captures(line)?;
    let name = groups.get(2)?.as_str();
    let quoted = groups.get(3).or(groups.get(4)).map(|value| value.as_str());
    let bare = groups
        .get(5)
        .map(|value| value.as_str())
        .filter(|value| !is_code(value))
        .map(|value| match groups.get(1) {
            Some(quote) => value.trim_end_matches(quote.as_str()),
            None => value,
        });
    Some(Setting {
        name,
        value: quoted.or(bare)?,
        quoting: match quoted {
            Some(_) => Quoting::Quoted,
            None => Quoting::Bare,
        },
    })
}

pub fn holds_a_password(name: &str, value: &str) -> bool {
    let is_a_folder =
        FOLDERS_OF_THE_SHELL.contains(&name.trim_start_matches('-')) && value.starts_with('/');
    is_a_password_name(name) && !is_a_folder
}

fn is_code(value: &str) -> bool {
    value.ends_with(';') && !value.contains('=')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_is_only_a_name_and_a_value_is_a_setting() {
        for (line, name, value) in [
            ("DB_PASSWORD=Abc.123", "DB_PASSWORD", "Abc.123"),
            ("DB_PASSWORD=Abc/1=2&x", "DB_PASSWORD", "Abc/1=2&x"),
            ("DB_PASSWORD=\"Abc 123\"", "DB_PASSWORD", "Abc 123"),
            ("DB_PASSWORD='Abc 123'", "DB_PASSWORD", "Abc 123"),
            ("  db.password = Abc123  ", "db.password", "Abc123"),
            (
                "spring.datasource-password=Abc",
                "spring.datasource-password",
                "Abc",
            ),
            ("user[senha]=Abc", "user[senha]", "Abc"),
            ("export DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("ENV DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("ARG DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("declare -x DB_PASSWORD=\"Abc\"", "DB_PASSWORD", "Abc"),
            ("$env:DB_PASSWORD=\"Abc\"", "DB_PASSWORD", "Abc"),
            ("set \"DB_PASSWORD=Abc\"", "DB_PASSWORD", "Abc"),
            ("%prod.db.password=Abc", "prod.db.password", "Abc"),
            ("  - \"DB_PASSWORD=Abc\"", "DB_PASSWORD", "Abc"),
            ("  - 'DB_PASSWORD=Abc'", "DB_PASSWORD", "Abc"),
            ("set DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("  - DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("# DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("; DB_PASSWORD=Abc", "DB_PASSWORD", "Abc"),
            ("DB_PASSWORD=Abc # producao", "DB_PASSWORD", "Abc"),
            ("DB_PASSWORD=Abc#1", "DB_PASSWORD", "Abc#1"),
            ("password = Abc ; producao", "password", "Abc"),
            ("BANCO=Uid=sa;Pwd=Abc;", "BANCO", "Uid=sa;Pwd=Abc;"),
            ("DB_PASSWORD=\"Abc;\"", "DB_PASSWORD", "Abc;"),
        ] {
            let found = setting_in(line).map(|setting| (setting.name, setting.value));
            assert_eq!(found, Some((name, value)), "{line}");
        }
    }

    #[test]
    fn a_line_with_something_else_is_not_a_setting() {
        for line in [
            "DB_PASSWORD=",
            "DB_PASSWORD=\"\"",
            "DB_PASSWORD",
            "senha = forte e longa",
            "a senha=Abc123",
            "senha==Abc123",
            "senha=ler(campo);",
            "this.password = password;",
            "senha=\"Abc\";",
            "<input senha=Abc123>",
            "https://loja.exemplo/entrar?senha=Abc123",
            "loja.exemplo/a=b",
            "maria:Abc=123",
            "QUJDZGVm==",
        ] {
            assert!(setting_in(line).is_none(), "{line}");
        }
    }

    #[test]
    fn the_folder_of_the_shell_is_not_a_password() {
        assert!(!holds_a_password("PWD", "/var/www/loja"));
        assert!(!holds_a_password("OLDPWD", "/var/www"));
        assert!(!holds_a_password("-PWD", "/var/www"));
        for (name, value) in [("PWD", "Abc123"), ("Pwd", "/Abc"), ("DB_PWD", "/Abc")] {
            assert!(holds_a_password(name, value), "{name}");
        }
        assert!(!holds_a_password("PORTA", "8080"));
    }
}
