use std::sync::LazyLock;

use regex::Regex;

use crate::target::credentials::SCHEME_END;
use crate::target::passwords_in_paths::starts_with_a_route;
use crate::target::secrets::{Secret, is_the_number_of_a_user, looks_like_a_credential};
use crate::target::signed_users::signed_user_before;
use crate::target::{PAGE_EXTENSIONS, stem_before};

const FIRST_SIGNS_OF_A_NAME: [char; 3] = ['/', '.', '_'];
const SIGNS_BEFORE_A_LOGIN: [char; 7] = ['(', '\'', '"', '`', '*', '=', ';'];
const LONG_ENDS_OF_A_SITE: [&str; 20] = [
    "blog",
    "cloud",
    "corp",
    "example",
    "exemplo",
    "homolog",
    "host",
    "info",
    "internal",
    "interno",
    "intranet",
    "live",
    "local",
    "localhost",
    "online",
    "shop",
    "site",
    "store",
    "tech",
    "test",
];

static USER_THAT_IS_NOT_A_FOLDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)^(?:
            [\w.+-]+ @ (?: \p{L}[\w.-]* | [0-9]{1,3} (?: \.[0-9]{1,3} ){3} )
          | [\w-][\w.-]* \\{1,2} [\w.+$-]+
          | \p{L}[\w-]* (?: \.[\w-]+ )* \.\p{Ll}{4,}[\w-]* \$?
        )$",
    )
    .unwrap()
});
static MONTH_OR_DAY: LazyLock<Regex> = LazyLock::new(|| {
    let (year, month) = ("(?:19|20)[0-9]{2}", "(?:0[1-9]|1[0-2])");
    Regex::new(&format!(
        "^(?:{year}[/.-]?{month}(?:[/.-]?(?:0[1-9]|[12][0-9]|3[01]))?|{month}[/.-]?{year})$"
    ))
    .unwrap()
});
static MORE_THAN_A_LOGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\s|{SCHEME_END}|[?&][\w.\[\]-]+=")).unwrap());
static FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\w./-]*\.[a-z]{2,10}[0-9]?(?:$|[/?#,;])").unwrap());

pub fn password_after_a_slash(text: &str) -> Option<Secret> {
    let line = text.trim();
    let signed_user = signed_user_before(['/'; 2], line);
    let before_the_slash = signed_user.or_else(|| line.split('/').next())?;
    let after_the_slash = line[before_the_slash.len()..].strip_prefix('/')?;
    let is_a_login = !MONTH_OR_DAY.is_match(before_the_slash)
        && (signed_user.is_some() || ends_with_a_user(before_the_slash))
        && !MORE_THAN_A_LOGIN.is_match(line);
    let end = text.trim_end().len();
    (is_a_login && !is_a_path(after_the_slash))
        .then(|| looks_like_a_credential(end - after_the_slash.len()..end))
}

fn ends_with_a_user(text: &str) -> bool {
    let user = text.rsplit(SIGNS_BEFORE_A_LOGIN).next().unwrap_or(text);
    is_the_number_of_a_user(user)
        || (USER_THAT_IS_NOT_A_FOLDER.is_match(user) && !is_a_site_or_a_page(user))
}

fn is_a_site_or_a_page(text: &str) -> bool {
    !text.contains(['@', '\\'])
        && (stem_before(text, &LONG_ENDS_OF_A_SITE).is_some()
            || stem_before(text, &PAGE_EXTENSIONS).is_some())
}

fn is_a_path(text: &str) -> bool {
    let name = text.trim_start_matches(FIRST_SIGNS_OF_A_NAME);
    starts_with_a_route(name) || FILE.is_match(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found_in(text: &str) -> Option<&str> {
        password_after_a_slash(text).map(|secret| &text[secret.range])
    }

    #[test]
    fn what_comes_after_a_user_that_is_not_a_folder_is_found() {
        for user in [
            "maria.silva",
            "maria.da.silva",
            "maria.silva2024",
            "maria.silva-ext",
            "svc.backup$",
            "maria.silva@loja.exemplo",
            "maria@10.0.0.5",
            r"LOJA\maria",
            r"loja.local\\maria",
            "20241234",
            "529.982.247-25",
            "11.222.333/0001-81",
            "+5511999998888",
            "(11)99999-8888",
        ] {
            for after_the_slash in ["Abc123", "Flamengo2024", "Abc#2024", "Ab1/xyz1", "/Abc123"] {
                let line = format!("  {user}/{after_the_slash} ");
                assert_eq!(found_in(&line), Some(after_the_slash), "{line}");
            }
        }
    }

    #[test]
    fn a_sign_before_the_user_hides_nothing() {
        for line in [
            "(maria.silva/Abc123",
            "'maria.silva/Abc123",
            "\"maria.silva/Abc123",
            "`maria.silva/Abc123",
            "**maria.silva/Abc123",
            "login=maria.silva/Abc123",
            "loja.exemplo;maria.silva/Abc123",
        ] {
            assert_eq!(found_in(line), Some("Abc123"), "{line}");
        }
    }

    #[test]
    fn a_path_is_not_a_login() {
        for line in [
            "painel/X9kP2",
            "LOJA/X9kP2",
            "Loja.Servicos/X9kP2",
            "loja.app/X9kP2",
            "pedido.action/X9kP2",
            "pacote@1.2.3/X9kP2",
            r"..\painel/X9kP2",
            r"LOJA\maria|10.0.0.5|GET|/api2/pedidos|200",
            "10.0.0.5/X9kP2",
            "2024/X9kP2",
            "2024/05/X9kP2",
            "05-2024/X9kP2",
            "20241231/X9kP2",
            "/maria.silva/X9kP2",
            "https://maria.silva/X9kP2",
            "maria.silva/pedidos",
            "loja.agency/_log",
            "loja.agency/X9kP2.php",
            "loja.agency/X9kP2.php,200",
            "maria.silva/",
            "maria.silva",
        ] {
            assert_eq!(found_in(line), None, "{line}");
        }
    }

    #[test]
    fn a_site_is_not_a_user() {
        for line in [
            "loja.blog/X9kP2",
            "loja.cloud/X9kP2",
            "loja.corp/X9kP2",
            "loja.example/X9kP2",
            "loja.exemplo/X9kP2",
            "loja.homolog/X9kP2",
            "loja.host/X9kP2",
            "loja.info/X9kP2",
            "loja.internal/X9kP2",
            "loja.interno/X9kP2",
            "loja.intranet/X9kP2",
            "loja.live/X9kP2",
            "loja.local/X9kP2",
            "loja.localhost/X9kP2",
            "loja.online/X9kP2",
            "loja.shop/X9kP2",
            "loja.site/X9kP2",
            "loja.store/X9kP2",
            "loja.tech/X9kP2",
            "loja.test/X9kP2",
        ] {
            assert_eq!(found_in(line), None, "{line}");
        }
    }

    #[test]
    fn a_line_with_more_than_a_login_is_left_alone() {
        for line in [
            "10482 /nfe4/consulta?chave=1",
            "maria.silva /X9kP2",
            "maria.silva/ws01 GET /painel",
            "maria.silva/X9kP2,https://loja.exemplo/pedidos",
            "processo=12345/2024&vara=3",
            "cnpj=11222333/0001-81&razao=loja&uf=SP",
            "98765/oauth2/token?state=1",
        ] {
            assert_eq!(found_in(line), None, "{line}");
        }
    }
}
