mod urls;

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use percent_encoding::{CONTROLS, percent_decode_str, utf8_percent_encode};
use regex::Regex;
use url::{Position, Url};

use crate::pii::{
    SHORTEST_TOKEN, contains_cnpj, contains_document_or_email, is_personal_data_in_curated_list,
};
use crate::terms::TermKind;
use crate::url_terms::names_in;
use crate::variations::{Plural, variations};
use urls::find_urls;

const MAX_LENGTH: usize = 100;
const MAX_WORDS: usize = 5;
const MAX_DIGITS: usize = 4;
const LONGEST_NUMBER: usize = 3;
const SHORTEST_HASH: usize = 8;
const SYMBOLS_IN_A_PATH: &str = "-_.~+:$";
const SYMBOLS_IN_A_PARAMETER: &str = "-_.[]:$";
const PASSWORD_MARKS: [&str; 4] = ["password", "passwd", "pwd", "senha"];
const SHORT_PASSWORD_WORD: &str = "pass";
const WORDS_THAT_CONTAIN_SENHA: [&str; 2] = ["desenha", "resenha"];
const PAGE_EXTENSIONS: [&str; 19] = [
    "action", "ashx", "asmx", "asp", "aspx", "cfm", "cgi", "do", "htm", "html", "jsf", "json",
    "jsp", "jspx", "php", "pl", "svc", "xhtml", "xml",
];
const STATIC_EXTENSIONS: [&str; 18] = [
    "avif", "bmp", "css", "eot", "gif", "ico", "jpeg", "jpg", "mp3", "mp4", "otf", "png", "svg",
    "ttf", "webm", "webp", "woff", "woff2",
];

static ACCOUNT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{Alphabetic}0-9]@\p{Alphabetic}").unwrap());
static CAMEL_CASE_BOUNDARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\p{Lowercase})(\p{Uppercase})").unwrap());
static VEHICLE_PLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|[^a-z0-9])[a-z]{3}-?[0-9][a-z][0-9]{2}($|[^a-z0-9])").unwrap()
});

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TargetLists {
    pub paths: Vec<String>,
    pub parameters: Vec<String>,
    pub urls: usize,
    pub lines_without_a_url: usize,
    pub lines_with_personal_data: Vec<usize>,
    pub lines_with_token_or_phone: Vec<usize>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SensitiveData {
    TokenOrPhone,
    DocumentOrAccount,
}

#[must_use]
pub fn build_target_lists(text: &str) -> TargetLists {
    let mut lists = TargetLists::default();
    let mut path_usage = HashMap::new();
    let mut parameter_usage = HashMap::new();
    let mut names_by_page: HashMap<String, HashSet<(TermKind, String)>> = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let urls = find_urls(line);
        if urls.is_empty() {
            lists.lines_without_a_url += 1;
        }
        lists.urls += urls.len();
        match urls.iter().filter_map(find_sensitive_data).max() {
            Some(SensitiveData::DocumentOrAccount) => {
                lists.lines_with_personal_data.push(index + 1);
            }
            Some(SensitiveData::TokenOrPhone) => lists.lines_with_token_or_phone.push(index + 1),
            None => {}
        }
        for url in &urls {
            let known_names = names_by_page.entry(page_key(url)).or_default();
            for (kind, raw_name) in without_split_documents(names_in(url)) {
                let Some(name) = clean_name(&raw_name, kind) else {
                    continue;
                };
                if known_names.insert((kind, name.clone())) {
                    count_use(
                        match kind {
                            TermKind::Path => &mut path_usage,
                            TermKind::Parameter => &mut parameter_usage,
                        },
                        name,
                    );
                }
            }
        }
    }
    lists.paths = to_list(path_usage, TermKind::Path);
    lists.parameters = to_list(parameter_usage, TermKind::Parameter);
    lists
}

fn count_use(usage: &mut HashMap<String, usize>, name: String) {
    *usage.entry(name).or_insert(0) += 1;
}

