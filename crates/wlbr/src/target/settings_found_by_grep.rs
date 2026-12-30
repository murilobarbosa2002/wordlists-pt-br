use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::SCHEME_END;
use crate::target::field_values::QUOTES;
use crate::target::grep::{file_and_text, is_a_config_file};
use crate::target::logins::has_a_login_before_a_host;
use crate::target::passwords_in_paths::starts_with_a_route;
use crate::target::secrets::{Certainty, Secret, SecretKind, is_a_literal};
use crate::target::settings::{Quoting, Setting, holds_a_password, setting_in};
use crate::target::urls::starts_with_a_scheme;

static OPERATOR_OF_A_MAKEFILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*[\w.-]+\s*)[:?]=").unwrap());
static PATHS_AFTER_THE_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([^=]*=\s*\S+)(?:\s+/\S*)+\s*$").unwrap());
static NAME_AND_SCHEME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^[\s#;-]*(?:export\s+)?["']?[\w.-]+["']?\s*=\s*["']?[a-z][a-z0-9+.-]*://"#)
        .unwrap()
});
static NAME_OF_A_VARIABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?x)^(?:
            [A-Za-z_]\w* (?: \.[A-Za-z_]\w* )+
          | [A-Za-z_][\w.:]* (?: \(\) | \(["':].*\) | \[["':].*\] )
          | \$\w.*
          | <.*>
          | (?: \#\{ | @{1,2} | __ | % ) \w[\w.]* (?: \}\#? | @{1,2} | __ | % )
          | %\(.*
          | \[.*\]
          | `.*`
        )$
        | \$[({] | \{\{"#,
    )
    .unwrap()
});
static SWITCH_NUMBER_OR_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?xi)^(?:
            true | false | yes | no | on | off | none | null
          | allow | warn | deny | forbid
          | [0-9]{1,3}
          | [~^<>=]* [0-9]+ (?: \.[0-9*]+ )+ (?: -[\w.]+ )? (?: ,[~^<>=]*[0-9.]+ )*
        )$",
    )
    .unwrap()
});
static WORD_IN_PLACE_OF_A_PASSWORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:senha|password)$").unwrap());
static NAME_OF_A_PLACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:dir|file|page|path|route|uri|url)$").unwrap());

pub fn password_of_a_setting_found_by_grep(line: &str, text: &str) -> Option<Secret> {
    let (file, found) = file_and_text(line)?;
    let found = OPERATOR_OF_A_MAKEFILE.replace(found, "${1}=");
    let setting = PATHS_AFTER_THE_VALUE
        .captures(&found)
        .and_then(|groups| groups.get(1))
        .map_or(&*found, |setting| setting.as_str());
    let range = if NAME_AND_SCHEME.is_match(setting) && has_a_login_before_a_host(setting) {
        range_of_a_url_with_a_login(text)?
    } else {
        setting_in(setting).filter(|setting| is_a_typed_password(setting, file))?;
        0..text.len()
    };
    Some(Secret {
        range,
        kind: SecretKind::Password,
        certainty: Certainty::Sure,
    })
}

fn range_of_a_url_with_a_login(text: &str) -> Option<Range<usize>> {
    let login = text.find(SCHEME_END)? + SCHEME_END.len();
    let scheme = text[..login]
        .rfind(|sign: char| !sign.is_ascii_alphanumeric() && !SCHEME_END.contains(sign))
        .map_or(0, |sign| sign + 1);
    if starts_with_a_scheme(&text[scheme..]) {
        let end = text[login..].find('@')?;
        return Some(login..login + end);
    }
    let end = text[login..].find(|sign: char| sign.is_whitespace() || QUOTES.contains(&sign));
    Some(0..end.map_or(text.len(), |end| login + end))
}

