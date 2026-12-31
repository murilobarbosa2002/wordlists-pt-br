use std::collections::HashSet;
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;
use url::{Position, Url};

use crate::pii::is_only_a_document;
use crate::target::codes_of_ads::is_a_parameter_of_an_ad;
use crate::target::columns_of_a_log::path_in_columns;
use crate::target::credentials::{
    address_before_a_credential, ends_with_a_credential, ends_with_a_user, starts_with_a_domain,
};
use crate::target::grep::{line_found_by_grep, text_after_the_file};
use crate::target::logins::{has_a_login_before_a_host, is_a_placeholder, text_before_a_parameter};
use crate::target::robots::{is_the_field_of_a_rule, path_of_a_rule};
use crate::target::screens_of_tools::{
    addresses_on_the_screen_of_a_tool, with_the_form_of_hydra_as_a_query,
};
use crate::target::secrets::{COLUMN_SEPARATORS, MEDIA_TYPES};
use crate::target::settings::{Setting, holds_a_password, setting_in};
use crate::target::sites::Site;
use crate::target::templates::with_a_site_in_place_of_a_variable;
use crate::target::values::{urls_in_values, whole_values};
use crate::target::{
    LoneWord, SensitiveData, decoded_query, has_a_password, what_a_user_is, what_to_check,
    without_details,
};
use crate::terms::TermKind;
use crate::url_terms::{URL_START, has_scheme, names_in, parse_url};

const PLACEHOLDER_HOST: &str = "host.invalid";
pub const HOST_OF_A_VARIABLE: &str = "variable.invalid";
const CDATA_END: &str = "]]>";
const SLASHES_BEFORE_A_PATH: usize = 2;
const SYMBOLS_IN_A_FIELD: &str = "-_.:[]$%+*!~()";
const FEWEST_FIELDS_IN_A_FORM: usize = 2;
const XML_NAMESPACE_HOSTS: [&str; 2] = ["www.sitemaps.org", "www.w3.org"];
pub const REQUEST_METHODS: [&str; 16] = [
    "COPY",
    "DELETE",
    "GET",
    "HEAD",
    "LOCK",
    "MKCOL",
    "MOVE",
    "OPTIONS",
    "PATCH",
    "POST",
    "PROPFIND",
    "PROPPATCH",
    "PUT",
    "REPORT",
    "TRACE",
    "UNLOCK",
];
const SCHEMES_WITHOUT_A_USER: [&str; 2] = ["redis", "rediss"];
const SCHEMES: [&str; 4] = ["http://", "https://", "ws://", "wss://"];
const ESCAPES: [(&str, &str); 11] = [
    (r"\/", "/"),
    ("\\\"", "\""),
    (r"\n", " "),
    (r"\t", " "),
    (r"\u0026", "&"),
    (r"\u003d", "="),
    (r"\u003e", ">"),
    ("&quot;", "\""),
    ("&#38;", "&"),
    ("&#038;", "&"),
    ("&amp;", "&"),
];
const PUNCTUATION_AFTER_AN_ADDRESS: [char; 7] = ['.', ',', ';', ':', '!', '?', '*'];
const MEDIA_SUBTYPES: &str = r"(?:[\w.-]+\+[a-z]+|(?:x-|vnd\.)[\w.-]+|\*|avif|bmp|calendar|css|csv|event-stream|font-(?:sfnt|woff2?)|form-data|gif|graphql|gzip|html|javascript|jpe?g|json|markdown|mixed|mp[34]|mpeg|msword|octet-stream|og[agv]|otf|pdf|plain|png|quicktime|rtf|tiff|ttf|wasm|wav|web[mp]|woff2?|xml|yaml|zip)";
const SIGNS_AFTER_A_COLUMN: &str = ",;|\"'<>)]}";
const PUNCTUATION_AROUND_A_DOCUMENT: &str = "\"'(),.;[]";