fn find_sensitive_data(url: &Url) -> Option<SensitiveData> {
    let after_the_host = url[Position::BeforePath..].replace('+', " ");
    let parts: Vec<&str> = after_the_host
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let is_in_a_part_or_a_pair = |is_sensitive: fn(&str) -> bool| {
        parts.iter().any(|part| is_sensitive(part))
            || parts.windows(2).any(|pair| is_sensitive(&pair.join("/")))
    };
    let has_credentials = !url.username().is_empty() || url.password().is_some();
    let decoded = percent_decode_str(&after_the_host).decode_utf8_lossy();
    if has_credentials
        || ACCOUNT.is_match(&decoded)
        || has_a_password(&decoded)
        || is_in_a_part_or_a_pair(contains_document_or_email)
    {
        Some(SensitiveData::DocumentOrAccount)
    } else if is_in_a_part_or_a_pair(is_personal_data_in_curated_list) {
        Some(SensitiveData::TokenOrPhone)
    } else {
        None
    }
}

fn has_a_password(text: &str) -> bool {
    text.match_indices('=').any(|(position, _)| {
        let name = text[..position]
            .rsplit(['?', '&', ';', '#', '/', '='])
            .next()
            .unwrap_or_default();
        let value = &text[position + 1..];
        !value.is_empty() && !value.starts_with(['&', ';', '#']) && is_a_password_name(name)
    })
}

fn is_a_password_name(name: &str) -> bool {
    let without_lookalikes = WORDS_THAT_CONTAIN_SENHA
        .iter()
        .fold(name.to_lowercase(), |text, word| text.replace(word, " "));
    let has_a_mark = PASSWORD_MARKS
        .iter()
        .any(|mark| without_lookalikes.contains(mark));
    has_a_mark
        || CAMEL_CASE_BOUNDARY
            .replace_all(name, "${1}_${2}")
            .to_lowercase()
            .split(|character: char| !character.is_alphabetic())
            .any(|word| word == SHORT_PASSWORD_WORD)
}

fn without_split_documents(names: Vec<(TermKind, String)>) -> Vec<(TermKind, String)> {
    let halves: HashSet<usize> = names
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| is_a_split_document(pair))
        .flat_map(|(index, _)| [index, index + 1])
        .collect();
    names
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !halves.contains(index))
        .map(|(_, name)| name)
        .collect()
}

fn is_a_split_document(pair: &[(TermKind, String)]) -> bool {
    let [(TermKind::Path, first), (TermKind::Path, second)] = pair else {
        return false;
    };
    contains_cnpj(&format!("{first}/{second}")) && !contains_cnpj(first) && !contains_cnpj(second)
}

fn page_key(url: &Url) -> String {
    let parts: Vec<&str> = url
        .path()
        .split('/')
        .map(without_details)
        .filter(|part| !part.is_empty())
        .collect();
    format!("{}/{}", url.host_str().unwrap_or_default(), parts.join("/"))
}

fn without_details(name: &str) -> &str {
    name.split([';', ',', '(']).next().unwrap_or_default()
}

fn clean_name(raw_name: &str, kind: TermKind) -> Option<String> {
    let name = without_details(raw_name);
    let symbols = match kind {
        TermKind::Path => SYMBOLS_IN_A_PATH,
        TermKind::Parameter => SYMBOLS_IN_A_PARAMETER,
    };
    let is_static_file = kind == TermKind::Path && stem_before(name, &STATIC_EXTENSIONS).is_some();
    if is_static_file
        || !has_the_shape_of_a_name(name, symbols)
        || is_an_identifier(name)
        || is_personal_data_in_curated_list(name)
    {
        return None;
    }
    Some(name.to_owned())
}

fn has_the_shape_of_a_name(name: &str, symbols: &str) -> bool {
    let words = name.split(['-', '_']).filter(|word| !word.is_empty());
    name.contains(char::is_alphabetic)
        && name
            .strip_prefix('@')
            .unwrap_or(name)
            .chars()
            .all(|character| {
                character.is_alphabetic()
                    || character.is_ascii_digit()
                    || symbols.contains(character)
            })
        && name.chars().count() <= MAX_LENGTH
        && words.count() <= MAX_WORDS
}

