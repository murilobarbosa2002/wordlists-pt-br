use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::{NEVER_IN_A_USER, starts_with_a_domain};
use crate::target::grep::is_a_file;
use crate::target::passwords_in_paths::starts_with_a_route;
use crate::target::secrets::COLUMN_SEPARATORS;
use crate::target::urls::REQUEST_METHODS;
use crate::target::{PAGE_EXTENSIONS, stem_before};
use crate::url_terms::URL_START;

const MOST_BACKSLASHES: usize = 4;

static ACCOUNT_AND_PASSWORD: LazyLock<Regex> = LazyLock::new(|| {
    let user = format!(r"\s\\+*{}", regex::escape(NEVER_IN_A_USER));
    let separators = regex::escape(&COLUMN_SEPARATORS.iter().collect::<String>());
    let backslashes = format!(r"\\{{1,{MOST_BACKSLASHES}}}");
    Regex::new(&format!(
        r#"(?x)^
        (?: [^\s\\:?&]* [^\w\s\\:?&./-] )?
        (?<account>
            (?: \. | [0-9]{{1,3}}(?:\.[0-9]{{1,3}}){{3}} | [\w.&-]*[A-Za-z][\w.&-]* ) {backslashes}
            (?<other_levels> (?: [\w.-]+ {backslashes} )* )
            (?<user> [^.{user}] [^{user}]* )
            : ["']?
            (?<password> [^\s"':\\/{separators}] [^\s"{separators}]* )
        )
        "#
    ))
    .unwrap()
});
static ENCODED_LETTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^(?:u[0-9A-Fa-f]{4}|x[0-9A-Fa-f]{2})").unwrap());
static NUMBER_OF_A_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]+(?::|$)").unwrap());
static ADDRESS_IN_A_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i){URL_START}|^[\w.-]+='?/|\('/")).unwrap());
static PARAMETER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[?&][\w.\[\]-]+=").unwrap());

pub fn account_with_a_password(column: &str) -> Option<Range<usize>> {
    let groups = ACCOUNT_AND_PASSWORD.captures(column)?;
    let (user, password) = (&groups["user"], &groups["password"]);
    let can_be_a_file_or_a_class = !groups["other_levels"].is_empty()
        || is_a_file(user)
        || stem_before(user, &PAGE_EXTENSIONS).is_some()
        || ENCODED_LETTER.is_match(user);
    let is_a_site_in_a_file = groups["account"].starts_with('.')
        && password.contains('/')
        && starts_with_a_domain(password);
    let is_the_text_of_a_file = NUMBER_OF_A_LINE.is_match(password)
        || REQUEST_METHODS.contains(&password)
        || ADDRESS_IN_A_FILE.is_match(password)
        || is_a_site_in_a_file
        || (can_be_a_file_or_a_class && starts_with_a_route(password));
    let account = groups.name("account")?.range();
    let after_the_password = PARAMETER
        .find(password)
        .map_or(0, |parameter| password.len() - parameter.start());
    (!is_the_text_of_a_file).then_some(account.start..account.end - after_the_password)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account_in(column: &str) -> Option<&str> {
        account_with_a_password(column).map(|range| &column[range])
    }

    #[test]
    fn an_account_with_a_password_is_found() {
        for account in [
            r"LOJA\maria:Abc123",
            r"LOJA\\maria:Abc123",
            r"LOJA\\\\maria:Abc123",
            r"loja\maria:Abc123",
            r"loja.local\maria.silva:Abc123",
            r"P&D\maria:Abc123",
            r".\maria:Abc123",
            r"10.0.0.5\maria:Abc123",
            r"LOJA\svc_backup$:Abc123",
            r"LOJA\52998224725:Abc123",
            r"LOJA\maria:flamengo",
            r"LOJA\maria:12ab",
            r"LOJA\maria:Abc:12",
            r"LOJA\maria:'Abc123'",
            r"LOJA\maria:Abc/123",
            r"LOJA\maria:Loja.segura/Abc123",
        ] {
            assert_eq!(account_in(account), Some(account), "{account}");
        }
    }

    #[test]
    fn a_user_that_can_be_a_file_or_a_class_has_a_password_that_is_not_a_route() {
        for (account, route) in [
            (r"LOJA\svc.sql:Abc123", r"LOJA\svc.sql:pedidos"),
            (r"LOJA\ana.pl:Abc123", r"loja\painel.aspx:pedidos"),
            (r"LOJA\TI\maria:Abc123", r"App\Controller\Painel:index"),
            (r"LOJA\u001234:Abc123", r"Usu\u00e1rio:novo/pedido"),
            (r"LOJA\xe1:Abc123", r"Usu\xe1rio:novo/pedido"),
        ] {
            assert_eq!(account_in(account), Some(account), "{account}");
            assert_eq!(account_in(route), None, "{route}");
        }
    }

    #[test]
    fn the_password_ends_with_the_column_or_with_the_value() {
        for column in [
            r"LOJA\maria:Abc123;/pedidos",
            r"LOJA\maria:Abc123|/pedidos",
            r"LOJA\maria:Abc123,/pedidos",
            r"LOJA\maria:Abc123&ordem=nome",
            r"LOJA\maria:Abc123?ordem=nome",
        ] {
            assert_eq!(account_in(column), Some(r"LOJA\maria:Abc123"), "{column}");
        }
    }

    #[test]
    fn a_sign_before_the_domain_hides_nothing() {
        for before in [
            "'",
            "\"",
            "(",
            "[",
            "{",
            "`",
            "**",
            "+",
            "~",
            "<",
            "•",
            "login=",
            "login='",
            "/entrar->",
            "/entrar=>",
        ] {
            let column = format!(r"{before}LOJA\maria:Abc123");
            assert_eq!(account_in(&column), Some(r"LOJA\maria:Abc123"), "{column}");
        }
    }

    #[test]
    fn a_path_or_a_class_is_not_an_account() {
        for column in [
            r"App\Controller\Painel::index",
            r"App\Painel::index",
            r"App\Painel@index",
            r"loja\painel.php:12",
            r"loja\Painel.cs:12:8",
            r"loja\Painel.cs:12:/pedidos",
            r"loja\Painel.cs:12:GET",
            r"loja\Painel.cs:GET",
            r"loja\painel:/pedidos",
            r"loja\painel:\x",
            r".\urls:loja.exemplo/pedidos",
            r"loja\painel.jsx:'/pedidos'",
            r"loja\painel.jsx:rotas.get('/pedidos')",
            r"loja\deploy.sh:API_URL=https://loja.exemplo/pedidos",
            r"loja\deploy.sh:API_URL=/pedidos",
            r"loja\deploy.sh:API_URL='/pedidos'",
            r".\ajuda.adoc:<https://loja.exemplo/pedidos>",
            r"/busca?tela=App\Painel:index",
            r"/busca?a=1&tela=App\Painel:index",
            r"/loja/App\Painel:index",
            r"loja\.exemplo:8443/painel",
            r"loja\d+:editar",
            r"..\painel:novo",
            r"C:\loja\painel:x",
            r"\\servidor\pasta:x",
            r"LOJA\maria",
            r"LOJA\maria:",
            r"LOJA\maria:;/pedidos",
            r"LOJA\maria:|/pedidos",
            r"LOJA\maria:,/pedidos",
            "loja/maria:Abc123",
        ] {
            assert_eq!(account_in(column), None, "{column}");
        }
    }
}