static REQUEST_IN_SINGLE_QUOTES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"'((?:{})\s+(?:/|(?i:{URL_START}))\S*?)'([^\w&%/]|$)",
        REQUEST_METHODS.join("|")
    ))
    .unwrap()
});
static SITES_OF_POSTMAN: LazyLock<[Site; 3]> = LazyLock::new(|| {
    ["getpostman.com", "postman.co", "postman.com"].map(|site| Site::parse(site).unwrap())
});
static ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?i){URL_START}")).unwrap());
static END_OF_A_FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new("=?[&,;|]").unwrap());
static MEDIA_TYPE_IN_A_COLUMN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)[,;|]\s*{MEDIA_TYPES}/{MEDIA_SUBTYPES}")).unwrap());
static WINDOWS_USER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#":([\w.-]*[A-Za-z][\w.-]*)\\{1,2}([\w.-]+):([^\s"])"#).unwrap());

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ending {
    AtTheAddress,
    At(SensitiveData),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FoundUrl {
    pub url: Url,
    pub ending: Ending,
}

pub fn holds_an_address(line: &str) -> bool {
    ADDRESS.is_match(&text_to_read(line))
}

pub fn text_to_read(line: &str) -> String {
    let line = without_escapes(line_found_by_grep(line));
    let line = with_the_form_of_hydra_as_a_query(&line);
    let line = with_a_site_in_place_of_a_variable(&line);
    let line = REQUEST_IN_SINGLE_QUOTES.replace_all(&line, "\"$1\"$2");
    without_media_types(&line)
}

fn without_media_types(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut position = 0;
    for media_type in MEDIA_TYPE_IN_A_COLUMN.find_iter(line) {
        let is_the_whole_column = line[media_type.end()..]
            .chars()
            .next()
            .is_none_or(|next| next.is_whitespace() || SIGNS_AFTER_A_COLUMN.contains(next));
        if is_the_whole_column {
            text.push_str(&line[position..=media_type.start()]);
            position = media_type.end();
        }
    }
    text.push_str(&line[position..]);
    text
}

pub fn find_urls(line: &str, lone_word: LoneWord) -> Vec<FoundUrl> {
    let text_in_the_file = text_after_the_file(line);
    let line = text_to_read(line);
    if is_a_document(&line) {
        return Vec::from_iter(without_a_site("", Ending::At(SensitiveData::Document)));
    }
    let document = is_a_document(text_in_the_file).then_some(SensitiveData::Document);
    let hidden_data = what_a_value_hides(&line).max(document);
    if let Some(form) = form_in(&line) {
        let ending = if has_a_login_before_a_host(&decoded_query(&line)) {
            Ending::At(SensitiveData::Password)
        } else {
            Ending::AtTheAddress
        };
        return Vec::from_iter(without_a_site(&format!("?{form}"), ending));
    }
    let line = match setting_in(&line) {
        Some(Setting { name, value, .. }) if !starts_with_a_scheme(value) => {
            return Vec::from_iter(value_of_a_setting(name, value, lone_word));
        }
        Some(Setting { value, .. }) => value.to_owned(),
        None => line,
    };
    let mut texts = Vec::from_iter(path_in(&line));
    texts.extend(addresses_in(&line));
    if texts.is_empty() {
        texts.extend(only_address(&line, lone_word));
    }
    let mut seen = HashSet::new();
    let mut found: Vec<FoundUrl> = texts
        .into_iter()
        .filter_map(|(text, ending)| parse_address(&text).map(|url| FoundUrl { url, ending }))
        .filter(|found| !is_an_xml_namespace(&found.url) && seen.insert(found.clone()))
        .collect();
    let has_a_login_in_the_url = |found: &FoundUrl| has_a_login_before_a_host(found.url.as_str());
    if has_a_login_before_a_host(&line) && !found.iter().any(has_a_login_in_the_url) {
        found.extend(without_a_site("", Ending::At(SensitiveData::Password)));
    }
    add_the_path_of_a_log(&line, &mut found);
    add_the_path_of_a_robots_rule(&line, &mut found);
    for address in addresses_on_the_screen_of_a_tool(&line) {
        add_an_address(read_address(&address, address_at(&address, 0)), &mut found);
    }
    for url in urls_in_values(&line) {
        let url = without_punctuation(url).to_owned();
        add_an_address((url, Ending::AtTheAddress), &mut found);
    }
    if let Some(data) = hidden_data {
        found.extend(without_a_site("", Ending::At(data)));
    }
    let mut seen = HashSet::new();
    found.retain(|found| seen.insert(found.clone()));
    found
}

fn is_a_document(line: &str) -> bool {
    is_only_a_document(line.trim_matches(|character: char| {
        character.is_whitespace() || PUNCTUATION_AROUND_A_DOCUMENT.contains(character)
    }))
}

fn what_a_value_hides(line: &str) -> Option<SensitiveData> {
    let hidden_data = whole_values(line).filter_map(|value| {
        let has_a_named_password = value.until_the_quote.len() < value.text.len()
            && read_a_value(value.text)
                .0
                .is_some_and(|url| has_a_password(&url[Position::BeforePath..]));
        if has_a_named_password {
            return Some(SensitiveData::Password);
        }
        match read_a_value(value.until_the_quote) {
            (Some(url), ending) => what_to_check(&FoundUrl { url, ending }),
            (None, Ending::At(data)) => Some(data),
            (None, Ending::AtTheAddress) => None,
        }
    });
    hidden_data
        .filter(|data| data.is_a_secret_or_personal())
        .max()
}

fn read_a_value(value: &str) -> (Option<Url>, Ending) {
    let value = value.replace("=\"", "=");
    let value = address_at(&value, 0);
    let (address, query) = value.split_at(value.find('?').unwrap_or(value.len()));
    let fields_as_a_path = END_OF_A_FIELD.replace_all(address, "/") + query;
    let address = text_before_a_parameter(address);
    let ending = read_address(address, address).1;
    (parse_address(&fields_as_a_path), ending)
}

fn add_the_path_of_a_robots_rule(line: &str, found: &mut Vec<FoundUrl>) {
    let Some(path) = path_of_a_rule(line) else {
        return;
    };
    let mut was_read = false;
    for FoundUrl { url, .. } in found.iter_mut() {
        if url.host_str().is_some_and(is_the_field_of_a_rule) {
            was_read = url.set_host(Some(PLACEHOLDER_HOST)).is_ok();
        }
    }
    if !was_read {
        add_an_address(read_address(path, address_at(path, 0)), found);
    }
}

fn add_the_path_of_a_log(line: &str, found: &mut Vec<FoundUrl>) {
    let Some(path) = path_in_columns(line) else {
        return;
    };
    let mut known_names = HashSet::new();
    for FoundUrl { url, .. } in found.iter_mut() {
        let is_glued_to_other_columns = url
            .host_str()
            .is_some_and(|host| host.contains(COLUMN_SEPARATORS));
        let has_no_site = if is_glued_to_other_columns {
            url.set_host(Some(PLACEHOLDER_HOST)).is_ok()
        } else {
            has_no_site(url)
        };
        if has_no_site {
            known_names.extend(names_without_details(url));
        }
    }
    let mut of_the_log = Vec::new();
    add_an_address(read_address(&path, address_at(&path, 0)), &mut of_the_log);
    of_the_log.retain(|FoundUrl { url, .. }| {
        names_without_details(url).any(|name| !known_names.contains(&name))
    });
    found.append(&mut of_the_log);
}

fn names_without_details(url: &Url) -> impl Iterator<Item = (TermKind, String)> {
    names_in(url)
        .into_iter()
        .map(|(kind, name)| (kind, without_details(&name).to_owned()))
}

fn add_an_address((text, ending): (String, Ending), found: &mut Vec<FoundUrl>) {
    let new = parse_address(&text)
        .map(|url| FoundUrl { url, ending })
        .filter(|new| !is_an_xml_namespace(&new.url));
    found.extend(new);
}

fn value_of_a_setting(name: &str, value: &str, lone_word: LoneWord) -> Option<FoundUrl> {
    let has_an_address =
        value.starts_with('/') || (value.contains(['/', ':']) && starts_with_a_domain(value));
    if holds_a_password(name, value)
        || address_before_a_credential(value, None).is_some()
        || has_a_password_before_the_host(value)
    {
        without_a_site("", Ending::At(SensitiveData::Password))
    } else if has_an_address && lone_word == LoneWord::IsAPath {
        parse_address(value).map(|url| FoundUrl {
            url,
            ending: Ending::AtTheAddress,
        })
    } else if is_a_parameter_of_an_ad(name) {
        without_a_site(&format!("#{name}={value}"), Ending::AtTheAddress)
    } else {
        without_a_site(&format!("#{value}"), Ending::AtTheAddress)
    }
}

fn has_a_password_before_the_host(value: &str) -> bool {
    let Some(url) = parse_address(value).filter(|_| has_scheme(value)) else {
        return false;
    };
    let user_is_the_password = SCHEMES_WITHOUT_A_USER.contains(&url.scheme());
    let password = match url.password() {
        Some(password) => password,
        None if user_is_the_password => url.username(),
        None => {
            return what_a_user_is(url.username(), &url) == Some(SensitiveData::Password);
        }
    };
    !password.is_empty() && !is_a_placeholder(&percent_decode_str(password).decode_utf8_lossy())
}

fn without_a_site(text: &str, ending: Ending) -> Option<FoundUrl> {
    parse_url(&format!("{PLACEHOLDER_HOST}/{text}")).map(|url| FoundUrl { url, ending })
}

pub fn has_no_site(url: &Url) -> bool {
    starts_with_the_path(url) || url.host_str() == Some(HOST_OF_A_VARIABLE)
}

pub fn starts_with_the_path(url: &Url) -> bool {
    url.host_str() == Some(PLACEHOLDER_HOST)
}

pub fn without_escapes(line: &str) -> String {
    let line = WINDOWS_USER.replace_all(line, ":${1}_${2}:${3}");
    ESCAPES
        .iter()
        .fold(line.into_owned(), |text, (escaped, plain)| {
            text.replace(escaped, plain)
        })
}

fn is_an_xml_namespace(url: &Url) -> bool {
    url.host_str()
        .is_some_and(|host| XML_NAMESPACE_HOSTS.contains(&host))
}

pub fn is_of_postman(url: &Url) -> bool {
    SITES_OF_POSTMAN.iter().any(|site| site.contains(url))
}

fn form_in(line: &str) -> Option<&str> {
    let text = line.trim().split(CDATA_END).next()?;
    let (first, others) = text.split_once('&')?;
    let (first_field, first_value) = first.split_once('=').unwrap_or((first, ""));
    let fields = text
        .split('&')
        .filter_map(|piece| piece.split_once('='))
        .filter(|(field, value)| is_a_field(field) && !value.starts_with('='))
        .count();
    let is_a_form = fields >= FEWEST_FIELDS_IN_A_FORM
        && is_a_field(first_field)
        && belongs_to_a_group(first_field, others)
        && !is_quoted_or_an_address(first_value)
        && !text.contains(char::is_whitespace);
    is_a_form.then_some(text)
}

fn belongs_to_a_group(field: &str, others: &str) -> bool {
    field.split_once(':').is_none_or(|(group, _)| {
        others
            .split('&')
            .filter_map(|piece| piece.split_once(':'))
            .any(|(other_group, _)| other_group == group)
    })
}

fn is_quoted_or_an_address(value: &str) -> bool {
    let is_an_address = value
        .split_once('?')
        .is_some_and(|(path, query)| path.contains('/') && query.contains('='));
    is_an_address || value.starts_with(['"', '\'']) || value.ends_with(['"', '\''])
}

fn is_a_field(text: &str) -> bool {
    text.chars()
        .all(|character| character.is_alphanumeric() || SYMBOLS_IN_A_FIELD.contains(character))
}

fn path_in(line: &str) -> Option<(String, Ending)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [first, .., last] = words[..] else {
        return None;
    };
    let path = if first.starts_with('/') {
        first
    } else if let Some(pair) = words
        .windows(2)
        .find(|pair| ends_with_a_method(pair[0]) && pair[1].starts_with('/'))
    {
        pair[1]
    } else if last.starts_with('/') && !words.iter().any(|word| is_a_word_of_text(word)) {
        last
    } else {
        return None;
    };
    (!is_glued_to_an_address(path)).then(|| read_address(path, address_at(path, 0)))
}