fn is_an_identifier(name: &str) -> bool {
    let digits = name.chars().filter(char::is_ascii_digit).count();
    let has_long_number = name
        .split(|character: char| !character.is_ascii_digit())
        .any(|number| number.len() > LONGEST_NUMBER && !is_a_year(number));
    let has_a_code = name
        .split(|character: char| !character.is_alphanumeric())
        .any(|part| is_a_hash(part) || part.len() >= SHORTEST_TOKEN);
    digits > MAX_DIGITS || has_long_number || has_a_code || VEHICLE_PLATE.is_match(name)
}

fn is_a_year(number: &str) -> bool {
    number.len() == 4 && (number.starts_with("19") || number.starts_with("20"))
}

fn is_a_hash(part: &str) -> bool {
    part.len() >= SHORTEST_HASH
        && part.chars().all(|character| character.is_ascii_hexdigit())
        && part.contains(|character: char| character.is_ascii_digit())
        && part.contains(|character: char| character.is_ascii_alphabetic())
}

fn stem_before<'name>(name: &'name str, extensions: &[&str]) -> Option<&'name str> {
    let (stem, extension) = name.rsplit_once('.')?;
    let is_listed = extensions.contains(&extension.to_ascii_lowercase().as_str());
    (is_listed && !stem.is_empty()).then_some(stem)
}

