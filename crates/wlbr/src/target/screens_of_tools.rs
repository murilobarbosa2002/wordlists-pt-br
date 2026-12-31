use std::borrow::Cow;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

use crate::target::grep::text_of_a_line_around;

const WIDTH_OF_A_WORD_IN_GOBUSTER: usize = 20;
const RESULT_OF_FFUF: &str = r"\[Status: [0-9]{3}, Size: [0-9]+, Words: [0-9]+, Lines: [0-9]+";
const SIGNS_OF_A_VALUE_INSIDE_ANOTHER: [char; 2] = ['<', ':'];
const START_OF_A_WORD_BELOW_IN_FFUF: &str = "    * ";
const PATH_AND_TEXT_OF_NMAP: &str = r"^\|[ _]\s+(/\S*?)(?::\s|\s+HTTP/[0-9])";
const FINDING_OF_NIKTO: &str =
    r"^\+ (?:OSVDB-[0-9]+: |\[[0-9]+\] )?(?:[A-Z]+ )?(/[^\s:?]*(?:\?\S*?)?):\s";
const ENTRY_OF_ROBOTS_IN_NIKTO: &str = r"^\+ .*?(?:Entry|File/dir) '(/[^'\s]*)'";
const FORM_OF_HYDRA: &str = r"^\[DATA\] attacking (http[a-z-]*://[^\s/]+/[^\s:]*):";
const MANY_TARGETS_OF_HYDRA: &str =
    r"^\[DATA\] attacking http[a-z-]*://\([0-9]+ targets\):[0-9]+(/[^\s:]*)";

static ONE_ADDRESS: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        PATH_AND_TEXT_OF_NMAP,
        FINDING_OF_NIKTO,
        ENTRY_OF_ROBOTS_IN_NIKTO,
        FORM_OF_HYDRA,
        MANY_TARGETS_OF_HYDRA,
    ]
    .map(|shape| Regex::new(shape).unwrap())
});
static RESULT_OF_GOBUSTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\r)([^\s:]+)( +)\(Status:\s[0-9]{3}\)").unwrap());
static RULES_IN_NMAP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\|[ _] ?((?:(?:[*?]\S*|\S*/\S*)\s+)*(?:[*?]\S*|\S*/\S*))\s*$").unwrap()
});

static FORM_AND_BODY_OF_HYDRA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x) ^( \[DATA\]\ attacking\ https?-(?:get|post)-forms?://(?:\[[^\]]*\]|[^:]*):[0-9]+/[^\s:]* )
        : ( (?: [^:\\] | \\. )* ) (?: : (?: [FfSs]= )? ( (?: [^:\\] | \\. )* ) )? $",
    )
    .unwrap()
});
static MARK_OF_HYDRA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\^(?:USER|PASS)(?:64)?\^").unwrap());
static WORD_IN_FFUF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^\s*[^\s\[].*\s{RESULT_OF_FFUF}")).unwrap());
static WORDS_BELOW_IN_FFUF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^{RESULT_OF_FFUF}")).unwrap());

pub fn is_a_word_in_ffuf(line: &str, line_before: &str) -> bool {
    WORD_IN_FFUF.is_match(text_after_the_progress(line))
        || text_after_the_progress(line).starts_with(START_OF_A_WORD_BELOW_IN_FFUF)
            && WORDS_BELOW_IN_FFUF.is_match(text_after_the_progress(line_before))
}

fn text_after_the_progress(line: &str) -> &str {
    line.rsplit('\r').next().unwrap_or(line)
}

pub fn with_the_form_of_hydra_as_a_query(line: &str) -> Cow<'_, str> {
    let Some(parts) = FORM_AND_BODY_OF_HYDRA.captures(line) else {
        return Cow::Borrowed(line);
    };
    let condition = parts.get(3).map_or("", |part| part.as_str());
    let (attack, body) = (&parts[1], &parts[2]);
    if condition.contains(['=', '@', '/']) || !is_a_simple_form(body) {
        return Cow::Borrowed(line);
    }
    let sign = if attack.contains('?') { '&' } else { '?' };
    let form = format!("{attack}{sign}{}", body.replace(' ', "+"));
    Cow::Owned(MARK_OF_HYDRA.replace_all(&form, "").into_owned())
}

fn is_a_simple_form(body: &str) -> bool {
    let decoded = percent_decode_str(body).decode_utf8_lossy();
    body.split('&').all(|field| field.contains('='))
        && !decoded.contains(SIGNS_OF_A_VALUE_INSIDE_ANOTHER)
}

pub fn addresses_on_the_screen_of_a_tool(line: &str) -> Vec<String> {
    let addresses = ONE_ADDRESS
        .iter()
        .filter_map(|shape| shape.captures(line)?.get(1))
        .map(|address| address.as_str().to_owned());
    addresses
        .chain(word_of_gobuster(line).map(|word| format!("/{word}")))
        .chain(rules_in_nmap(line))
        .collect()
}