fn is_glued_to_an_address(word: &str) -> bool {
    ADDRESS.find(word).is_some_and(|scheme| {
        word[..scheme.start()]
            .strip_suffix(':')
            .is_some_and(|before| !before.contains('?'))
    })
}

fn ends_with_a_method(word: &str) -> bool {
    word.rsplit(|character: char| !character.is_ascii_alphabetic())
        .next()
        .is_some_and(|ending| REQUEST_METHODS.contains(&ending))
}

fn is_a_word_of_text(word: &str) -> bool {
    word.chars().all(char::is_alphabetic) && word.chars().any(char::is_lowercase)
}

fn addresses_in(line: &str) -> Vec<(String, Ending)> {
    let mut addresses = Vec::new();
    let mut position = 0;
    while let Some(scheme) = ADDRESS.find_at(line, position) {
        let address = address_at(line, scheme.start());
        let before = &line[position..scheme.start()];
        position = scheme.start() + address.len();
        if let Some(prefix) = before.strip_suffix(':') {
            if !last_word_has_a_query(prefix) {
                let address = address.trim_end_matches('\'');
                addresses.push(read_after_a_colon(prefix, &line[scheme.start()..], address));
            }
        } else if can_start_an_address(&line[..scheme.start()]) {
            addresses.push(read_address(&line[scheme.start()..], address));
        }
    }
    addresses
}

