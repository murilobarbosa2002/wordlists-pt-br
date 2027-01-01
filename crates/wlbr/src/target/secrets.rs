use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::pii::is_only_a_document;
use crate::target::cracked_hashes::cracked_hashes_in;
use crate::target::credentials::{
    NEVER_IN_A_USER, PARAMETER_OF_A_PATH, last_word_outside_quotes, length_of_a_user,
    starts_with_a_domain,
};
use crate::target::field_values::{
    Place, QUOTES, is_glued_to_a_request, place_after, value_of_a_field,
};
use crate::target::leading_users::{passwords_of_leading_users, starts_with_a_lowercase_word};
use crate::target::logins::{
    DETAILS_OF_AN_ADDRESS, has_a_parameter, has_an_encoded_login, is_a_port, is_a_site,
    passwords_with_a_sign, starts_with_the_port_of_a_site,
};
use crate::target::logins_after_a_query::passwords_of_logins_after_a_query;
use crate::target::logins_with_a_slash::password_of_a_login;
use crate::target::passwords_in_paths::{is_a_name, passwords_in_paths};
use crate::target::pem::private_keys_in;
use crate::target::settings::{SHELL_PREFIX, holds_a_password};
use crate::target::signed_users::{
    is_a_signed_user, passwords_of_signed_users, signed_user_before,
};
use crate::target::urls::{REQUEST_METHODS, starts_with_a_scheme};
use crate::target::windows_accounts::account_with_a_password;
use crate::target::{PAGE_EXTENSIONS, is_a_password_name, stem_before};
use crate::url_terms::URL_START;

const MASK: char = '0';
const KEY_ENDINGS: [&str; 7] = [
    "accesskey",
    "accesstoken",
    "apikey",
    "authtoken",
    "privatekey",
    "secret",
    "secretkey",
];
const SIGNS_OF_CODE: &str = "(){}[]<>$";
const SIGNS_THAT_SPLIT_A_NAME: [char; 3] = ['/', '?', '\\'];
pub const MEDIA_TYPES: &str = "(?:application|audio|font|image|message|model|multipart|text|video)";
const SIGNS_AROUND_A_PARAMETER: &str = "{}[]<>:.~";
pub const COLUMN_SEPARATORS: [char; 3] = [';', '|', ','];
const SHORTEST_NUMBER_OF_A_USER: usize = 5;

static FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"([\w.\[\]-]*\w\]?)["']?(\s*)[+:?]?=+(\s*)"#).unwrap());
static START_OF_THE_ONLY_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?xi)
        ^ ( \S*? [:-] [0-9]+ [:-] )? \s* [+<>]? [\s\#;%-]* ["']? (?: {SHELL_PREFIX} | \$ )? ["']?
        [\w.\[\]-]+ ["']? \s* [+:?]? =+ \s* $
        "#
    ))
    .unwrap()
});
static ADDRESS_IN_A_COLUMN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?xi)
        (?: [a-z][a-z0-9+.-]* :// [^\s"<>?\#|;]+
          | ^ \s* (?: [^\s:@|;]* \. \w+ : )? (?: [\w-]+ (?: \. [\w-]+ )+ (?: : [0-9]+ )? )? (?: / [^\s"<>?\#|;]* )?
        ) {PARAMETER_OF_A_PATH}* [|;]
        "#
    ))
    .unwrap()
});
static ADDRESS_BEFORE_A_COMMA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?xi)
        (?: [a-z][a-z0-9+.-]* :// [^\s"<>?\#|;,]+
          | ^ \s* (?: [\w-]+ (?: \. [\w-]+ )+ (?: : [0-9]+ )? )? / [^\s"<>?\#|;,]*
        ) {PARAMETER_OF_A_PATH}* ,
        "#
    ))
    .unwrap()
});
static SPACE_OR_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r#"(?i)\s|[:,;|"'(\]]+{URL_START}"#)).unwrap());
static END_OF_A_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r#"(?i)[\s"]|[:,;|]{URL_START}|\?[\w.\[\]-]+="#)).unwrap()
});
static PART_OF_A_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[0-9]+|[a-z]{1,2}_[\w.:-]+)/").unwrap());
static HOST_AND_PORT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\w.-]+:[0-9]+(?:/|$)").unwrap());
static NUMBERED_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\p{Lu}?\p{Ll}{3,}[0-9]{1,4}$").unwrap());
static MEDIA_TYPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?i)^{MEDIA_TYPES}/")).unwrap());
pub static DOMAIN_IN_CAPITALS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^[A-Z][A-Z0-9-]*/").unwrap());
static ACCOUNT_OF_A_DOMAIN: LazyLock<Regex> = LazyLock::new(|| {
    let user = format!(r"[^\s{}]+", regex::escape(NEVER_IN_A_USER));
    let colon = "(?::|%3[Aa])";
    Regex::new(&format!(
        r#"{colon}([A-Za-z][\w.-]*/{user}?{colon})[^\s"/:]"#
    ))
    .unwrap()
});
static ONLY_AN_ACCOUNT_OF_A_DOMAIN: LazyLock<Regex> = LazyLock::new(|| {
    let user = format!(r"[^\s{}]+", regex::escape(NEVER_IN_A_USER));
    Regex::new(&format!(
        r#"^\s*(?:[A-Z][A-Z0-9-]*/|[\w.-]*[A-Za-z][\w.-]*\\{{1,2}}){user}:[^\s":\\/][^\s"]*\s*$"#
    ))
    .unwrap()
});
static LOGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"://([^/?\#@&\s"'<>:\[]*):([^@\s"'<>{}]*)@[\w\[]"#).unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecretKind {
    LooksLikeACredential,
    Key,
    Password,
    PrivateKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Certainty {
    OnlyIfANameLeaves,
    Sure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Secret {
    pub range: Range<usize>,
    pub kind: SecretKind,
    pub certainty: Certainty,
}

pub fn secrets_in(text: &str) -> Vec<Secret> {
    let mut secrets = secrets_in_fields(text);
    secrets.extend(secrets_in_columns(text));
    secrets.extend(secrets_between_commas(text));
    secrets.extend(secrets_without_an_address(text));
    secrets.extend(accounts_of_a_domain(text));
    secrets.extend(passwords_of_logins(text));
    secrets.extend(passwords_of_leading_users(text));
    secrets.extend(passwords_of_signed_users(text));
    secrets.extend(passwords_in_paths(text));
    secrets.extend(passwords_of_logins_after_a_query(text));
    secrets.extend(cracked_hashes_in(text));
    secrets.extend(logins_in_one_column(text));
    let encoded = has_an_encoded_login(text).then_some(0..0);
    let passwords = passwords_with_a_sign(text).into_iter().chain(encoded);
    secrets.extend(passwords.map(|range| Secret {
        range,
        kind: SecretKind::Password,
        certainty: Certainty::Sure,
    }));
    secrets.extend(private_keys_in(text).into_iter().map(|range| Secret {
        range,
        kind: SecretKind::PrivateKey,
        certainty: Certainty::Sure,
    }));
    secrets
}

pub fn without_secrets(text: &str, secrets: &[Secret]) -> String {
    let mut ranges: Vec<&Range<usize>> = secrets.iter().map(|secret| &secret.range).collect();
    ranges.sort_by_key(|range| range.start);
    let mut ranges = ranges.into_iter().peekable();
    let mut masked_until = 0;
    text.char_indices()
        .map(|(position, character)| {
            while let Some(range) = ranges.next_if(|range| range.start <= position) {
                masked_until = masked_until.max(range.end);
            }
            if position < masked_until && character.is_alphanumeric() {
                MASK
            } else {
                character
            }
        })
        .collect()
}

pub fn kind_of_a_name(name: &str) -> Option<SecretKind> {
    let letters: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect();
    if is_a_password_name(name) {
        Some(SecretKind::Password)
    } else if KEY_ENDINGS.iter().any(|ending| letters.ends_with(ending)) {
        Some(SecretKind::Key)
    } else {
        None
    }
}

fn secrets_in_fields(text: &str) -> Vec<Secret> {
    let mut secrets = Vec::new();
    let mut position = 0;
    while let Some(groups) = FIELD.captures_at(text, position) {
        let (field, name) = (groups.get_match(), &groups[1]);
        let has_spaces = !groups[2].is_empty() || !groups[3].is_empty();
        let line_start = (position == 0)
            .then(|| start_of_the_only_field(&text[..field.end()]))
            .flatten();
        position = field.end();
        let rest = &text[field.end()..];
        let inside_the_quotes = rest.trim_start_matches(QUOTES);
        let named = kind_of_a_name(name).filter(|kind| match kind {
            SecretKind::Password => holds_a_password(name, inside_the_quotes),
            SecretKind::Key | SecretKind::PrivateKey | SecretKind::LooksLikeACredential => true,
        });
        if starts_with_a_scheme(inside_the_quotes) || (named.is_none() && line_start.is_none()) {
            continue;
        }
        let place = match line_start {
            Some(_) => Place::OnlyFieldOfTheLine,
            None => place_after(&text[..field.start()]),
        };
        let value_range = value_of_a_field(rest, place);
        let raw_value = &rest[value_range.clone()];
        let value = raw_value.trim_matches(QUOTES);
        let kind = named
            .or_else(|| is_a_loose_value(text, value).then_some(SecretKind::LooksLikeACredential));
        let Some(kind) = kind.filter(|_| value.contains(char::is_alphanumeric)) else {
            continue;
        };
        position += value_range.end;
        let is_alone = named.is_some() && line_start.is_some();
        let has_more_pieces =
            is_alone && !raw_value.starts_with(QUOTES) && has_only_paths(&text[position..]);
        let end = if has_more_pieces {
            text.len()
        } else {
            position
        };
        let is_sure = is_alone && !has_spaces && is_a_literal(raw_value);
        let is_glued = is_glued_to_a_request(raw_value, &text[position..]);
        secrets.push(Secret {
            range: line_start.unwrap_or(field.end())..end,
            kind,
            certainty: match kind {
                SecretKind::Password if is_sure || is_glued => Certainty::Sure,
                SecretKind::Key if is_glued => Certainty::Sure,
                SecretKind::Password
                | SecretKind::Key
                | SecretKind::PrivateKey
                | SecretKind::LooksLikeACredential => Certainty::OnlyIfANameLeaves,
            },
        });
    }
    secrets
}

fn start_of_the_only_field(before_the_value: &str) -> Option<usize> {
    let found_by_grep = START_OF_THE_ONLY_FIELD.captures(before_the_value)?.get(1);
    Some(found_by_grep.map_or(before_the_value.len(), |prefix| prefix.start()))
}

fn is_a_loose_value(text: &str, value: &str) -> bool {
    value.contains('/')
        && !value.starts_with('/')
        && !value.contains("://")
        && !starts_with_a_domain(value)
        && !text
            .trim()
            .contains(|character: char| character.is_whitespace() || character == '&')
}

fn has_only_paths(text: &str) -> bool {
    !text.trim().is_empty() && text.split_whitespace().all(|word| word.starts_with('/'))
}

pub fn is_a_literal(raw_value: &str) -> bool {
    let value = raw_value.trim_matches(QUOTES);
    let is_code = value
        .contains(|character: char| character.is_whitespace() || SIGNS_OF_CODE.contains(character));
    let is_typed = if raw_value.starts_with(QUOTES) {
        value.contains(|character: char| !character.is_alphabetic())
            && !value.starts_with(['/', '.', '#'])
    } else {
        !value.ends_with(';')
            || value.contains(|character: char| character.is_ascii_digit() || character == '/')
    };
    !is_code && is_typed
}

fn secrets_in_columns(text: &str) -> Vec<Secret> {
    secrets_after(&ADDRESS_IN_A_COLUMN, text)
}

fn logins_in_one_column(text: &str) -> Vec<Secret> {
    COLUMN_SEPARATORS
        .into_iter()
        .flat_map(|separator| logins_in_columns(text, separator))
        .chain(logins_after_a_path_and_a_colon(text))
        .collect()
}

fn logins_in_columns(text: &str, separator: char) -> Vec<Secret> {
    let mut position = 0;
    let mut secrets = Vec::new();
    for column in text.split_inclusive(separator) {
        let without_the_separator = column.trim_end_matches(separator);
        secrets.extend(login_in(without_the_separator, position));
        secrets.extend(windows_account_in(without_the_separator, position));
        position += column.len();
    }
    secrets
}

fn logins_after_a_path_and_a_colon(text: &str) -> Vec<Secret> {
    let mut position = 0;
    let mut is_after_a_path = false;
    let mut is_after_a_site = false;
    let mut secrets = Vec::new();
    for field in text.split_inclusive(':') {
        let before_the_colon = field.trim_end_matches(':');
        if is_after_a_path && !(is_after_a_site && starts_with_a_port(before_the_colon)) {
            secrets.extend(login_in(before_the_colon, position));
        }
        let last_column = before_the_colon
            .rsplit(|sign: char| sign.is_whitespace() || COLUMN_SEPARATORS.contains(&sign))
            .next()
            .unwrap_or_default();
        let is_the_same_column = last_column.len() == before_the_colon.len();
        let (before, last_piece) = last_column.rsplit_once('/').unwrap_or(("", last_column));
        let is_the_start_of_a_url = before.ends_with('/');
        is_after_a_path = !is_the_start_of_a_url
            && (last_column.contains('/') || (is_after_a_path && is_the_same_column));
        is_after_a_site =
            is_a_site(last_piece) && stem_before(last_piece, &PAGE_EXTENSIONS).is_none();
        position += field.len();
    }
    secrets
}

fn starts_with_a_port(text: &str) -> bool {
    text.split_once('/')
        .is_some_and(|(port, _)| is_a_port(port))
}

fn login_in(column: &str, start_of_the_column: usize) -> Option<Secret> {
    let trimmed = column.trim_start();
    let login = until_a_space_or_a_url(trimmed);
    let password = password_of_a_login(login)?;
    let end = start_of_the_column + column.len() - trimmed.len() + login.len();
    Some(looks_like_a_credential(end - password.len()..end))
}

fn windows_account_in(column: &str, start_of_the_column: usize) -> Option<Secret> {
    let trimmed = column.trim_start();
    let account = account_with_a_password(until_a_space_or_a_url(trimmed))?;
    let start = start_of_the_column + column.len() - trimmed.len();
    Some(looks_like_a_credential(
        start + account.start..start + account.end,
    ))
}

fn secrets_between_commas(text: &str) -> Vec<Secret> {
    let mut secrets = secrets_after(&ADDRESS_BEFORE_A_COMMA, text);
    secrets.retain(|secret| {
        let column = &text[secret.range.clone()];
        !starts_with_a_lowercase_word(column) && !PART_OF_A_PATH.is_match(column)
    });
    secrets
}

fn secrets_without_an_address(text: &str) -> Vec<Secret> {
    if text.contains("://") {
        return Vec::new();
    }
    let mut secrets = Vec::new();
    for separator in [';', '|'] {
        secrets.extend(secrets_of_users(text, 0..text.len(), [separator; 2]));
    }
    secrets.retain(|secret| {
        let column = &text[secret.range.clone()];
        !starts_with_a_domain(column)
            && !HOST_AND_PORT.is_match(column)
            && !starts_with_a_lowercase_word(column)
            && !is_a_path_of_names(column)
    });
    secrets
}

fn is_a_path_of_names(text: &str) -> bool {
    text.split(SIGNS_THAT_SPLIT_A_NAME)
        .map(|piece| piece.trim_matches(|sign| SIGNS_AROUND_A_PARAMETER.contains(sign)))
        .all(|piece| is_a_name(piece) || NUMBERED_NAME.is_match(piece))
}

fn secrets_after(address_and_separator: &Regex, text: &str) -> Vec<Secret> {
    let addresses: Vec<_> = address_and_separator.find_iter(text).collect();
    let next_addresses = addresses.iter().skip(1).map(regex::Match::start);
    let mut secrets = Vec::new();
    for (address, end) in addresses.iter().zip(next_addresses.chain([text.len()])) {
        let separator = address.as_str().chars().next_back().unwrap_or_default();
        secrets.extend(secrets_of_users(text, address.end()..end, [separator, ':']));
    }
    secrets
}

fn secrets_of_users(text: &str, columns: Range<usize>, separators: [char; 2]) -> Vec<Secret> {
    let mut secrets = Vec::new();
    let mut position = columns.start;
    for column in text[columns.clone()].split_inclusive(separators[0]) {
        if let Some(secret) = secret_of_a_user(&text[position..columns.end], separators) {
            secrets.push(looks_like_a_credential(
                position + secret.start..position + secret.end,
            ));
        }
        position += column.len();
    }
    secrets
}

fn secret_of_a_user(columns: &str, separators: [char; 2]) -> Option<Range<usize>> {
    let domain = DOMAIN_IN_CAPITALS
        .find(columns)
        .map_or(0, |domain| domain.end());
    let end_of_the_user = signed_user_before(separators, columns)
        .map_or_else(|| domain + length_of_a_user(&columns[domain..]), str::len);
    let after_the_user = &columns[end_of_the_user..];
    let other_columns = after_the_user.strip_prefix(separators)?;
    let secret = until_the_end(other_columns.split(separators[0]).next()?);
    let start = end_of_the_user + 1;
    let has_a_domain = domain > 0 && after_the_user.starts_with(':');
    let is_a_credential =
        is_a_user(&columns[domain..end_of_the_user]) && (has_a_domain || is_a_split_secret(secret));
    let start_of_the_mask = if has_a_domain { 0 } else { start };
    is_a_credential.then_some(start_of_the_mask..start + secret.len())
}

pub fn is_a_user(text: &str) -> bool {
    let is_a_word = text.contains(char::is_alphabetic) && !text.contains(char::is_whitespace);
    (is_a_word && !REQUEST_METHODS.contains(&text)) || is_the_number_of_a_user(text)
}

pub fn is_the_number_of_a_user(text: &str) -> bool {
    let is_a_number = text.bytes().all(|byte| byte.is_ascii_digit());
    (is_a_number && text.len() >= SHORTEST_NUMBER_OF_A_USER)
        || is_only_a_document(text)
        || is_a_signed_user(text)
}

fn is_a_split_secret(text: &str) -> bool {
    text.contains(SIGNS_THAT_SPLIT_A_NAME)
        && !text.starts_with('/')
        && !starts_with_a_scheme(text)
        && !MEDIA_TYPE.is_match(text)
}

fn accounts_of_a_domain(text: &str) -> Vec<Secret> {
    if ONLY_AN_ACCOUNT_OF_A_DOMAIN.is_match(text) {
        let start = text.len() - text.trim_start().len();
        return Vec::from_iter(account_in(text, start..text.trim_end().len()));
    }
    let mut accounts = Vec::new();
    let mut position = 0;
    while let Some(account) = ACCOUNT_OF_A_DOMAIN
        .captures_at(text, position)
        .and_then(|groups| groups.get(1))
    {
        let address = last_word_outside_quotes(&text[position..account.start()]);
        let end = account.start() + until_the_end(&text[account.start()..]).len();
        if is_an_address(address) {
            accounts.extend(account_in(text, account.start()..end));
        }
        position = end;
    }
    accounts
}

fn account_in(text: &str, range: Range<usize>) -> Option<Secret> {
    let account = until_the_end(&text[range.clone()]);
    let password = account.rsplit(':').next().unwrap_or_default();
    let is_a_number = password.bytes().all(|byte| byte.is_ascii_digit());
    let is_a_credential = !is_a_number || DOMAIN_IN_CAPITALS.is_match(account);
    is_a_credential.then(|| looks_like_a_credential(range.start..range.start + account.len()))
}

pub fn until_a_space_or_a_url(text: &str) -> &str {
    &text[..SPACE_OR_URL
        .find(text)
        .map_or(text.len(), |end| end.start())]
}

fn until_the_end(text: &str) -> &str {
    &text[..END_OF_A_SECRET
        .find(text)
        .map_or(text.len(), |end| end.start())]
}

fn is_an_address(text: &str) -> bool {
    !text.contains(['?', '#']) && (text.contains("://") || starts_with_a_domain(text))
}

fn passwords_of_logins(text: &str) -> Vec<Secret> {
    LOGIN
        .find_iter(text)
        .filter_map(|login| {
            let start = login.start() + login.as_str().rfind("://")?;
            let groups = LOGIN.captures(&text[start..login.end()])?;
            let (user, password) = (groups.get(1)?, groups.get(2)?);
            let (first_piece, _) = password.as_str().split_once(DETAILS_OF_AN_ADDRESS)?;
            let can_be_a_port = first_piece.is_empty() || is_a_port(first_piece);
            let is_an_address = starts_with_the_port_of_a_site(password.as_str(), &text[..start])
                || (is_a_site(user.as_str())
                    && (can_be_a_port || has_a_parameter(password.as_str())));
            (!is_an_address).then(|| Secret {
                range: start + password.start()..start + password.end(),
                kind: SecretKind::Password,
                certainty: Certainty::Sure,
            })
        })
        .collect()
}

pub fn looks_like_a_credential(range: Range<usize>) -> Secret {
    Secret {
        range,
        kind: SecretKind::LooksLikeACredential,
        certainty: Certainty::OnlyIfANameLeaves,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn masked(text: &str) -> String {
        without_secrets(text, &secrets_in(text))
    }

    #[test]
    fn a_parameter_of_the_path_is_part_of_the_address() {
        for address in [
            "https://l.br/a;b=1",
            "https://l.br/a;b=1:2c",
            "https://l.br/a;b=1/c",
            "l.br/a;b=1",
            "/a;b=1;c=",
        ] {
            for separator in ["|", ",", ";"] {
                let login = format!("{address}{separator}ana{separator}");
                assert_eq!(masked(&format!("{login}Abc/x")), format!("{login}000/0"));
            }
        }
    }

    #[test]
    fn only_the_secret_is_masked() {
        for (text, expected) in [
            ("https://ana:Abc/x&b=1@l.br", "https://ana:000/0&0=0@l.br"),
            ("mysql://ana:4?Abc=1@l.br", "mysql://ana:0?000=0@l.br"),
            ("https://ana:79/Abc@l.br", "https://ana:00/000@l.br"),
            ("mysql://ana:3306/Abc@l.br", "mysql://ana:0000/000@l.br"),
            ("mysql://ana:3306?Abc@l.br", "mysql://ana:0000?000@l.br"),
            ("xhttp://ana:8080/Abc@l.br", "xhttp://ana:0000/000@l.br"),
            ("https://ana:99999/Abc@l.br", "https://ana:00000/000@l.br"),
            ("DB_PASSWORD=Abc/x;", "DB_PASSWORD=000/0;"),
            ("DB_PASSWORD='Abc x/y'; # a", "DB_PASSWORD='000 0/0'; # a"),
            ("DB_PASSWORD=Abc /x", "DB_PASSWORD=000 /0"),
            ("a/b.sh:3:DB_PASSWORD=Abc", "0/0.00:0:00_00000000=000"),
            ("a=1;senha=Abc/x;b=2", "a=1;senha=000/0;b=2"),
            ("?senha=Abc/x&b=2", "?senha=000/0&b=2"),
            ("CHAVE=Abc/x;", "CHAVE=000/0;"),
            ("API_KEY=/Abc/x", "API_KEY=/000/0"),
            (
                "https://l.br/a;ana;Abc/x;200",
                "https://l.br/a;ana;000/0;200",
            ),
            ("https://l.br/a|ana:Abc/x", "https://l.br/a|ana:000/0"),
            ("https://l.br/a:LOJA/ana:Abc", "https://l.br/a:0000/000:000"),
            (
                "LOJA\\ana:Abc:https://l.br/a",
                "0000\\000:000:https://l.br/a",
            ),
            ("mysql://ana:Abc/x@l.br/a", "mysql://ana:000/0@l.br/a"),
            (
                "http://loja:80/a;https://ana:/Abc@l.br",
                "http://loja:80/a;https://ana:/000@l.br",
            ),
            ("DB_PASSWORD=Abc&x/y;", "DB_PASSWORD=000&0/0;"),
            ("DB_PASSWORD=Ab'c/x", "DB_PASSWORD=00'0/0"),
            ("DB_PASSWORD=Abc /x /y", "DB_PASSWORD=000 /0 /0"),
            ("DB_PASSWORD=\"Abc\" /x", "DB_PASSWORD=\"000\" /x"),
            ("https://l.br/a?senha=Abc /x", "https://l.br/a?senha=000 /x"),
            ("export API_KEY=Abc /x", "export API_KEY=000 /0"),
            ("https://l.br/a;ana;Abc?x", "https://l.br/a;ana;000?0"),
            ("https://l.br/a;12345;Abc/x", "https://l.br/a;12345;000/0"),
            (
                "https://l.br/a;LOJA/ana;Abc/x",
                "https://l.br/a;LOJA/ana;000/0",
            ),
            ("https://l.br/a;LOJA/ana:Abc", "https://l.br/a;0000/000:000"),
            ("l.br;ana;Abc/x", "l.br;ana;000/0"),
            (
                "https://l.br/a;200;ana;Abc/x;b",
                "https://l.br/a;200;ana;000/0;b",
            ),
            (
                "https://l.br/a|x|200|LOJA/ana:Abc",
                "https://l.br/a|x|200|0000/000:000",
            ),
            (
                "https://l.br/a;200;ana;Abc/x https://l.br/b|1|bia|Def/x",
                "https://l.br/a;200;ana;000/0 https://l.br/b|1|bia|000/0",
            ),
            ("10.0.0.5;ana;Abc/x", "10.0.0.5;ana;000/0"),
            ("ssh://10.0.0.5;ana;Abc/x", "ssh://10.0.0.5;ana;000/0"),
            ("/a;ana;Abc/x", "/a;ana;000/0"),
            (
                "https://l.br/a;ana;Abc/x,https://l.br/b",
                "https://l.br/a;ana;000/0,https://l.br/b",
            ),
            ("l.br/a:LOJA/ana:Abc", "l.br/a:0000/000:000"),
            (" LOJA/ana:Abc ", " 0000/000:000 "),
            ("https://l.br/a:LOJA/ana:12", "https://l.br/a:0000/000:00"),
            (
                "https://l.br/a%3ALOJA/ana%3AAbc",
                "https://l.br/a%3A0000/000%00000",
            ),
            (
                "https://l.br/a:b/c:d/e?f=1&g=2",
                "https://l.br/a:0/0:0/0?f=1&g=2",
            ),
            (
                "[\"https://l.br/a:LOJA/ana:Abc\",\"https://l.br/b:LOJA/bia:Def\"]",
                "[\"https://l.br/a:0000/000:000\",\"https://l.br/b:0000/000:000\"]",
            ),
            (
                "https://l.br/a:LOJA/ana:Abc,https://l.br/b:LOJA/bia:Def",
                "https://l.br/a:0000/000:000,https://l.br/b:0000/000:000",
            ),
            (
                "mysql://ana:/Abc@l.br,mysql://bia:/Def@l.br",
                "mysql://ana:/000@l.br,mysql://bia:/000@l.br",
            ),
            (
                "mysql://ana:12/Ab$c/x@10.0.0.5",
                "mysql://ana:00/00$0/0@10.0.0.5",
            ),
            ("\"senha\"=\"Abc /x\"", "\"senha\"=\"000 /0\""),
            ("-PWD=Abc/x", "-PWD=000/0"),
            (
                "DB_PASSWORD=mysql://ana:Abc/x@l.br/yz",
                "DB_PASSWORD=00000://000:000/0@0.00/00",
            ),
        ] {
            assert_eq!(masked(text), expected, "{text}");
        }
    }

    #[test]
    fn the_password_of_a_login_with_a_slash_is_masked_in_every_column() {
        for (text, expected) in [
            ("  bia.lima/Abc123 ", "  bia.lima/000000 "),
            ("bia.lima/Abc123 GET /b", "bia.lima/000000 GET /b"),
            (
                "https://l.br/a;bia.lima/Abc123",
                "https://l.br/a;bia.lima/000000",
            ),
            (
                "https://l.br/a|bia.lima/Abc123|b",
                "https://l.br/a|bia.lima/000000|b",
            ),
            (
                "https://l.br/a,bia.lima/Abc123,b",
                "https://l.br/a,bia.lima/000000,b",
            ),
            (
                "https://l.br/a:bia.lima/Abc123",
                "https://l.br/a:bia.lima/000000",
            ),
            (
                "https://l.br:8443/a:bia.lima/Abc123",
                "https://l.br:8443/a:bia.lima/000000",
            ),
            (
                "https://l.br/a;200;bia.lima/Abc123",
                "https://l.br/a;200;bia.lima/000000",
            ),
            (
                "https://l.br/é; bia.lima/Abc123",
                "https://l.br/é; bia.lima/000000",
            ),
            (
                "https://l.br/a;11.222.333/0001-81/Abc123",
                "https://l.br/a;11.222.333/0001-81/000000",
            ),
            ("/a;bia.lima/Abc123", "/a;bia.lima/000000"),
            ("/a:bia.lima/Abc123", "/a:bia.lima/000000"),
            ("/a.php:12345/Abc123", "/a.php:12345/000000"),
            ("/a/l.br:bia.lima/Abc123", "/a/l.br:bia.lima/000000"),
            ("GET /a:bia.lima/Abc123", "GET /a:bia.lima/000000"),
            ("intranet/a:bia.lima/Abc123", "intranet/a:bia.lima/000000"),
            ("l.br:8443/a:bia.lima/Abc123", "l.br:8443/a:bia.lima/000000"),
            (
                "http://[::1]:8080/a:bia.lima/Abc123",
                "http://[::1]:8080/a:bia.lima/000000",
            ),
            (
                "https://l.br/a::bia.lima/Abc123",
                "https://l.br/a::bia.lima/000000",
            ),
            (
                "https://l.br/a:200:bia.lima/Abc123",
                "https://l.br/a:200:bia.lima/000000",
            ),
            (
                "https://l.br/a;bia.lima/Abc123,https://l.br/b",
                "https://l.br/a;bia.lima/000000,https://l.br/b",
            ),
            ("intranet/a;bia.lima/Abc123", "intranet/a;bia.lima/000000"),
        ] {
            assert_eq!(masked(text), expected, "{text}");
        }
    }

    #[test]
    fn a_windows_account_is_masked_in_every_column() {
        for (text, expected) in [
            (r"/a;LOJA\ana:Abc123", r"/a;0000\000:000000"),
            (r"/a|LOJA\ana:Abc123|200", r"/a|0000\000:000000|200"),
            (r"/a,LOJA\ana:Abc123,200", r"/a,0000\000:000000,200"),
            (r"/a;200;LOJA\ana:Abc123", r"/a;200;0000\000:000000"),
            (r"/a; LOJA\ana:Abc123 200", r"/a; 0000\000:000000 200"),
            (r"200;LOJA\ana:Abc123;/a", r"200;0000\000:000000;/a"),
            (r"200;/a;LOJA\ana:Abc123", r"200;/a;0000\000:000000"),
            (r"l.br/a;LOJA\ana:Abc123", r"l.br/a;0000\000:000000"),
            (r"loja/a;LOJA\ana:Abc123", r"loja/a;0000\000:000000"),
            (r".\ana:Abc123", r".\000:000000"),
            (
                r"200;LOJA\ana:bia.lima/Abc123",
                r"200;0000\000:000.0000/000000",
            ),
            (r"LOJA\ana:Ab;c1/d2", r"0000\000:00;00/00"),
            (r"/a;.\ana:Abc123", r"/a;.\000:000000"),
            (
                r"/a;LOJA\ana:Abc123,https://l.br/b",
                r"/a;0000\000:000000,https://l.br/b",
            ),
        ] {
            assert_eq!(masked(text), expected, "{text}");
        }
    }

    #[test]
    fn a_line_without_a_secret_stays_whole() {
        for text in [
            "https://l.br/a?b=http://loja:8080&c=/d&e=ana@l.br",
            "https://l.br/a?b=redis://loja:6379/0&c=d&e=ana@l.br",
            "https://l.br/a?b=http://loja&c=10:30&d=/e&f=ana@l.br",
            "http://[2001:db8::1]:8080/a?b=c&d=ana@l.br",
            "http://loja:8080/a?b=c&d=ana@l.br",
            "HTTP://loja:80/a/@b/c",
            "https://loja:8443/a/@b/c",
            "ws://loja:3000/a/@b/c",
            "wss://loja:3000/a/@b/c",
            "http://loja:8080/a/ana@l.br/b",
            "mysql://banco:3306/a?b[c]=ana@l.br",
            "https://l.br/a?b=ssh://l.br:loja/a.git&c=d&e=ana@l.br",
            "https://l.br/a;200;/b",
            "https://l.br/a;ws/NFeAutorizacao4;200",
            r"/a;App\Controller\Painel::index",
            r"/a;App\Painel::index",
            r"loja\b2.log:GET /c;/d",
            r"/a,Usu\u2013rio:novo/c",
            r"loja\B2.cs:12:GET /c?d=1",
            r"/b?c=loja\d:e&f=g",
            r"/a,Usu\u00e1rio:novo/c",
            r"/a;loja\b2.php:12",
            r"200;loja\b2.php:/c;/d",
            r"200;loja\b2:/c;/d",
            r"/a;loja\b2;200",
            "https://l.br/a,200,jetty/9.4z",
            "https://l.br/a;l.br/B2x;200",
            "https://l.br/web/2026/https://api.l.br:8443/12345/b-2026/c",
            "https://l.br/a?u=http://loja:8080/12345/b2/c&d=e",
            "10482 /b2/c?d=1",
            "https://l.br/a,loja.br:10443/B2x",
            "https://l.br/a loja:10443/B2x",
            "/a:200 loja:10443/B2x",
            "GET /a/loja.br:10443/B2x",
            "https://loja:10443/B2x",
            "http://[::1]:10443/B2x",
            "https://l.br/a,'//loja.br:10443/B2x'",
            "https://l.br/a;GET;b/c",
            "https://l.br/a;ana;Abc",
            "https://l.br/a;nginx;text/html",
            "https://l.br/a;ana;https://l.br/b",
            "https://l.br/a;ana;/b/c",
            "https://l.br:8443/npm/@a/b",
            "http://localhost:8080/npm/@a/b",
            "http://10.0.0.5:8080/npm/@a/b",
            "http://l.br:/npm/@a/b",
            "https://l.br/a;200;b/c",
            "https://l.br/a;200;text/html;nginx;/b/c;1.5",
            "BASE=loja/a foi trocado",
            "base=loja/a&volta=b",
            "UPLOAD=mysql://10.0.0.5/a;",
            "{\"scope\":\"repository:loja/app:pull\"}",
            "https://l.br/a:b/c:200",
            "https://l.br/a?b=c:d/e:f",
            "PASSWORD_RESET_URL=https://l.br/a",
            "PWD=/var/www",
            "TOKEN_URL=/a/b",
            "url=l.br/a",
            "url=l.br/a;",
            "status=200 /a/b",
            "senha=",
            "-d 'a=1&senha=' https://l.br/b",
            "'senha=' https://l.br/b",
            "\"https://l.br/a?senha=\",https://l.br/b",
            "https://l.br/a?senha='&b=1&c=2",
            "https://l.br/a?senha=\"&b=1&c=2",
            "https://l.br/a?senha='&b=1'",
            "https://l.br/a?senha='&b=1&c='2",
            "https://l.br/a?senha=')--&b=1",
            "a=1 senha= b=https://l.br/c",
            "senha= b=\"https://l.br/c\"",
            "-PWD=/var/www",
        ] {
            assert_eq!(masked(text), text, "{text}");
        }
    }

    fn certainties_in(text: &str) -> Vec<Certainty> {
        secrets_in(text)
            .iter()
            .map(|found| found.certainty)
            .collect()
    }

    #[test]
    fn a_password_with_a_literal_value_is_a_sure_secret() {
        for (text, certainty) in [
            ("DB_PASSWORD=Abc/x;", Certainty::Sure),
            ("DB_PASSWORD='Abc1';", Certainty::Sure),
            ("mysql://ana:Abc/x@l.br", Certainty::Sure),
            ("export DB_PASSWORD=Abc1;", Certainty::Sure),
            ("$env:DB_PASSWORD=Abc1;", Certainty::Sure),
            ("password = get(\"a/b\")", Certainty::OnlyIfANameLeaves),
            ("password=read;", Certainty::OnlyIfANameLeaves),
            ("password = data/1", Certainty::OnlyIfANameLeaves),
            ("senha='nova';", Certainty::OnlyIfANameLeaves),
            ("API_KEY=/a/b", Certainty::OnlyIfANameLeaves),
        ] {
            assert_eq!(certainties_in(text), [certainty], "{text}");
        }
    }

    #[test]
    fn a_value_glued_to_a_request_is_a_sure_secret() {
        for (text, certainty) in [
            ("a=1 senha=x[GET /b]", Certainty::Sure),
            ("a=1 senha = x[GET /b]", Certainty::Sure),
            ("a=1 senha= b=[GET /b]", Certainty::Sure),
            ("a=1 senha=x,[GET /b]", Certainty::Sure),
            ("a=1 API_KEY=x[GET /b]", Certainty::Sure),
            ("a=1 senha=x|GET|/b", Certainty::Sure),
            ("a=1 API_KEY=x;GET;/b", Certainty::Sure),
            ("a=1 senha=x|GET  |/b", Certainty::Sure),
            ("a=1 senha=x||GET||/b", Certainty::Sure),
            ("a=1 senha=x,GET,\"/b\"", Certainty::Sure),
            ("a=1 senha=x|GET  \"/b\"", Certainty::Sure),
            ("a=1 senha=)x|GET|/b", Certainty::Sure),
            ("a=1 senha=]x|GET|/b", Certainty::Sure),
            ("a=1 senha=|x:GET /b", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=;x|GET|/b", Certainty::Sure),
            ("a=1 senha=|x|GET|/b", Certainty::OnlyIfANameLeaves),
            ("{a=1 senha=}|x|GET|/b", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=x|GET /b", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=|x|GET /b", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=x,\"GET /b\"", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=x\"[GET /b]", Certainty::OnlyIfANameLeaves),
            ("a=1 senha='x'[GET /b]", Certainty::OnlyIfANameLeaves),
            ("a=1 senha= b=\"GET /b\"", Certainty::OnlyIfANameLeaves),
            ("a=1 senha = b(\"GET /b\")", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=|x|[GET /b]", Certainty::OnlyIfANameLeaves),
            ("[a=1 senha=][x][GET /b]", Certainty::OnlyIfANameLeaves),
            ("a=1 senha=x GET /b", Certainty::OnlyIfANameLeaves),
        ] {
            assert_eq!(certainties_in(text), [certainty], "{text}");
        }
    }

    #[test]
    fn a_huge_line_with_passwords_and_addresses_is_read_only_once() {
        let line = "password=a.txt:1:http://".repeat(50_000);
        assert_eq!(secrets_in_fields(&line).len(), 50_000);
    }

    #[test]
    fn every_secret_of_a_long_line_is_found() {
        for piece in [
            "https://l.br/a:LOJA/ana:Abc,",
            "https://l.br/a;ana;Abc/x,",
            "https://l.br/a;1;ana;Abc/x,",
            "mysql://ana:/Abc@l.br,",
        ] {
            assert_eq!(secrets_in(&piece.repeat(5_000)).len(), 5_000, "{piece}");
        }
    }
}