fn is_a_typed_password(setting: &Setting, file: &str) -> bool {
    let Setting {
        name,
        value,
        quoting,
    } = *setting;
    let is_typed = if is_a_config_file(file) {
        !NAME_OF_A_VARIABLE.is_match(value)
    } else {
        quoting == Quoting::Quoted && is_a_literal(&format!("\"{value}\""))
    };
    let is_a_route = value.strip_prefix('/').is_some_and(starts_with_a_route);
    is_typed
        && holds_a_password(name, value)
        && !NAME_OF_A_PLACE.is_match(name)
        && value.contains(char::is_alphanumeric)
        && !value.contains(char::is_whitespace)
        && !WORD_IN_PLACE_OF_A_PASSWORD.is_match(value)
        && !is_a_route
        && !starts_with_a_scheme(value)
        && !SWITCH_NUMBER_OR_VERSION.is_match(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_found(line: &str) -> bool {
        password_of_a_setting_found_by_grep(line, line).is_some()
    }

    #[test]
    fn a_setting_with_a_typed_value_is_a_secret() {
        for line in [
            "etc/my.cnf:3:password = Abc123",
            "etc/my.cnf:3:1:password = Abc123",
            "etc/my.cnf-3-password = Abc123",
            "etc/my.cnf:password=Abc123",
            "backup/2026-12-30/my.cnf-3-password = Abc123",
            "HEAD:etc/my.cnf:3:password = Abc123",
            "settings.toml:3:password = \"Abc123\"",
            "setup.cfg:3:password = flamengo",
            "prod.tfvars:3:db_password = \"Abc$123!\"",
            "etc/app.conf:DB_PASSWORD=flamengo /panorama",
            "app/.env.local:4:DB_PASSWORD=Abc(123)",
            "bin/deploy:4:DB_PASSWORD = Abc123",
            "Makefile:12:DB_PASSWORD := Abc123",
            "Makefile:DB_PASSWORD ?= Abc123",
            "src/main.go:12:\tPassword = \"Abc123\"",
            "src/main.rb:12:password = \"Abc123\" # producao",
        ] {
            assert!(is_found(line), "{line}");
        }
    }

    #[test]
    fn a_url_with_a_login_that_is_not_a_page_is_a_secret() {
        for line in [
            "app/.env.local:4:DATABASE_URL=mysql://ana:Abc1,xyz9@10.0.0.5/estoque",
            "app/.env.local:4:DATABASE_URL=mysql://ana:Abc1,xyz9@10.0.0.5/estoque;",
            "settings.toml:3:banco = \"postgres://ana:Abc123@10.0.0.5/estoque\"",
        ] {
            assert!(is_found(line), "{line}");
        }
        for line in [
            "app/.env.local:4:DATABASE_URL=mysql://10.0.0.5/estoque",
            "app.log:4:GET /api mysql://ana:Abc123@10.0.0.5/estoque",
        ] {
            assert!(!is_found(line), "{line}");
        }
    }

    #[test]
    fn only_the_login_of_a_page_leaves_and_another_url_stays() {
        for (line, expected) in [
            (
                "app.toml:3:api = \"https://ana:Abc1,xyz9@loja.exemplo/api\"",
                "ana:Abc1,xyz9",
            ),
            (
                "a.sh:3:DB=mysql://ana:Abc123@db/x URL=https://loja.exemplo/painel",
                "a.sh:3:DB=mysql://ana:Abc123@db/x",
            ),
            (
                "a.json:3:db=\"mysql://ana:Abc123@db/x\", url=\"https://loja.exemplo/painel\"",
                "a.json:3:db=\"mysql://ana:Abc123@db/x",
            ),
        ] {
            let found = password_of_a_setting_found_by_grep(line, line);
            assert_eq!(
                found.map(|secret| &line[secret.range]),
                Some(expected),
                "{line}"
            );
        }
    }

    #[test]
    fn a_variable_a_call_or_a_mark_of_a_template_is_not_a_password() {
        for value in [
            "var.senha",
            "$SENHA",
            "${SENHA}",
            "\"${SENHA}\"",
            "$(gera_senha)",
            "\"{{senha}}\"",
            "\"<sua-senha>\"",
            "%(senha)s",
            "%SENHA%",
            "#{SENHA}",
            "@@SENHA@@",
            "__SENHA__",
            "`gera_senha`",
            "ENV[\"SENHA\"]",
            "credentials('banco')",
            "[\"dep:senha\"]",
            "\"Digite a senha\"",
        ] {
            let line = format!("app/my.cnf:3:password = {value}");
            assert!(!is_found(&line), "{line}");
        }
    }

    #[test]
    fn a_value_that_cannot_be_a_password_is_not_one() {
        for value in [
            "False",
            "yes",
            "none",
            "\"warn\"",
            "Senha",
            "16",
            "\"7.3\"",
            "\">=0.0.3,<1.0\"",
            "\"0.6.0-rc.1\"",
            "\"*\"",
            "********",
            "/conta/redefinir-senha",
            "\"https://loja.exemplo/senha\"",
        ] {
            let line = format!("app/my.cnf:3:password = {value}");
            assert!(!is_found(&line), "{line}");
        }
    }

    #[test]
    fn another_name_or_another_file_is_not_a_password() {
        for line in [
            "app.toml:3:password_file = \"senhas-Abc123\"",
            "app.toml:3:origins = [\"https://loja.exemplo/painel\"]",
            "src/main.go:12:password = senha",
            "src/main.go:password = \"Abc123\"",
            "src/main.rb:12:password = \"senha\"",
            "config/config.go:12:password = Abc123",
            "/painel/entrar:password=Abc123",
            "loja.exemplo/entrar:password=Abc123",
            "password = Abc123",
        ] {
            assert!(!is_found(line), "{line}");
        }
    }
}