fn last_word_has_a_query(text: &str) -> bool {
    text.split_whitespace()
        .next_back()
        .is_some_and(|word| word.contains('?'))
}

fn read_after_a_colon(prefix: &str, line: &str, address: &str) -> (String, Ending) {
    let (text, ending) = read_address(line, address);
    let secret_start = text.rfind(':').filter(|colon| {
        text[..*colon].matches('/').count() > SLASHES_BEFORE_A_PATH && !text[*colon..].contains('/')
    });
    match secret_start {
        Some(colon) if ends_with_a_user(prefix) => (
            text[..colon].to_owned(),
            Ending::At(SensitiveData::Password),
        ),
        _ if ends_with_a_credential(prefix) => (text, Ending::At(SensitiveData::Password)),
        _ => (text, ending),
    }
}

fn read_address(line: &str, address: &str) -> (String, Ending) {
    let next = line[address.len()..].chars().next();
    match address_before_a_credential(address, next) {
        Some(before) => (before, Ending::At(SensitiveData::Password)),
        None => (
            without_punctuation(address).to_owned(),
            Ending::AtTheAddress,
        ),
    }
}

fn can_start_an_address(before: &str) -> bool {
    before
        .chars()
        .next_back()
        .is_none_or(|character| match character {
            '"' | '\'' | '`' | '(' | '[' | '{' | '<' | '>' | '|' | '*' | ',' | ';' | '\u{201c}'
            | '\u{2018}' => true,
            '=' => ends_with_an_attribute(&before[..before.len() - 1]),
            _ => character.is_whitespace(),
        })
}

fn ends_with_an_attribute(text: &str) -> bool {
    let before_the_name =
        text.trim_end_matches(|character: char| character.is_alphanumeric() || character == '_');
    before_the_name.len() < text.len()
        && before_the_name
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace)
}

fn address_at(line: &str, start: usize) -> &str {
    let opening = line[..start].chars().next_back();
    let rest = &line[start..];
    let mut open_pairs = Vec::new();
    for (position, character) in rest.char_indices() {
        let is_the_end = match character {
            '(' | '[' | '{' => {
                open_pairs.push(character);
                false
            }
            ')' | ']' | '}' => open_pairs.pop().and_then(closing_of) != Some(character),
            '"' => open_pairs.is_empty(),
            '\\' | '`' | '<' | '>' => true,
            ',' | ';' | '|' if open_pairs.is_empty() => {
                opening == Some(character) || starts_with_a_scheme(&rest[position + 1..])
            }
            _ if character.is_whitespace() => true,
            _ => open_pairs.is_empty() && opening.and_then(closing_of) == Some(character),
        };
        if is_the_end {
            return &rest[..position];
        }
    }
    rest
}

fn closing_of(opening: char) -> Option<char> {
    match opening {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '\'' | '*' => Some(opening),
        '\u{201c}' => Some('\u{201d}'),
        '\u{2018}' => Some('\u{2019}'),
        _ => None,
    }
}

pub fn starts_with_a_scheme(text: &str) -> bool {
    SCHEMES.iter().any(|scheme| {
        text.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    })
}

fn without_punctuation(address: &str) -> &str {
    address.trim_end_matches(PUNCTUATION_AFTER_AN_ADDRESS)
}

fn only_address(line: &str, lone_word: LoneWord) -> Option<(String, Ending)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let word = match words[..] {
        [only_word] if is_a_path(only_word, lone_word) => only_word,
        _ => words.into_iter().find(|word| word.contains("://"))?,
    };
    Some(match address_before_a_credential(word, None) {
        Some(before) => (before, Ending::At(SensitiveData::Password)),
        None => (word.to_owned(), Ending::AtTheAddress),
    })
}

fn is_a_path(word: &str, lone_word: LoneWord) -> bool {
    word.contains(char::is_alphanumeric)
        && match lone_word {
            LoneWord::IsAPath => true,
            LoneWord::IsIgnored => {
                word.starts_with('/')
                    || (word.contains(['?', '&']) && word.contains('='))
                    || (starts_with_a_domain(word)
                        && address_before_a_credential(word, None).is_some())
            }
        }
}

pub fn parse_address(text: &str) -> Option<Url> {
    let text = with_a_semicolon_after_the_address(text);
    let first_part = text.split(['/', '?']).next().unwrap_or_default();
    if first_part.contains(['<', ',', '"']) {
        return None;
    }
    if has_scheme(&text) || text.starts_with("//") || first_part.contains(['.', ':']) {
        parse_url(&text)
    } else {
        parse_url(&format!(
            "{PLACEHOLDER_HOST}/{}",
            text.trim_start_matches('/')
        ))
    }
}