fn word_of_gobuster(line: &str) -> Option<&str> {
    let (_, [word, spaces]) = RESULT_OF_GOBUSTER.captures(line)?.extract();
    let without_the_file = text_of_a_line_around(word);
    let with_the_file = (spaces.len() > 1).then_some(word);
    [Some(without_the_file), with_the_file]
        .into_iter()
        .flatten()
        .filter(|word| !word.starts_with('/'))
        .find(|word| {
            let padding = WIDTH_OF_A_WORD_IN_GOBUSTER.saturating_sub(word.chars().count());
            spaces.len() == padding + 1
        })
}

fn rules_in_nmap(line: &str) -> impl Iterator<Item = String> {
    RULES_IN_NMAP
        .captures(line)
        .and_then(|rules| rules.get(1))
        .into_iter()
        .flat_map(|rules| rules.as_str().split_whitespace())
        .map(|rule| rule.trim_start_matches('*'))
        .filter(|path| path.starts_with('/'))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tool_says_where_the_path_is() {
        for (line, expected) in [
            ("admin                (Status: 301) [Size: 355]", "/admin"),
            ("api/v1/pedidos       (Status: 200)", "/api/v1/pedidos"),
            (
                "Progress: 5 / 18 (27.78%)\rpainel               (Status: 200)",
                "/painel",
            ),
            (
                "relatorio-de-pagamentos-mensais (Status: 403) [Size: 12]",
                "/relatorio-de-pagamentos-mensais",
            ),
            (
                "loja/gobuster.txt-15-admin                (Status: 301) [Size: 355]",
                "/admin",
            ),
            (
                "loja/gobuster.txt-admin                (Status: 301) [Size: 355]",
                "/admin",
            ),
            (
                ".env-example         (Status: 200) [Size: 12]",
                "/.env-example",
            ),
            ("|   /admin/: Possible admin folder", "/admin/"),
            ("|_  /robots.txt: Robots file", "/robots.txt"),
            ("|   /config.php~    HTTP/1.1 200 OK", "/config.php~"),
            ("|_/painel/", "/painel/"),
            ("|_ /painel/", "/painel/"),
            (
                "+ OSVDB-3092: /admin/: This might be interesting",
                "/admin/",
            ),
            ("+ OSVDB-3233: GET /admin/: Entry point found", "/admin/"),
            ("+ [001436] /admin/: This might be interesting", "/admin/"),
            ("+ /admin/: This might be interesting", "/admin/"),
            (
                "+ /index.php?pagina=http://loja.exemplo/a.txt: Remote File Inclusion",
                "/index.php?pagina=http://loja.exemplo/a.txt",
            ),
            (
                "+ File/dir '/admin/' in robots.txt returned a non-forbidden or redirect HTTP code (200)",
                "/admin/",
            ),
            (
                "+ Entry '/admin/' in robots.txt returned a non-forbidden or redirect HTTP code (200)",
                "/admin/",
            ),
            (
                "[DATA] attacking http-post-form://loja.exemplo:80/conta/entrar:usuario=^USER^&senha=^PASS^:F=erro",
                "http-post-form://loja.exemplo:80/conta/entrar",
            ),
            (
                "[DATA] attacking http-post-forms://(2 targets):443/conta/entrar:usuario=^USER^&senha=^PASS^:F=erro",
                "/conta/entrar",
            ),
        ] {
            assert_eq!(
                addresses_on_the_screen_of_a_tool(line),
                [expected],
                "{line}"
            );
        }
    }

    #[test]
    fn the_form_of_hydra_becomes_a_query_without_the_marks() {
        let attack = "[DATA] attacking http-post-form://loja.exemplo:80/entrar";
        for (options, expected) in [
            (":usuario=^USER^&senha=^PASS^:F=erro", "?usuario=&senha="),
            (":usuario=^USER64^&senha=^PASS64^:S=302", "?usuario=&senha="),
            (":usuario=^USER^&senha=^PASS^", "?usuario=&senha="),
            (
                ":usuario=^USER^&senha=^PASS^:Login errado",
                "?usuario=&senha=",
            ),
            (
                ":senha=^PASS^&botao=Log In&a=1:erro",
                "?senha=&botao=Log+In&a=1",
            ),
            (
                ":usuario=^USER^&senha=Abc123:F=a\\: b",
                "?usuario=&senha=Abc123",
            ),
            (
                ":senha=^PASS^&a=%E2%9C%93&b[c]=:F=erro",
                "?senha=&a=%E2%9C%93&b[c]=",
            ),
            ("?a=1:senha=^PASS^:F=erro", "?a=1&senha="),
        ] {
            assert_eq!(
                with_the_form_of_hydra_as_a_query(&format!("{attack}{options}")),
                format!("{attack}{expected}")
            );
        }
    }

    #[test]
    fn a_line_of_hydra_without_only_a_form_stays_whole() {
        for line in [
            "attacking http-post-form://loja.exemplo:80/entrar:senha=^PASS^:F=erro",
            "[DATA] attacking http-get://loja.exemplo:80/painel:A=BASIC",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:senha=^PASS^:S=sessao=Abc123",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:senha=^PASS^:/clientes/1",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:{\"senha\"\\:\"^PASS^\"}:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:dados={\"senha\"\\:\"Abc123\"}:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:dados=%7B%22senha%22%3A%22Abc123%22%7D:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:xml=<senha>Abc123</senha>:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:login=^USER^\\:Abc123:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:^USER^&senha=^PASS^:F=erro",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:senha=^PASS^:F=erro:H=Cookie\\: a=b",
            "[DATA] attacking http-post-form://loja.exemplo:80/entrar:senha=^PASS^:H=Cookie\\: a=b",
        ] {
            assert_eq!(with_the_form_of_hydra_as_a_query(line), line);
        }
        let with_an_ipv6 = "[DATA] attacking http-post-form://[2001:db8::1]:80/entrar";
        assert_eq!(
            with_the_form_of_hydra_as_a_query(&format!("{with_an_ipv6}:senha=^PASS^:F=erro")),
            format!("{with_an_ipv6}?senha=")
        );
    }

    #[test]
    fn a_word_on_the_screen_of_ffuf_is_known_by_the_result() {
        let result = "[Status: 200, Size: 12, Words: 1, Lines: 1, Duration: 1ms]";
        let progress = ":: Progress: [18/18] :: Job [1/1] :: Errors: 0 ::";
        for (line_before, line, expected) in [
            ("", format!("admin                   {result}"), true),
            ("", format!("{progress}\r  admin       {result}"), true),
            (result, "    * SENHA: Abc123".to_owned(), true),
            (result, "\r\r    * SENHA: Abc123".to_owned(), true),
            ("", result.to_owned(), false),
            ("", format!("{progress}\r{result}"), false),
            (
                result,
                "| URL | http://loja.exemplo/admin".to_owned(),
                false,
            ),
            (
                "| URL | http://loja.exemplo/admin",
                "    * FUZZ: admin".to_owned(),
                false,
            ),
            (
                "",
                "admin                (Status: 200) [Size: 12]".to_owned(),
                false,
            ),
            ("", "admin [Status: 200]".to_owned(), false),
        ] {
            assert_eq!(is_a_word_in_ffuf(&line, line_before), expected, "{line}");
        }
    }

    #[test]
    fn a_line_of_nmap_can_have_many_paths() {
        assert_eq!(
            addresses_on_the_screen_of_a_tool("| /painel/ /conta/*/fatura */sair /busca?q=1 "),
            ["/painel/", "/conta/*/fatura", "/sair", "/busca?q=1"]
        );
        assert_eq!(
            addresses_on_the_screen_of_a_tool("|_/painel/ admin/ *.pdf$ *-print ?ordem= /conta"),
            ["/painel/", "/conta"]
        );
        assert_eq!(
            addresses_on_the_screen_of_a_tool("| *.pdf$ admin/ /painel/ /conta/ "),
            ["/painel/", "/conta/"]
        );
    }

    #[test]
    fn the_rule_of_nikto_has_the_file_and_the_entry() {
        let line = "+ GET /robots.txt: Entry '/intranet/' is returned a non-forbidden code (200)";
        assert_eq!(
            addresses_on_the_screen_of_a_tool(line),
            ["/robots.txt", "/intranet/"]
        );
    }

    #[test]
    fn what_can_be_a_password_or_a_common_text_is_not_a_path() {
        for line in [
            "Abc123                  [Status: 302, Size: 363, Words: 14, Lines: 3, Duration: 10ms]",
            "Found: [Status=302] [Length=363] [Word=Abc123] http://loja.exemplo/entrar",
            "Found: admin.loja.exemplo (Status: 200) [Size: 474]",
            "[80][http-get] host: loja.exemplo   login: maria   password: /Abc123",
            "|     maria:/Abc123 - Valid credentials",
            "| /Abc123 | maria |",
            "| /Abc123 maria",
            "+ /maria:Abc123: x",
            "[DATA] attacking cisco-enable://(2 targets):23/Abc123",
            "[DATA] attacking mysql://(2 targets):3306/loja",
            "| *Abc123*",
            "|   /home/maria *",
            "Abc123 (Status: 200)",
            "Abc123      (Status: 200)",
            "Error (Status: 500)",
            "loja/forca-bruta.txt-15-Abc123 (Status: 200)",
            "| maria | /Abc123 |",
            "+ maria: /Abc123",
            "admin",
            "admin 200",
            "admin (200)",
            "http://loja.exemplo/admin (Status: 200) [Size: 12]",
        ] {
            assert_eq!(
                addresses_on_the_screen_of_a_tool(line),
                Vec::<String>::new(),
                "{line}"
            );
        }
    }
}