fn to_list(usage: HashMap<String, usize>, kind: TermKind) -> Vec<String> {
    let mut by_usage: Vec<(String, usize)> = usage.into_iter().collect();
    by_usage.sort_by(|(name, count), (other_name, other_count)| {
        other_count.cmp(count).then(name.cmp(other_name))
    });
    let names: Vec<String> = by_usage.into_iter().map(|(name, _)| name).collect();
    let derived: Vec<String> = names
        .iter()
        .flat_map(|name| derived_names(name, kind))
        .filter(|name| name.is_ascii() && name.contains(char::is_alphabetic))
        .collect();
    let mut seen = HashSet::new();
    names
        .iter()
        .map(|name| utf8_percent_encode(name, CONTROLS).to_string())
        .chain(derived)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

fn derived_names(name: &str, kind: TermKind) -> Vec<String> {
    let mut derived = variations(name, kind, Plural::Add);
    if let Some(stem) = stem_before(name, &PAGE_EXTENSIONS).filter(|_| kind == TermKind::Path) {
        derived.push(stem.to_owned());
        derived.extend(variations(stem, kind, Plural::Add));
    }
    derived
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lists_from(urls: &[&str]) -> TargetLists {
        build_target_lists(&urls.join("\n"))
    }

    fn has(list: &[String], name: &str) -> bool {
        list.iter().any(|term| term == name)
    }

    #[test]
    fn most_used_names_come_first_and_variations_last() {
        let lists = lists_from(&[
            "https://loja.exemplo/painel/pedido",
            "https://loja.exemplo/painel/nota-fiscal",
            "https://loja.exemplo/painel/nota-fiscal/emitir",
        ]);
        assert_eq!(
            lists.paths,
            [
                "painel",
                "nota-fiscal",
                "emitir",
                "pedido",
                "paineis",
                "nota_fiscal",
                "notafiscal",
                "pedidos"
            ]
        );
    }

    #[test]
    fn a_page_counts_once_whatever_its_query() {
        let lists = lists_from(&[
            "https://loja.exemplo/zebra?pagina=1",
            "https://loja.exemplo/zebra?pagina=2",
            "http://loja.exemplo/zebra?ordem=nome",
            "https://loja.exemplo/abelha/a",
            "https://loja.exemplo/abelha/b?ordem=data",
        ]);
        assert_eq!(lists.paths[0], "abelha");
        assert_eq!(lists.parameters, ["ordem", "pagina"]);
        assert_eq!(lists.urls, 5);
    }

    #[test]
    fn personal_data_leaves_and_the_rest_of_the_url_stays() {
        let lists = lists_from(&[
            "https://loja.exemplo/cliente/529.982.247-25/boleto?token=abc&cpf=52998224725",
            "https://loja.exemplo/convite/joao@exemplo.com.br/aceitar",
            "https://loja.exemplo/empresa/11.222.333/0001-81/ficha",
            "https://loja.exemplo/empresa/12.ABC.345/01DE-35/ficha",
            "https://loja.exemplo/sobre",
        ]);
        for name in [
            "cliente", "boleto", "convite", "aceitar", "empresa", "ficha",
        ] {
            assert!(has(&lists.paths, name), "{name}");
        }
        assert_eq!(lists.parameters, ["cpf", "token"]);
        let everything = [lists.paths, lists.parameters].concat().join("\n");
        for data in ["529", "joao", "222", "0001", "abc", "345", "01de"] {
            assert!(!everything.to_lowercase().contains(data), "{data}");
        }
        assert_eq!(lists.lines_with_personal_data, [1, 2, 3, 4]);
    }

    #[test]
    fn identifiers_and_titles_leave() {
        for name in [
            "12345",
            "2024-03-12",
            "pedido-104729",
            "pedido-1047",
            "fatura-202-141",
            "cliente_9921",
            "user1234",
            "ABC1234",
            "placa_ABC1D23",
            "placa-ABC-1D23",
            "ativar-conta-do-kQzRtBvNmLpXsWjHgFdYcUeAoIqTzKxP",
            "um-dois-tres-quatro-cinco-seis",
            "\u{ff15}\u{ff12}\u{ff19}a",
            "joao@intranet",
            "a1b2c3d4",
            "app.3f2a1bc4.js",
            "3f2504e0-4f89-41d3-9a0c-0305e82c3301",
            "como-pagar-o-seu-boleto-em-atraso",
            "kQzRtBvNmLpXsWjHgFdYcUeAoIqTzKxP",
            "kQzRtBvN-mLpXsWjH-gFdYcUeA-oIqTzKxP",
            "dois%20termos",
            "%7B%7Burl%7D%7D",
        ] {
            let lists = lists_from(&[&format!("https://loja.exemplo/{name}")]);
            assert_eq!(lists.paths, Vec::<String>::new(), "{name}");
            assert_eq!(lists.urls, 1, "{name}");
        }
    }

    #[test]
    fn short_names_with_few_digits_stay() {
        for name in [
            "v2",
            "p",
            ".env",
            "relatorio-2024",
            "erro-404",
            "oauth2",
            "nfe4.00",
            "@vite",
            "$metadata",
            "projetos:buscar",
            "um-dois-tres-quatro-cinco",
        ] {
            let lists = lists_from(&[&format!("https://loja.exemplo/{name}")]);
            assert_eq!(lists.paths[0], name);
        }
    }

    #[test]
    fn static_files_leave_and_their_folders_stay() {
        let lists = lists_from(&[
            "https://loja.exemplo/imagens/logo.PNG",
            "https://loja.exemplo/imagens/config.js",
        ]);
        assert!(has(&lists.paths, "imagens"));
        assert!(has(&lists.paths, "config.js"));
        assert!(!lists.paths.iter().any(|name| name.contains("logo")));
    }

    #[test]
    fn a_file_also_gives_its_name_without_the_extension() {
        let lists = lists_from(&["https://loja.exemplo/CadastroCliente.aspx"]);
        assert_eq!(
            lists.paths,
            [
                "CadastroCliente.aspx",
                "cadastrocliente.aspx",
                "CadastroCliente",
                "cadastrocliente",
                "cadastroclientes"
            ]
        );
    }

    #[test]
    fn an_accented_name_is_encoded_and_also_offered_without_accents() {
        let lists = lists_from(&["https://loja.exemplo/relat%C3%B3rio"]);
        assert_eq!(lists.paths, ["relat%C3%B3rio", "relatorio", "relatorios"]);
    }

    #[test]
    fn an_account_without_a_public_domain_leaves_and_is_reported() {
        let lists = lists_from(&[
            "https://loja.exemplo/usuarios/joao@intranet/perfil",
            "https://loja.exemplo/usuarios/joao.souza@cl%C3%ADnica.exemplo/perfil",
            "https://loja.exemplo/entrar?joao@intranet=1",
            "https://loja.exemplo/@vite/client",
        ]);
        let everything = [lists.paths, lists.parameters].concat().join("\n");
        assert!(!everything.contains("joao"), "{everything}");
        assert_eq!(lists.lines_with_personal_data, [1, 2, 3]);
    }

    #[test]
    fn a_surname_is_not_an_extension() {
        let lists = lists_from(&["https://loja.exemplo/joao.souza"]);
        assert_eq!(lists.paths, ["joao.souza"]);
    }

    #[test]
    fn text_around_the_url_does_not_change_the_names() {
        for line in [
            "https://loja.exemplo/admin/painel [200] [Entrar]",
            "https://loja.exemplo/admin/painel,200,Entrar",
            "[INF] https://loja.exemplo/admin/painel",
            "10.0.0.1 - - [10/Oct/2026:13:55:36 -0300] \"GET /admin/painel HTTP/1.1\" 200",
            "admin/painel",
            "//loja.exemplo/admin/painel",
            "https://loja.exemplo/admin/painel(1)",
        ] {
            let lists = lists_from(&[line]);
            assert_eq!(
                lists.paths,
                ["admin", "painel", "admins", "paineis"],
                "{line}"
            );
        }
    }

    #[test]
    fn a_url_inside_a_parameter_keeps_the_page_and_the_parameter() {
        for line in [
            "https://loja.exemplo/entrar?retorno=https://loja.exemplo/conta",
            "loja.exemplo/entrar?retorno=https://loja.exemplo/conta",
            "/entrar?retorno=http://interno.exemplo/a.pdf",
            "entrar?retorno=http://interno.exemplo/a.pdf",
            "10.0.0.1 - - \"GET /entrar?retorno=https://loja.exemplo/ HTTP/1.1\" 200",
        ] {
            let lists = lists_from(&[line]);
            assert_eq!(lists.paths, ["entrar"], "{line}");
            assert_eq!(lists.parameters, ["retorno"], "{line}");
        }
    }

    #[test]
    fn a_url_in_a_table_is_read_and_the_header_is_not() {
        let lists = lists_from(&[
            "FUZZ,url,redirectlocation",
            "admin,https://loja.exemplo/admin,301",
            "</item>",
            "\"https://loja.exemplo/a\",\"200\"",
        ]);
        assert_eq!((lists.urls, lists.lines_without_a_url), (2, 2));
        assert_eq!(lists.paths[..2], ["a", "admin"]);
    }

    #[test]
    fn a_name_stops_at_one_hundred_characters() {
        let word = |length: usize| {
            "zyxw"
                .repeat(length)
                .chars()
                .take(length)
                .collect::<String>()
        };
        let name = |last: usize| format!("{0}-{0}-{0}-{1}", word(24), word(last));
        assert_eq!(name(25).len(), 100);
        let lists = lists_from(&[&format!("https://loja.exemplo/{}", name(25))]);
        assert_eq!(lists.paths[0], name(25));
        let lists = lists_from(&[&format!("https://loja.exemplo/{}", name(26))]);
        assert_eq!(lists.paths, Vec::<String>::new());
    }

    #[test]
    fn a_document_is_reported_wherever_it_is_in_the_url() {
        for url in [
            "https://loja.exemplo/pedidos/2024/52998224725",
            "https://loja.exemplo/filial/3/11.222.333/0001-81",
            "https://loja.exemplo/filial/3/12.ABC.345/01DE-35",
            "https://loja.exemplo/filial/3/12.ABC.345//01DE-35",
            "https://loja.exemplo/filial/3/11.222.333//0001-81",
            "https://loja.exemplo/busca?documento=12abc34501de35",
            "https://loja.exemplo/pedidos/52998224725/7",
            "https://10.0.0.5/52998224725/ver",
            "https://loja.exemplo:8443/52998224725",
            "https://loja.exemplo/busca?documento=529.982.247-25",
            "https://admin:segredo@10.0.0.5/painel",
        ] {
            let lists = lists_from(&[url]);
            assert_eq!(lists.lines_with_personal_data, [1], "{url}");
            assert!(lists.lines_with_token_or_phone.is_empty(), "{url}");
        }
    }

    #[test]
    fn a_password_in_a_parameter_is_reported_and_its_value_goes_nowhere() {
        for query in [
            "senha=Abc123",
            "usuario=maria&password=Abc123",
            "novaSenha=Abc123",
            "senha_atual=Abc123",
            "txtSENHA=Abc123",
            "PASSWORD=Abc123",
            "password2=Abc123",
            "user[senha]=Abc123",
            "user%5Bpwd%5D=Abc123",
            "user=maria&pass=Abc123",
            "passwd==",
            "SMTPPassword=Abc123",
            "DSSenha=Abc123",
            "newpassword=Abc123",
            "novasenha=Abc123",
            "confirmarsenha=Abc123",
            "dbPass=Abc123",
            "a=1#/entrar?senha=Abc123",
            "retorno=/entrar?senha=Abc123",
            "retorno=%2Fentrar%3Fsenha%3DAbc123",
        ] {
            let lists = lists_from(&[&format!("https://loja.exemplo/entrar?{query}")]);
            assert_eq!(lists.lines_with_personal_data, [1], "{query}");
            assert!(lists.lines_with_token_or_phone.is_empty(), "{query}");
            let mut terms = lists.paths.iter().chain(&lists.parameters);
            assert!(!terms.any(|term| term.contains("123")), "{query}");
        }
    }

    #[test]
    fn a_password_without_a_value_or_a_word_that_only_looks_like_one_is_not_reported() {
        for url in [
            "https://loja.exemplo/entrar?senha=",
            "https://loja.exemplo/entrar?senha",
            "https://loja.exemplo/entrar?senha=&ordem=nome",
            "https://loja.exemplo/entrar?senha=#topo",
            "https://loja.exemplo/senha/nova",
            "https://loja.exemplo/busca?texto=senha&ordem=nome",
            "https://loja.exemplo/livros?resenha=curta",
            "https://loja.exemplo/editor?desenhar=sim",
            "https://loja.exemplo/viagem?passagem=ida&passo=2&compass=norte&bypass=1",
        ] {
            assert!(
                lists_from(&[url]).lines_with_personal_data.is_empty(),
                "{url}"
            );
        }
    }

    #[test]
    fn both_halves_of_a_document_split_by_a_slash_leave() {
        let lists = lists_from(&[
            "https://loja.exemplo/empresa/AB.CDE.FGH/0001-95/ficha",
            "https://loja.exemplo/cliente/52998224725/boleto",
        ]);
        let from_the_urls: Vec<&String> = lists
            .paths
            .iter()
            .filter(|name| !name.ends_with('s'))
            .collect();
        assert_eq!(from_the_urls, ["boleto", "cliente", "empresa", "ficha"]);
        assert_eq!(lists.lines_with_personal_data, [1, 2]);
    }

    #[test]
    fn a_name_beside_a_number_stays() {
        let lists = lists_from(&[
            "https://loja.exemplo/produtos/104705",
            "https://loja.exemplo/v5/2998224725/boleto",
        ]);
        for name in ["produtos", "v5", "boleto"] {
            assert!(has(&lists.paths, name), "{name}");
        }
    }

    #[test]
    fn a_word_as_long_as_a_token_keeps_the_name_out() {
        let has_the_name = |length: usize| {
            let name = format!("um-dois-tres-{}", "k".repeat(length));
            let lists = build_target_lists(&format!("https://exemplo.com.br/{name}\n"));
            lists.paths.contains(&name)
        };
        assert!(has_the_name(31));
        assert!(!has_the_name(32));
    }

    #[test]
    fn a_token_or_a_phone_is_reported_apart_from_documents() {
        for url in [
            "https://loja.exemplo/app.js?id=9f86d081884c7d659a2feaa0c55ad015",
            "https://loja.exemplo/contato?telefone=%2811%29+91234-5678",
        ] {
            let lists = lists_from(&[url]);
            assert_eq!(lists.lines_with_token_or_phone, [1], "{url}");
            assert!(lists.lines_with_personal_data.is_empty(), "{url}");
        }
    }

    #[test]
    fn a_line_with_a_token_and_a_password_is_reported_once_as_personal_data() {
        for line in [
            "https://loja.exemplo/abcdefghijklmnopqrstuvwxyzabcdefghij https://loja.exemplo/entrar?senha=Abc123",
            "https://loja.exemplo/entrar?senha=Abc123 https://loja.exemplo/abcdefghijklmnopqrstuvwxyzabcdefghij",
        ] {
            let lists = lists_from(&[line]);
            assert_eq!(lists.lines_with_personal_data, [1], "{line}");
            assert_eq!(
                lists.lines_with_token_or_phone,
                Vec::<usize>::new(),
                "{line}"
            );
        }
    }

    #[test]
    fn the_address_of_the_target_is_not_personal_data() {
        let lists = lists_from(&[
            "https://192.168.1.100/painel",
            "http://192.168.10.25:8080/usuarios",
            "https://loja.exemplo/sobre",
        ]);
        assert_eq!(lists.lines_with_personal_data, Vec::<usize>::new());
        assert_eq!(lists.lines_with_token_or_phone, Vec::<usize>::new());
    }

    #[test]
    fn an_escaped_ampersand_separates_parameters() {
        let lists = lists_from(&["https://loja.exemplo/?a=1&amp;pagina=2&amp;ordem=3"]);
        assert_eq!(lists.parameters, ["a", "ordem", "pagina"]);
    }

    #[test]
    fn a_session_or_a_final_slash_does_not_make_another_page() {
        let lists = lists_from(&[
            "https://loja.exemplo/zebra;jsessionid=A1",
            "https://loja.exemplo/zebra;jsessionid=A2",
            "https://loja.exemplo/zebra/",
            "https://loja.exemplo//zebra",
            "https://loja.exemplo/abelha/a",
            "https://loja.exemplo/abelha/b",
        ]);
        assert_eq!(lists.paths[0], "abelha");
    }

    #[test]
    fn an_old_system_in_latin_1_still_gives_the_name() {
        let lists = lists_from(&["https://loja.exemplo/relat%F3rio.asp"]);
        assert!(has(&lists.paths, "relatorio.asp"));
        assert!(has(&lists.paths, "relatorio"));
    }

    #[test]
    fn a_name_that_folds_to_nothing_adds_no_empty_line() {
        let lists = lists_from(&["https://loja.exemplo/\u{1772}"]);
        assert_eq!(lists.paths, ["%E1%9D%B2"]);
    }

    #[test]
    fn a_session_after_a_semicolon_is_cut() {
        let lists = lists_from(&["https://loja.exemplo/entrar;jsessionid=AB12"]);
        assert_eq!(lists.paths[0], "entrar");
    }

    #[test]
    fn parameters_keep_their_case_and_gain_variations() {
        let lists = lists_from(&["https://loja.exemplo/?id_cliente=1&filtro[nome]=a&$filter=b"]);
        assert_eq!(
            lists.parameters,
            [
                "$filter",
                "filtro[nome]",
                "id_cliente",
                "idCliente",
                "idcliente"
            ]
        );
    }

    #[test]
    fn a_path_without_a_host_is_read_and_junk_is_counted() {
        let lists = lists_from(&[
            "/admin/usuarios",
            "loja.exemplo/painel",
            "",
            "{\"url\":\"https://loja.exemplo/x\"}",
            "isto não é uma URL",
        ]);
        for name in ["admin", "usuarios", "painel"] {
            assert!(has(&lists.paths, name), "{name}");
        }
        assert_eq!((lists.urls, lists.lines_without_a_url), (3, 1));
    }

    proptest::proptest! {
        #[test]
        fn every_path_can_be_appended_to_a_url(text in "(https?://a\\.b/)?\\PC{0,60}") {
            for name in build_target_lists(&text).paths {
                proptest::prop_assert!(name.is_ascii() && !name.is_empty(), "{}", name);
                proptest::prop_assert!(
                    !name.contains(['/', '?', '#', '&', ' ', '\\', '"']),
                    "{}",
                    name
                );
            }
        }

        #[test]
        fn a_number_as_long_as_a_document_never_reaches_a_list(
            number in "[0-9]{11,14}",
            prefix in "[a-z]{0,5}",
        ) {
            let lists = build_target_lists(&format!(
                "https://loja.exemplo/{prefix}{number}/{prefix}-{number}.pdf?{prefix}{number}=1"
            ));
            proptest::prop_assert!(lists.paths.is_empty(), "{:?}", lists.paths);
            proptest::prop_assert!(lists.parameters.is_empty(), "{:?}", lists.parameters);
        }
    }
}