fn with_a_semicolon_after_the_address(text: &str) -> String {
    match text.split_once('|') {
        Some((address, columns)) if ends_with_a_name(address) => format!("{address};{columns}"),
        Some(_) | None => text.to_owned(),
    }
}

fn ends_with_a_name(address: &str) -> bool {
    let path = match address.split_once("//") {
        Some((scheme, after_it)) if scheme.is_empty() || scheme.ends_with(':') => {
            after_it.split_once('/').map(|(_, path)| path)
        }
        Some(_) | None => address.strip_prefix('/'),
    };
    path.is_some_and(|path| !path.contains(['?', ':'])) && !address.contains([';', ','])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addresses(line: &str) -> Vec<String> {
        addresses_with(line, LoneWord::IsAPath)
    }

    fn addresses_with(line: &str, lone_word: LoneWord) -> Vec<String> {
        find_urls(line, lone_word)
            .into_iter()
            .map(|found| String::from(found.url))
            .collect()
    }

    #[test]
    fn the_path_of_a_log_in_columns_is_read_in_a_file_and_in_a_folder() {
        for (line, expected) in [
            (
                "10.0.0.5|GET|/painel|200|https://outro.exemplo/painel",
                vec!["https://outro.exemplo/painel", "http://host.invalid/painel"],
            ),
            (
                "https://loja.exemplo,GET,/painel,200",
                vec!["https://host.invalid/painel,200"],
            ),
            (
                "https://loja.exemplo;GET;/painel;200",
                vec!["https://host.invalid/painel;200"],
            ),
            (
                "10.0.0.5|GET|/painel|200",
                vec!["http://host.invalid/painel"],
            ),
            (
                "10.0.0.5,GET,/painel,200",
                vec!["http://host.invalid/painel"],
            ),
            (
                "10:20:30;GET;/painel;200",
                vec!["http://host.invalid/painel"],
            ),
            (
                r#""10.0.0.5";"GET";"/painel";"200""#,
                vec!["http://host.invalid/painel"],
            ),
            (
                "10.0.0.5|GET|/painel|?a=1|200",
                vec!["http://host.invalid/painel?a=1"],
            ),
            (
                "10.0.0.5|GET /painel HTTP/1.1|200",
                vec!["http://host.invalid/painel"],
            ),
            (
                "GET /a,b/painel HTTP/1.1",
                vec!["http://host.invalid/a,b/painel"],
            ),
            (
                "10.0.0.5 | GET | /painel | 302 | /entrar",
                vec!["http://host.invalid/entrar", "http://host.invalid/painel"],
            ),
            (
                "10.0.0.5|GET|/painel|200|https://loja.exemplo/conta",
                vec!["https://loja.exemplo/conta", "http://host.invalid/painel"],
            ),
            (
                "10:20:30;POST;/entrar;maria;/Abc123;401",
                vec!["http://host.invalid/entrar"],
            ),
            ("10.0.0.5|maria|/Abc123|/entrar", vec![]),
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                assert_eq!(addresses_with(line, lone_word), expected, "{line}");
            }
        }
    }

    #[test]
    fn a_log_in_columns_keeps_what_was_already_read() {
        for (line, expected) in [
            (
                "10.0.0.5;GET;/painel;200",
                vec!["http://host.invalid/painel;200"],
            ),
            (
                "10.0.0.5;GET;/painel;?a=1;200",
                vec!["http://host.invalid/painel;?a=1;200"],
            ),
            (
                "10.0.0.5;GET;//painel/entrar;200",
                vec!["http://host.invalid//painel/entrar;200"],
            ),
            (
                "10.0.0.5;ana@loja.exemplo;GET;/painel;200",
                vec!["http://10.0.0.5%3Bana@host.invalid/painel;200"],
            ),
            (
                "/painel;GET;302;/entrar",
                vec!["http://host.invalid/painel;GET;302;/entrar"],
            ),
            (
                "/painel;GET;/entrar;200;\"x\"",
                vec!["http://host.invalid/painel;GET;/entrar;200;%22x%22"],
            ),
            (
                "/painel|GET|/entrar|200",
                vec![
                    "http://host.invalid/painel;GET|/entrar|200",
                    "http://host.invalid/entrar",
                ],
            ),
            (
                "maria|GET|/painel|302|/entrar",
                vec![
                    "http://host.invalid/maria|GET|/painel|302|/entrar",
                    "http://host.invalid/painel",
                ],
            ),
        ] {
            assert_eq!(addresses(line), expected, "{line}");
        }
    }

    #[test]
    fn a_pipe_ends_the_address_as_a_semicolon_does() {
        for (line, expected) in [
            (
                "https://ana@loja.exemplo/painel|200",
                "https://ana@loja.exemplo/painel;200",
            ),
            ("/painel|200", "http://host.invalid/painel;200"),
            ("/a//painel|200", "http://host.invalid/a//painel;200"),
            ("/painel|/conta", "http://host.invalid/painel;/conta"),
            (
                "https://loja.exemplo/painel|200",
                "https://loja.exemplo/painel;200",
            ),
            (
                "https://loja.exemplo:8443/painel|200",
                "https://loja.exemplo:8443/painel;200",
            ),
            ("http://10.0.0.5/painel|200", "http://10.0.0.5/painel;200"),
            ("http://intranet/painel|200", "http://intranet/painel;200"),
            (
                "http://[::1]:8443/painel|200",
                "http://[::1]:8443/painel;200",
            ),
            ("ftp://10.0.0.5/painel|200", "ftp://10.0.0.5/painel;200"),
            (
                "//loja.exemplo/painel|200",
                "http://loja.exemplo/painel;200",
            ),
        ] {
            assert_eq!(addresses(line), [expected], "{line}");
        }
    }

    #[test]
    fn a_pipe_that_can_be_in_a_password_or_in_a_query_stays() {
        for (line, expected) in [
            (
                "https://loja.exemplo;maria/Ab1|c",
                vec!["https://loja.exemplo;maria/Ab1|c"],
            ),
            ("/a;maria/Ab1|c", vec!["http://host.invalid/a;maria/Ab1|c"]),
            ("/a,maria/Ab1|c", vec!["http://host.invalid/a,maria/Ab1|c"]),
            ("https://ana:Ab/c1|x", vec![]),
            (
                "maria/Abc123|200",
                vec!["http://host.invalid/maria/Abc123|200"],
            ),
            (
                "/entrar:Abc|200",
                vec!["http://host.invalid/entrar:Abc|200"],
            ),
            (
                "/painel?a=1|200",
                vec!["http://host.invalid/painel?a=1|200"],
            ),
            (
                "maria|/Abc1|200",
                vec!["http://host.invalid/maria|/Abc1|200"],
            ),
            ("https://loja.exemplo|maria/Abc123", vec![]),
            ("//loja.exemplo|maria/Abc123", vec![]),
        ] {
            assert_eq!(addresses(line), expected, "{line}");
        }
    }

    #[test]
    fn a_url_is_found_anywhere_in_the_line() {
        for line in [
            "https://loja.exemplo/admin/painel",
            "https://loja.exemplo/admin/painel [200] [Entrar]",
            "[INF] https://loja.exemplo/admin/painel",
            "GET,https://loja.exemplo/admin/painel",
            "GET;https://loja.exemplo/admin/painel;200",
            "\"https://loja.exemplo/admin/painel\",\"200\"",
            "admin\thttps://loja.exemplo/admin/painel\t301",
            "| https://loja.exemplo/admin/painel | 200 |",
            "|https://loja.exemplo/admin/painel|200|",
            "<loc>https://loja.exemplo/admin/painel</loc>",
            "<https://loja.exemplo/admin/painel>",
            "<a href='https://loja.exemplo/admin/painel'>Entrar</a>",
            "<a href=https://loja.exemplo/admin/painel>Entrar</a>",
            "url=https://loja.exemplo/admin/painel status=200",
            "<url><![CDATA[https://loja.exemplo/admin/painel]]></url>",
            "[https://loja.exemplo/admin/painel]",
            "{https://loja.exemplo/admin/painel}",
            "\u{201c}https://loja.exemplo/admin/painel\u{201d}",
            "\u{2018}https://loja.exemplo/admin/painel\u{2019}",
            "- [painel](https://loja.exemplo/admin/painel), sem login.",
            "Veja https://loja.exemplo/admin/painel.",
            "Existe https://loja.exemplo/admin/painel?",
            "Achei https://loja.exemplo/admin/painel!",
            "Em https://loja.exemplo/admin/painel: 200",
            "O painel (em https://loja.exemplo/admin/painel) abre.",
            "**https://loja.exemplo/admin/painel**",
            "`https://loja.exemplo/admin/painel`",
            r#"{"url":"https:\/\/loja.exemplo\/admin\/painel"}"#,
            r#"{"texto":"Veja https://loja.exemplo/admin/painel"}"#,
            r#"{"body":"<a href=\"https://loja.exemplo/admin/painel\">Entrar</a>"}"#,
            r#"{"body":"a\r\nhttps://loja.exemplo/admin/painel\r\nb"}"#,
            r#"{"body":"a\thttps://loja.exemplo/admin/painel\tb"}"#,
            r#"{"body":"\u003ca href=x\u003ehttps://loja.exemplo/admin/painel\u003c/a\u003e"}"#,
            "&quot;https://loja.exemplo/admin/painel&quot;",
        ] {
            assert_eq!(
                addresses(line),
                ["https://loja.exemplo/admin/painel"],
                "{line}"
            );
        }
    }

    #[test]
    fn a_url_is_found_after_any_name_and_an_equal_sign() {
        for line in [
            "level=info http.url=https://loja.exemplo/admin/painel status=200",
            "level=info request-url=https://loja.exemplo/admin/painel status=200",
            "curl --url=https://loja.exemplo/admin/painel -s",
            "java -Dhttp.base-url=https://loja.exemplo/admin/painel -jar app.jar",
            "<a data-href=https://loja.exemplo/admin/painel>Entrar</a>",
            "<use xlink:href=https://loja.exemplo/admin/painel></use>",
            "<meta http-equiv=\"refresh\" content=\"0;url=https://loja.exemplo/admin/painel\">",
            "<meta http-equiv='refresh' content='0;url=https://loja.exemplo/admin/painel'>",
            "<meta content='0;url=https://loja.exemplo/admin/painel'/>",
            "curl --data \"volta=https://loja.exemplo/admin/painel\" -s",
            "curl --data 'volta=https://loja.exemplo/admin/painel' -s",
            "curl --data 'volta=https://loja.exemplo/admin/painel',b",
            "{\"msg\":\"url=https://loja.exemplo/admin/painel\"}",
            "10:00 nivel=info,url=https://loja.exemplo/admin/painel,status=200",
            "info;url=https://loja.exemplo/admin/painel;200",
            "info;http.url=https://loja.exemplo/admin/painel;200",
            "{\"a\":\"/x?b=1\",\"msg\":\"url=https://loja.exemplo/admin/painel\"}",
            "curl --data \"a=1&volta=https://loja.exemplo/admin/painel&b=2\"",
            "curl --data \"a=1&volta=https://loja.exemplo/admin/painel|b\"",
            "info|url=https://loja.exemplo/admin/painel|200",
            "[url=https://loja.exemplo/admin/painel]Entrar[/url]",
            "Entrar (url=https://loja.exemplo/admin/painel)",
            "INFO:url=https://loja.exemplo/admin/painel",
            "x #http.url=https://loja.exemplo/admin/painel",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let mut found = addresses_with(line, lone_word);
                found.retain(|address| address.starts_with("http"));
                assert_eq!(found, ["https://loja.exemplo/admin/painel"], "{line}");
            }
        }
    }

    #[test]
    fn a_robots_rule_gives_its_path() {
        for line in [
            "Disallow: /admin/painel",
            "Disallow:/admin/painel",
            "disallow :/admin/painel",
            "  Allow:\t/admin/painel  ",
            "Allow:/admin/painel",
            "Disallow: /admin/painel # privado",
            "Disallow: */admin/painel",
            "Disallow:/admin/painel* # tudo o que vem depois",
            "robots.txt:3:Disallow:/admin/painel",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                assert_eq!(
                    addresses_with(line, lone_word),
                    ["http://host.invalid/admin/painel"],
                    "{line}"
                );
            }
        }
        for line in [
            "Disallow:",
            "Disallow: # nada",
            "Disallow: painel",
            "Disallow: *.php",
        ] {
            assert_eq!(
                addresses_with(line, LoneWord::IsIgnored),
                Vec::<String>::new(),
                "{line}"
            );
        }
        assert_eq!(
            addresses("Disallow: /conta # veja https://loja.exemplo/ajuda"),
            ["https://loja.exemplo/ajuda", "http://host.invalid/conta"]
        );
    }

    #[test]
    fn a_line_can_have_more_than_one_url() {
        for line in [
            "https://loja.exemplo/a https://loja.exemplo/b",
            "https://loja.exemplo/a,https://loja.exemplo/b",
            "https://loja.exemplo/a;https://loja.exemplo/b",
            "https://loja.exemplo/a|https://loja.exemplo/b",
            r#"["https://loja.exemplo/a","https://loja.exemplo/b"]"#,
            "https://loja.exemplo/a, https://loja.exemplo/b e https://loja.exemplo/a",
        ] {
            assert_eq!(
                addresses(line),
                ["https://loja.exemplo/a", "https://loja.exemplo/b"],
                "{line}"
            );
        }
    }

    #[test]
    fn a_json_line_gives_the_url_with_every_parameter() {
        for line in [
            r#"{"port":"443","url":"https://loja.exemplo/pedidos?pagina=1&ordem=nome","input":"loja.exemplo","path":"/pedidos","status_code":200}"#,
            r#"{"request":{"method":"GET","endpoint":"https://loja.exemplo/pedidos?pagina=1\u0026ordem=nome","tag":"a"}}"#,
            r#"{"url":"https://loja.exemplo/pedidos?pagina\u003d1\u0026ordem\u003dnome"}"#,
            "<a href=\"https://loja.exemplo/pedidos?pagina=1&amp;ordem=nome\">",
            "<a href=\"https://loja.exemplo/pedidos?pagina=1&#38;ordem=nome\">",
            "<a href=\"https://loja.exemplo/pedidos?pagina=1&#038;ordem=nome\">",
        ] {
            assert_eq!(
                addresses(line),
                ["https://loja.exemplo/pedidos?pagina=1&ordem=nome"],
                "{line}"
            );
        }
    }

    #[test]
    fn a_pair_inside_the_url_does_not_end_it() {
        for (line, expected) in [
            (
                "<url><![CDATA[https://loja.exemplo/busca?filtro[nome]=a&senha=Abc123]]></url>",
                "https://loja.exemplo/busca?filtro[nome]=a&senha=Abc123",
            ),
            (
                "[painel](https://loja.exemplo/Clientes(1)/Pedidos?senha=Abc123)",
                "https://loja.exemplo/Clientes(1)/Pedidos?senha=Abc123",
            ),
            (
                "Veja https://loja.exemplo/painel(1).",
                "https://loja.exemplo/painel(1)",
            ),
            (
                "(https://loja.exemplo/modelo/{id}/itens)",
                "https://loja.exemplo/modelo/%7Bid%7D/itens",
            ),
            ("[http://[::1]:8080/admin]", "http://[::1]:8080/admin"),
            (
                "https://loja.exemplo/a?u=[https://outro.exemplo/y]&senha=Abc123",
                "https://loja.exemplo/a?u=[https://outro.exemplo/y]&senha=Abc123",
            ),
            (
                "https://loja.exemplo/a?u=[https://outro.exemplo/y,https://outro.exemplo/z]&senha=Abc123",
                "https://loja.exemplo/a?u=[https://outro.exemplo/y,https://outro.exemplo/z]&senha=Abc123",
            ),
            (
                "https://loja.exemplo/a?f={\"url\":\"https://outro.exemplo/y\"}&senha=Abc123",
                "https://loja.exemplo/a?f={%22url%22:%22https://outro.exemplo/y%22}&senha=Abc123",
            ),
            (
                "https://loja.exemplo/busca?q=copo's&ordem=1",
                "https://loja.exemplo/busca?q=copo%27s&ordem=1",
            ),
            ("WSS://loja.exemplo/chat", "wss://loja.exemplo/chat"),
        ] {
            assert_eq!(addresses(line), [expected], "{line}");
        }
    }

    #[test]
    fn the_next_columns_of_a_table_are_not_part_of_the_url() {
        for (line, expected) in [
            (
                "admin,https://loja.exemplo/admin,,1,200,1234,text/html; charset=utf-8,12ms",
                "https://loja.exemplo/admin",
            ),
            (
                "https://loja.exemplo/admin,200,1234,text/event-stream",
                "https://loja.exemplo/admin,200,1234",
            ),
            (
                "admin,https://ana:segredo@loja.exemplo:8443,200,/interno/x",
                "https://ana:segredo@loja.exemplo:8443/",
            ),
        ] {
            assert_eq!(addresses(line), [expected], "{line}");
        }
    }

    #[test]
    fn a_url_inside_another_address_is_not_a_second_url() {
        for line in [
            "https://loja.exemplo/entrar?retorno=https://outro.exemplo/conta",
            "https://loja.exemplo/entrar?retorno=https://outro.exemplo/conta [200]",
            "https://web.exemplo/2020/https://outro.exemplo/conta",
            "loja.exemplo/entrar?retorno=https://outro.exemplo/conta",
            "loja.exemplo/entrar?retorno=https://outro.exemplo/conta [200]",
            "GET /entrar?retorno=https://outro.exemplo/conta HTTP/1.1",
            "loja.exemplo/entrar?retorno:https://outro.exemplo/conta",
            "https://web.exemplo/2020/x:https://outro.exemplo/conta",
            "/entrar?x=1&retorno-url=https://outro.exemplo/conta [200]",
            "/entrar?x=1;url=https://outro.exemplo/conta [200]",
            "<a href=\"/entrar?x=1&amp;url=https://outro.exemplo/conta\"> https://loja.exemplo/a",
            "\"Robo/1.0 (+https://outro.exemplo/robo)\" https://loja.exemplo/entrar",
        ] {
            let found = find_urls(line, LoneWord::IsAPath);
            assert_eq!(found.len(), 1, "{line}");
            assert_ne!(found[0].url.host_str(), Some("outro.exemplo"), "{line}");
        }
    }

    #[test]
    fn a_log_line_gives_the_path_and_the_page_it_came_from() {
        let log = "10.0.0.1 - - [27/Dec/2026:13:55:36 -0300] \"GET /admin/painel HTTP/1.1\" 200 512 \"https://loja.exemplo/entrar\" \"Navegador\"";
        assert_eq!(
            addresses(log),
            [
                "http://host.invalid/admin/painel",
                "https://loja.exemplo/entrar"
            ]
        );
    }

    #[test]
    fn a_path_is_read_alone_or_in_a_column() {
        for line in [
            "/admin/painel",
            "admin/painel",
            "/admin/painel        (Status: 200) [Size: 10]",
            "/admin/painel: 200",
            "POST /admin/painel",
            "PROPFIND /admin/painel HTTP/1.1",
            "request='GET /admin/painel HTTP/1.1' status=200",
            r#"{"request":"GET /admin/painel HTTP/1.1","status":200}"#,
            "\"GET /admin/painel\"",
            "Disallow: /admin/painel",
            "[13:55:36] 200 -    1KB - /admin/painel",
            "     15 /admin/painel",
            "Location: /admin/painel",
        ] {
            assert_eq!(
                addresses(line),
                ["http://host.invalid/admin/painel"],
                "{line}"
            );
        }
    }

    #[test]
    fn a_word_alone_is_ignored_when_it_can_come_from_any_list() {
        for line in [
            "painel",
            "admin/painel",
            "loja.exemplo",
            "maria.silva",
            "Abc?123",
            "Abc&123",
            "Zm9v/YmFyYg==",
        ] {
            assert_eq!(addresses(line).len(), 1, "{line}");
            assert_eq!(
                addresses_with(line, LoneWord::IsIgnored),
                Vec::<String>::new(),
                "{line}"
            );
        }
        for line in [
            "/admin/painel",
            "GET /admin/painel",
            "https://loja.exemplo/admin/painel",
            "xhttps://loja.exemplo/admin/painel",
            "loja.exemplo/entrar?senha=Abc123",
            "usuario=ana&senha=Abc123",
        ] {
            assert_eq!(
                addresses_with(line, LoneWord::IsIgnored),
                addresses(line),
                "{line}"
            );
            assert_eq!(addresses(line).len(), 1, "{line}");
        }
    }

    #[test]
    fn a_redirect_gives_the_path_and_the_destination() {
        assert_eq!(
            addresses("/conta (Status: 302) [Size: 0] [--> https://loja.exemplo/entrar]"),
            ["http://host.invalid/conta", "https://loja.exemplo/entrar"]
        );
    }

    #[test]
    fn a_line_without_an_address_gives_nothing() {
        for line in [
            "A rota /admin/painel pede login.",
            "Veja /admin/painel",
            "- [ ] conferir o /api/usuarios amanhã",
            "| GET | 200 | sem acesso |",
            "FUZZ,url,redirectlocation",
            "</item>",
            "{",
            "],",
            r#"{"path":"/admin/painel","status_code":200}"#,
            "https://",
            "<svg xmlns-x=http://www.w3.org/2000/svg>",
            "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">",
        ] {
            assert_eq!(addresses(line), Vec::<String>::new(), "{line}");
        }
    }
}
