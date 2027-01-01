mod base64;
mod burp;
mod bytes_in_a_log;
mod codes_of_ads;
mod columns_of_a_log;
mod cracked_hashes;
mod credentials;
mod field_values;
mod grep;
mod leading_users;
mod logins;
mod logins_after_a_query;
mod logins_with_a_slash;
pub mod lost_paths;
mod marks_after_an_at_sign;
mod multipart;
mod nmap_scripts;
mod numeric_users;
mod passwords_in_paths;
mod pem;
mod robots;
mod screens_of_tools;
mod secrets;
mod settings;
mod settings_found_by_grep;
mod signed_users;
pub mod sites;
pub mod sites_of_the_names;
mod templates;
mod terminal_codes;
mod text_in_lines;
mod urls;
mod values;
mod windows_accounts;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::NonZeroUsize;
use std::sync::LazyLock;

use percent_encoding::{CONTROLS, percent_decode_str, utf8_percent_encode};
use regex::Regex;
use url::{Position, Url};

use crate::pii::{
    SHORTEST_TOKEN, contains_cnpj, contains_document, contains_email,
    contains_token_in_curated_list, is_personal_data_in_curated_list,
};
use crate::terms::TermKind;
use crate::url_terms::names_in;
use crate::variations::{Plural, variations};
use burp::with_the_messages_of_burp;
use bytes_in_a_log::with_the_letters_of_a_log;
use codes_of_ads::without_codes_of_ads;
use grep::text_after_the_file;
use logins::{
    has_a_login_before_a_host, has_a_login_with_a_plus, has_a_login_with_an_email,
    has_an_email_and_a_password,
};
use lost_paths::{LostPath, lost_paths_in};
use marks_after_an_at_sign::{ends_with_a_mark, without_marks};
use multipart::FormPart;
use nmap_scripts::with_the_scripts_of_nmap_in_lines;
use numeric_users::password_of_a_numeric_user;
use pem::{KeyPart, lines_of_keys};
use screens_of_tools::is_a_word_in_ffuf;
use secrets::{Certainty, Secret, SecretKind, secrets_in, without_secrets};
use settings_found_by_grep::password_of_a_setting_found_by_grep;
use sites::Site;
use sites_of_the_names::{SiteSummary, SitesOfTheNames};
use templates::{SegmentOfARoute, is_a_word_of_a_fuzzer, segment_of_a_route, starts_as_a_variable};
use terminal_codes::without_terminal_codes;
use urls::{
    Ending, FoundUrl, find_urls, has_no_site, is_of_postman, starts_with_the_path, text_to_read,
};

const MAX_LENGTH: usize = 100;
const MAX_WORDS: usize = 5;
const MAX_DIGITS: usize = 4;
const LONGEST_NUMBER: usize = 3;
const SHORTEST_HASH: usize = 8;
const SHORTEST_TOKEN_OF_A_USER: usize = 20;
const SYMBOLS_IN_A_PATH: &str = "-_.~+:$";
const SYMBOLS_IN_A_PARAMETER: &str = "-_.[]:$";
const EQUAL_SIGNS: [&str; 3] = ["=", "%3D", "%3d"];
const ENDS_OF_A_VALUE: [char; 3] = ['&', ';', '#'];
const PASSWORD_MARKS: [&str; 4] = ["password", "passwd", "pwd", "senha"];
const SHORT_PASSWORD_WORD: &str = "pass";
const WORDS_THAT_CONTAIN_SENHA: [&str; 2] = ["desenha", "resenha"];
const PAGE_EXTENSIONS: [&str; 19] = [
    "action", "ashx", "asmx", "asp", "aspx", "cfm", "cgi", "do", "htm", "html", "jsf", "json",
    "jsp", "jspx", "php", "pl", "svc", "xhtml", "xml",
];
const IMAGE_EXTENSIONS: [&str; 10] = [
    "avif", "bmp", "gif", "ico", "jpeg", "jpg", "png", "svg", "tiff", "webp",
];
const OTHER_STATIC_EXTENSIONS: [&str; 11] = [
    "avi", "css", "eot", "mp3", "mp4", "otf", "ttf", "wav", "webm", "woff", "woff2",
];

static ACCOUNT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{Alphabetic}0-9]@\p{Alphabetic}").unwrap());
static CAMEL_CASE_BOUNDARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\p{Lowercase})(\p{Uppercase})").unwrap());
static SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("(?i)[?&;#/=]|%(?:3f|26|3b|23|2f|3d)").unwrap());
static VEHICLE_PLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|[^a-z0-9])[a-z]{3}-?[0-9][a-z][0-9]{2}($|[^a-z0-9])").unwrap()
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoneWord {
    IsAPath,
    IsIgnored,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TextReport {
    pub urls: usize,
    pub urls_of_other_sites: usize,
    pub paths_without_a_site: usize,
    pub lines_without_a_url: usize,
    pub words_left_out_of_ffuf: usize,
    lines_to_check: BTreeMap<SensitiveData, Vec<usize>>,
    lost_paths: Vec<LostPath>,
}

#[derive(Default)]
struct DifferentLines {
    last: Option<usize>,
    count: usize,
}

#[derive(Debug, Default)]
pub struct NameUsage {
    paths: HashMap<String, usize>,
    parameters: HashMap<String, usize>,
    names_by_page: HashMap<String, HashSet<(TermKind, String)>>,
    sites: SitesOfTheNames,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TargetLists {
    pub paths: Vec<String>,
    pub parameters: Vec<String>,
    pub names_over_the_limit: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SensitiveData {
    Phone,
    Token,
    WhatLooksLikeACredential,
    EmailOrAccount,
    Document,
    PrivateKey,
    Password,
}

#[must_use]
pub fn count_names(
    text: &str,
    lone_word: LoneWord,
    sites: &[Site],
    usage: &mut NameUsage,
) -> TextReport {
    let history = with_the_messages_of_burp(text);
    let text = without_terminal_codes(&history.lines.text);
    let text = with_the_letters_of_a_log(&text);
    let lines = with_the_scripts_of_nmap_in_lines(&text);
    let text = &*lines.text;
    let mut report = TextReport::default();
    let mut lines_with_a_url = DifferentLines::default();
    let mut lines_with_a_text = DifferentLines::default();
    let mut line_before = "";
    let mut form = FormPart::Outside;
    let parts_of_keys = lines_of_keys(text);
    for (index, line) in text.lines().enumerate() {
        let index_in_the_history = lines.number_in_the_file(index) - 1;
        let number = history.lines.number_in_the_file(index_in_the_history);
        let lone_word = history.lone_word_in(index_in_the_history, lone_word);
        let is_a_word_in_ffuf = is_a_word_in_ffuf(line, line_before);
        line_before = line;
        form = form.next(text_after_the_file(line));
        if line.trim().is_empty() {
            continue;
        }
        lines_with_a_text.add(number);
        let urls = find_urls(line, lone_word);
        let text = text_to_read(line);
        let mut secrets = secrets_of_a_line(&text, form);
        secrets.extend(
            [line, &text]
                .map(|line| password_of_a_numeric_user(line, &text))
                .into_iter()
                .flatten(),
        );
        secrets.extend(password_of_a_setting_found_by_grep(line, &text));
        if let Some(part) = parts_of_keys.get(&index) {
            let names: usize = urls
                .iter()
                .map(|found| clean_names_in(&found.url).len())
                .sum();
            let kinds = kinds_in_a_line(&urls, &secrets, names);
            report.point_at(number, what_a_line_of_a_key_has(*part, &kinds, names));
            continue;
        }
        let safe_text = without_secrets(&text, &secrets);
        report
            .lost_paths
            .extend(lost_paths_in(number, &safe_text, &urls));
        let safe_names = (!secrets.is_empty()).then(|| names_in_a_line(&safe_text, lone_word));
        let mut sites_with_names = Vec::new();
        let mut lost_names = 0;
        let addresses = count_addresses(&urls);
        if addresses > 0 {
            lines_with_a_url.add(number);
        } else if is_a_word_in_ffuf {
            report.words_left_out_of_ffuf += 1;
        }
        report.urls += addresses;
        for FoundUrl { url, .. } in &urls {
            let mut names = clean_names_in(url);
            let all_names = names.len();
            if let Some(safe_names) = &safe_names {
                names.retain(|name| safe_names.contains(name));
            }
            lost_names += all_names - names.len();
            if has_no_site(url) && !is_only_text(url) {
                report.paths_without_a_site += 1;
            }
            if is_of_another_site(url, sites) {
                report.urls_of_other_sites += 1;
            } else {
                if !names.is_empty() && !has_no_site(url) {
                    sites_with_names.extend(url.host_str());
                }
                usage.add(url, names);
            }
        }
        let found = kinds_in_a_line(&urls, &secrets, lost_names)
            .into_iter()
            .max();
        match found {
            Some(_) => usage.sites.add_a_line_with_a_warning(&sites_with_names),
            None => usage.sites.add_a_line(&sites_with_names, &text),
        }
        report.point_at(number, found);
    }
    report.lines_without_a_url = lines_with_a_text.count - lines_with_a_url.count;
    report
}

fn what_a_line_of_a_key_has(
    part: KeyPart,
    kinds: &[SensitiveData],
    names: usize,
) -> Option<SensitiveData> {
    let secret_or_personal = kinds
        .iter()
        .copied()
        .filter(|kind| kind.is_a_secret_or_personal())
        .max();
    let is_a_piece_of_the_key = [SensitiveData::Token, SensitiveData::Phone]
        .iter()
        .any(|kind| kinds.contains(kind));
    match part {
        KeyPart::EndWithoutAStart => Some(SensitiveData::PrivateKey),
        KeyPart::Inside if is_a_piece_of_the_key => secret_or_personal,
        KeyPart::WithoutMarks if names > 0 => secret_or_personal.or(Some(SensitiveData::Token)),
        KeyPart::Inside | KeyPart::WithoutMarks => kinds.iter().copied().max(),
    }
}

fn kinds_in_a_line(urls: &[FoundUrl], secrets: &[Secret], lost_names: usize) -> Vec<SensitiveData> {
    let kinds_of_secrets = secrets
        .iter()
        .filter(|secret| match secret.certainty {
            Certainty::Sure => true,
            Certainty::OnlyIfANameLeaves => lost_names > 0,
        })
        .map(|secret| what_a_secret_is(secret.kind));
    urls.iter()
        .filter_map(what_to_check)
        .chain(kinds_of_secrets)
        .collect()
}

fn secrets_of_a_line(text: &str, form: FormPart) -> Vec<Secret> {
    let mut secrets = secrets_in(text);
    match form {
        FormPart::ValueOf(kind) => secrets.push(Secret {
            range: 0..text.len(),
            kind,
            certainty: Certainty::Sure,
        }),
        FormPart::Outside | FormPart::HeadersOf(_) | FormPart::ValueStart(_) => {}
    }
    secrets
}

fn names_in_a_line(text: &str, lone_word: LoneWord) -> HashSet<(TermKind, String)> {
    find_urls(text, lone_word)
        .iter()
        .flat_map(|found| clean_names_in(&found.url))
        .collect()
}

fn what_a_secret_is(kind: SecretKind) -> SensitiveData {
    match kind {
        SecretKind::LooksLikeACredential => SensitiveData::WhatLooksLikeACredential,
        SecretKind::Key => SensitiveData::Token,
        SecretKind::Password => SensitiveData::Password,
        SecretKind::PrivateKey => SensitiveData::PrivateKey,
    }
}

fn count_addresses(urls: &[FoundUrl]) -> usize {
    let addresses = || urls.iter().filter(|found| !is_only_text(&found.url));
    match addresses().filter(|found| found.url.has_host()).count() {
        0 => addresses().count(),
        with_a_site => with_a_site,
    }
}

#[must_use]
pub fn build_target_lists(usage: NameUsage, limit: Option<NonZeroUsize>) -> TargetLists {
    let mut lists = TargetLists {
        paths: to_list(usage.paths, TermKind::Path),
        parameters: to_list(usage.parameters, TermKind::Parameter),
        names_over_the_limit: 0,
    };
    if let Some(limit) = limit {
        for list in [&mut lists.paths, &mut lists.parameters] {
            lists.names_over_the_limit += list.len().saturating_sub(limit.get());
            list.truncate(limit.get());
        }
    }
    lists
}

impl DifferentLines {
    fn add(&mut self, line: usize) {
        if self.last.replace(line) != Some(line) {
            self.count += 1;
        }
    }
}

impl TextReport {
    #[must_use]
    pub fn lines_with(&self, data: SensitiveData) -> &[usize] {
        self.lines_to_check.get(&data).map_or(&[], Vec::as_slice)
    }

    fn point_at(&mut self, line: usize, found: Option<SensitiveData>) {
        if let Some(data) = found {
            let lines = self.lines_to_check.entry(data).or_default();
            if lines.last() != Some(&line) {
                lines.push(line);
            }
        }
    }
}

impl SensitiveData {
    fn is_a_secret_or_personal(self) -> bool {
        match self {
            Self::Password | Self::PrivateKey | Self::Document | Self::EmailOrAccount => true,
            Self::Token | Self::Phone | Self::WhatLooksLikeACredential => false,
        }
    }
}

impl NameUsage {
    #[must_use]
    pub fn sites(&self) -> SiteSummary {
        self.sites.summary()
    }

    fn add(&mut self, url: &Url, names: Vec<(TermKind, String)>) {
        let known_names = self.names_by_page.entry(page_key(url)).or_default();
        for (kind, name) in names {
            if known_names.insert((kind, name.clone())) {
                let usage = match kind {
                    TermKind::Path => &mut self.paths,
                    TermKind::Parameter => &mut self.parameters,
                };
                *usage.entry(name).or_insert(0) += 1;
            }
        }
    }
}

fn clean_names_in(url: &Url) -> Vec<(TermKind, String)> {
    if is_of_postman(url) {
        return Vec::new();
    }
    let names = without_split_documents(names_in(url));
    let has_a_route = !starts_with_the_path(url)
        || names.iter().any(|(kind, name)| {
            *kind == TermKind::Path
                && segment_of_a_route(without_details(name)) == SegmentOfARoute::Name
        });
    names
        .into_iter()
        .enumerate()
        .filter_map(|(index, (kind, raw_name))| {
            let name = without_details(&raw_name);
            let is_in_place_of_a_folder =
                index == 0 && starts_with_the_path(url) && starts_as_a_variable(name);
            let segment = match kind {
                TermKind::Path => segment_of_a_route(name),
                TermKind::Parameter => SegmentOfARoute::Name,
            };
            match segment {
                SegmentOfARoute::Name => Some((kind, clean_name(name, kind)?)),
                SegmentOfARoute::Parameter(parameter)
                    if has_a_route && !is_in_place_of_a_folder && !is_a_static_file(name) =>
                {
                    let kind = TermKind::Parameter;
                    Some((kind, clean_name(parameter, kind)?))
                }
                SegmentOfARoute::Parameter(_) | SegmentOfARoute::Variable => None,
            }
        })
        .collect()
}

fn is_only_text(url: &Url) -> bool {
    has_no_site(url) && names_in(url).is_empty()
}

fn is_of_another_site(url: &Url, sites: &[Site]) -> bool {
    !sites.is_empty() && !has_no_site(url) && !sites.iter().any(|site| site.contains(url))
}

fn what_to_check(found: &FoundUrl) -> Option<SensitiveData> {
    match found.ending {
        Ending::At(data) => Some(data),
        Ending::AtTheAddress => find_sensitive_data(&found.url),
    }
}

fn find_sensitive_data(url: &Url) -> Option<SensitiveData> {
    let is_a_file_or_a_package = url.password().is_none()
        && ends_with_a_mark(&url[Position::BeforeUsername..Position::AfterHost]);
    let as_written = if is_a_file_or_a_package {
        &url[Position::BeforeUsername..]
    } else {
        &url[Position::BeforePath..]
    };
    let without_plus_signs = as_written.replace('+', " ");
    let text = without_marks(&without_plus_signs);
    let user = if is_a_file_or_a_package {
        ""
    } else {
        url.username()
    };
    let decoded = decoded_query(as_written);
    let without_ads = without_codes_of_ads(&text);
    let in_the_login = what_a_user_is(user, url);
    let in_the_text = if url.password().is_some()
        || has_a_login_before_a_host(&decoded)
        || has_a_login_with_an_email(&decoded)
        || has_an_email_and_a_password(&decoded)
        || has_a_login_with_a_plus(&percent_decode_str(as_written).decode_utf8_lossy())
        || has_a_password(&text)
    {
        Some(SensitiveData::Password)
    } else if is_in_a_part_or_a_pair(&text, contains_document) {
        Some(SensitiveData::Document)
    } else if ACCOUNT.is_match(&without_marks(&decoded))
        || is_in_a_part_or_a_pair(&text, contains_email)
    {
        Some(SensitiveData::EmailOrAccount)
    } else if !is_in_a_part_or_a_pair(&without_ads, is_personal_data_in_curated_list) {
        None
    } else if is_in_a_part_or_a_pair(&without_ads, contains_token_in_curated_list) {
        Some(SensitiveData::Token)
    } else {
        Some(SensitiveData::Phone)
    };
    in_the_login.max(in_the_text)
}

fn what_a_user_is(user: &str, url: &Url) -> Option<SensitiveData> {
    let has_a_project_as_the_path = url
        .path()
        .strip_prefix('/')
        .is_some_and(|path| !path.is_empty() && path.bytes().all(|byte| byte.is_ascii_digit()));
    if user.is_empty() {
        None
    } else if looks_like_a_token_of_a_user(user) && has_a_project_as_the_path {
        Some(SensitiveData::Token)
    } else if looks_like_a_token_of_a_user(user) {
        Some(SensitiveData::Password)
    } else if contains_document(user) {
        Some(SensitiveData::Document)
    } else {
        Some(SensitiveData::EmailOrAccount)
    }
}

fn looks_like_a_token_of_a_user(user: &str) -> bool {
    let has_a_long_code = user.split('.').any(|piece| {
        piece.len() >= SHORTEST_TOKEN_OF_A_USER
            && piece.contains(|character: char| character.is_ascii_digit())
            && piece.contains(|character: char| character.is_ascii_alphabetic())
    });
    has_a_long_code
        && user
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
}

fn is_in_a_part_or_a_pair(text: &str, is_sensitive: impl Fn(&str) -> bool) -> bool {
    let parts: Vec<&str> = text.split('/').filter(|part| !part.is_empty()).collect();
    parts.iter().any(|part| is_sensitive(part))
        || parts.windows(2).any(|pair| is_sensitive(&pair.join("/")))
}

fn decoded_query(text: &str) -> String {
    let with_spaces = text.replace('+', " ");
    percent_decode_str(&with_spaces)
        .decode_utf8_lossy()
        .into_owned()
}

fn has_a_password(encoded: &str) -> bool {
    let mut name_start = 0;
    SEPARATOR.find_iter(encoded).any(|separator| {
        let name = &encoded[name_start..separator.start()];
        let value = &encoded[separator.end()..];
        name_start = separator.end();
        EQUAL_SIGNS.contains(&separator.as_str())
            && !value.is_empty()
            && !value.starts_with(ENDS_OF_A_VALUE)
            && is_a_password_name(&percent_decode_str(name).decode_utf8_lossy())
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
    if (kind == TermKind::Path && is_a_static_file(name))
        || !has_the_shape_of_a_name(name, symbols)
        || is_a_word_of_a_fuzzer(name)
        || is_an_identifier(name)
        || is_personal_data_in_curated_list(name)
    {
        return None;
    }
    Some(name.to_owned())
}

fn is_a_static_file(name: &str) -> bool {
    [&IMAGE_EXTENSIONS[..], &OTHER_STATIC_EXTENSIONS]
        .iter()
        .any(|extensions| stem_before(name, extensions).is_some())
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

    fn read(urls: &[&str]) -> (TargetLists, TextReport) {
        let mut usage = NameUsage::default();
        let report = count_names(&urls.join("\n"), LoneWord::IsAPath, &[], &mut usage);
        (build_target_lists(usage, None), report)
    }

    fn lists_from(urls: &[&str]) -> TargetLists {
        read(urls).0
    }

    fn report_from(urls: &[&str]) -> TextReport {
        read(urls).1
    }

    fn lines_with(report: &TextReport, kinds: &[SensitiveData]) -> Vec<usize> {
        let mut lines: Vec<usize> = kinds
            .iter()
            .flat_map(|kind| report.lines_with(*kind))
            .copied()
            .collect();
        lines.sort_unstable();
        lines
    }

    fn personal_data_in(report: &TextReport) -> Vec<usize> {
        lines_with(
            report,
            &[
                SensitiveData::Password,
                SensitiveData::PrivateKey,
                SensitiveData::Document,
                SensitiveData::EmailOrAccount,
            ],
        )
    }

    fn tokens_and_phones_in(report: &TextReport) -> Vec<usize> {
        lines_with(report, &[SensitiveData::Token, SensitiveData::Phone])
    }

    fn credentials_in(report: &TextReport) -> Vec<usize> {
        lines_with(report, &[SensitiveData::WhatLooksLikeACredential])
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
        let (lists, report) = read(&[
            "https://loja.exemplo/zebra?pagina=1",
            "https://loja.exemplo/zebra?pagina=2",
            "http://loja.exemplo/zebra?ordem=nome",
            "https://loja.exemplo/abelha/a",
            "https://loja.exemplo/abelha/b?ordem=data",
        ]);
        assert_eq!(lists.paths[0], "abelha");
        assert_eq!(lists.parameters, ["ordem", "pagina"]);
        assert_eq!(report.urls, 5);
    }

    #[test]
    fn personal_data_leaves_and_the_rest_of_the_url_stays() {
        let (lists, report) = read(&[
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
        assert_eq!(personal_data_in(&report), [1, 2, 3, 4]);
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
            let (lists, report) = read(&[&format!("https://loja.exemplo/{name}")]);
            assert_eq!(lists.paths, Vec::<String>::new(), "{name}");
            assert_eq!(report.urls, 1, "{name}");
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
            "https://loja.exemplo/imagens/logo.tiff",
            "https://loja.exemplo/imagens/logo.wav",
            "https://loja.exemplo/imagens/logo.avi",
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
        let (lists, report) = read(&[
            "https://loja.exemplo/usuarios/joao@intranet/perfil",
            "https://loja.exemplo/usuarios/joao.souza@cl%C3%ADnica.exemplo/perfil",
            "https://loja.exemplo/entrar?joao@intranet=1",
            "https://loja.exemplo/@vite/client",
        ]);
        let everything = [lists.paths, lists.parameters].concat().join("\n");
        assert!(!everything.contains("joao"), "{everything}");
        assert_eq!(personal_data_in(&report), [1, 2, 3]);
    }

    #[test]
    fn the_density_of_an_image_is_not_an_account() {
        for line in [
            "https://loja.exemplo/img/logo@2x.png",
            "https://loja.exemplo/img/logo%402x.png",
            "https://loja.exemplo/img/logo@1.5x.webp?v=12",
            "https://loja.exemplo/img/logo@2X.PNG",
            "https://loja.exemplo/img/logo@2x.4f3a2b1c.png",
            "https://loja.exemplo/img/logo@2x-BX2k9aZ.png",
            "https://loja.exemplo/img/banner-promocao-dia-das-maes@2x-BX2k9aZs.png",
            "https://loja.exemplo/img/logo@2x.png.webp",
            "https://loja.exemplo/ver?img=logo@2x.png&v=1",
            "https://loja.exemplo/ver?img=a@2x.png,b@3x.png",
            "/img/logo@2x.png",
            "img/logo@2x.png",
            "logo@2x.png",
            "logo@1.5x.png?v=12",
            "logo@2x.4f3a2b1c.png",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), [0; 0], "{line}");
            assert_eq!(tokens_and_phones_in(&report), [0; 0], "{line}");
        }
    }

    #[test]
    fn the_newest_version_of_a_package_is_not_an_account() {
        for line in [
            "https://loja.exemplo/npm/swiper@latest/swiper.js",
            "https://loja.exemplo/npm/swiper%40latest/swiper.js",
            "https://loja.exemplo/npm/@popperjs/core@latest",
            "https://loja.exemplo/combine/npm/a@latest,npm/b@latest",
            "https://loja.exemplo/ver?pacote=swiper@latest&v=1",
            "/npm/swiper@latest/swiper.js",
            "npm/swiper@latest",
            "swiper@latest",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [0; 0], "{line}");
            assert!(!has(&lists.paths, "swiper"), "{line}");
        }
        for line in [
            "https://loja.exemplo/a/ana@latest.exemplo",
            "https://loja.exemplo/a/ana@latest:Abc123",
            "https://loja.exemplo/a/ana%40latest%3AAbc123",
            "https://loja.exemplo/a/ana@latest-loja",
            "https://loja.exemplo/a/ana@latestão",
            "https://loja.exemplo/a/ana@intranet/swiper@latest",
            "https://loja.exemplo/a/529.982.247-25@latest",
            "https://loja.exemplo/a/52998224725@latest%20123",
            "https://loja.exemplo/a/ana@latest@loja.exemplo",
            "https://loja.exemplo/a/ana@intranet",
            "https://loja.exemplo/a/ana@next",
            "https://ana:Abc1@latest/",
            "ana:Abc1@latest",
            "ana@intranet",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
        }
    }

    #[test]
    fn personal_data_beside_the_density_of_an_image_is_still_reported() {
        for line in [
            "https://loja.exemplo/a/ana@2x.com",
            "https://loja.exemplo/a/ana@2x.com.png",
            "https://loja.exemplo/a/ana@2x.png.com",
            "https://loja.exemplo/a/ana@2x.png-loja.com",
            "https://loja.exemplo/a/ana@2x.png:Abc123",
            "https://loja.exemplo/a/ana@2x.png%2Ecom",
            "https://loja.exemplo/a/ana@2x.png%253AAbc123",
            "https://loja.exemplo/fotos/ana@5x.digital.png",
            "https://loja.exemplo/fotos/ana@10x.png",
            "https://loja.exemplo/fotos/ana@loja.exemplo.png",
            "https://loja.exemplo/fotos/ana@loja.exemplo-logo@2x.png",
            "https://loja.exemplo/ana@loja.exemplo/logo@2x.png",
            "https://loja.exemplo/logo@2x.png?de=ana@loja.exemplo",
            "https://loja.exemplo/fotos/529.982.247-25@2x.png",
            "https://loja.exemplo/fotos/529.982.247-25@2x.4f3a2b1c.png",
            "https://loja.exemplo/fotos/52998224725@2x-150x150.png",
            "https://ana:Abc1@2x.png/",
            "https://loja.exemplo/ir?u=https://ana:Abc1@2x.png/a",
            "https://ana@2x.com/",
            "https://ana@loja.exemplo/logo@2x.png",
            "529.982.247-25@2x.png",
            "ana%40loja.exemplo@2x.png",
            "ana:Abc1@2x.png",
            "ana@2x.com",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
        }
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
        let (lists, report) = read(&[
            "FUZZ,url,redirectlocation",
            "admin,https://loja.exemplo/admin,301",
            "</item>",
            "\"https://loja.exemplo/a\",\"200\"",
        ]);
        assert_eq!((report.urls, report.lines_without_a_url), (2, 2));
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
            let report = report_from(&[url]);
            assert_eq!(personal_data_in(&report), [1], "{url}");
            assert!(tokens_and_phones_in(&report).is_empty(), "{url}");
        }
    }

    #[test]
    fn a_document_alone_in_the_line_is_reported_and_gives_no_name() {
        for line in [
            "529.982.247-25",
            "52998224725",
            "11.222.333/0001-81",
            "45.723.174/0001-10",
            "11222333/0001-81",
            "12.ABC.345/01DE-35",
            " 529.982.247-25 ",
            "\"529.982.247-25\"",
            "529.982.247-25;",
            "529.982.247-25.",
            "(529.982.247-25)",
            "clientes.csv:12:529.982.247-25",
            "clientes.csv:12:52998224725",
            "clientes.csv:12:11222333000181",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let mut usage = NameUsage::default();
                let report = count_names(line, lone_word, &[], &mut usage);
                assert_eq!(personal_data_in(&report), [1], "{line}");
                assert_eq!(report.urls, 0, "{line}");
                assert_eq!(report.lines_without_a_url, 1, "{line}");
                assert_eq!(
                    build_target_lists(usage, None).paths,
                    Vec::<String>::new(),
                    "{line}"
                );
            }
        }
    }

    #[test]
    fn a_document_beside_an_address_keeps_the_names() {
        for line in [
            "loja.exemplo/clientes/529.982.247-25",
            "https://loja.exemplo/clientes/529.982.247-25",
            "/clientes/529.982.247-25",
            "/52998224725/clientes",
            "/clientes/a/52998224725",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(report.urls, 1, "{line}");
            assert!(has(&lists.paths, "clientes"), "{line}");
        }
        for line in [
            "192.168.1.100",
            "10.0.0.5/painel",
            "111.111.111-11",
            "1.2.3-4",
            "10.100.100.180",
            "10.100.20.10/24",
            "10.0.0.1-10.0.0.17",
            "Allow:/loja/a:b:c/ver",
            "https://10.100.100.180/painel",
            "http://10.100.100.180:8080",
        ] {
            assert_eq!(
                personal_data_in(&report_from(&[line])),
                Vec::<usize>::new(),
                "{line}"
            );
        }
    }

    #[test]
    fn a_word_with_the_length_of_a_document_stays_a_name() {
        for (line, name) in [
            ("/52998224725/ver", "ver"),
            ("/cpf/52998224725", "cpf"),
            ("/api/529.982.247-25", "api"),
            ("/segunda-via-2024", "segunda-via-2024"),
            ("segunda-via-2024", "segunda-via-2024"),
        ] {
            assert!(has(&lists_from(&[line]).paths, name), "{line}");
        }
    }

    #[test]
    fn a_password_after_a_name_with_a_dot_or_a_hyphen_is_reported() {
        for line in [
            "level=info http.url=https://loja.exemplo/painel?senha=Abc123 status=200",
            "curl --url=https://loja.exemplo/painel?senha=Abc123 -s",
            "<meta http-equiv=\"refresh\" content=\"0;url=https://loja.exemplo/painel?senha=Abc123\">",
            "curl --data 'volta=https://loja.exemplo/painel?senha=Abc123' -s",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["painel", "paineis"], "{line}");
            assert_eq!(lists.parameters, ["senha"], "{line}");
        }
    }

    #[test]
    fn a_password_beside_a_url_in_a_value_never_reaches_the_list() {
        for line in [
            "curl --data \"volta=https://loja.exemplo/b&senha=Abc/xyz\"",
            "curl --data \"a=1&volta=https://loja.exemplo/b&senha=Abc/xyz\"",
            "curl --data-raw=\"volta=https://loja.exemplo/b&x=1&senha=Abc/xyz\"",
            "x http.url=https://loja.exemplo/b,senha=Abc/xyz",
            "x http.url=https://loja.exemplo/b|senha=Abc/xyz",
            "x http.url=https://loja.exemplo/b:senha=Abc/xyz fim",
            "x http.url=https://loja.exemplo/b:senha=Abc/xyz:status:200",
            "x http.url=https://loja.exemplo/b;jsessionid=9A:senha=Abc/xyz",
            "x;url=https://loja.exemplo/b,senha=Abc/xyz",
            "jdbc.url=https://loja.exemplo/b;user=sa;password=Abc/xyz x",
            "cfg \"Server=https://loja.exemplo/b;Password=Abc/xyz\"",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["b"], "{line}");
        }
        for line in [
            "x http.url=https://loja.exemplo/b,token=Abc/xyz",
            "x http.url=https://loja.exemplo/b|maria|Abc/xyz",
            "x http.url=https://loja.exemplo/b:token=Abc/xyz",
            "x http.url=https://loja.exemplo/b:Abc/xyz fim",
            "x http.url=https://loja.exemplo/b;maria;Abc/xyz",
            "x http.url=https://loja.exemplo/b,compass=1",
            "x http.url=https://loja.exemplo/b,senha=***",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
            assert_eq!(lists.paths, ["b"], "{line}");
        }
        for line in [
            "x http.url=https://loja.exemplo,senha=P@ss/xyz",
            "x http.url=https://loja.exemplo,token=P@ss/xyz",
            "curl --data \"volta=https://loja.exemplo&senha=P@ss/xyz\"",
        ] {
            assert_eq!(lists_from(&[line]).paths, Vec::<String>::new(), "{line}");
        }
        for line in [
            "x http.url=https://loja.exemplo/b/maria.souza@loja.exemplo/c",
            "x http.url=https://loja.exemplo/b/maria.souza%40loja.exemplo/c",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["b"], "{line}");
        }
        for line in [
            "level=info url=https://loja.exemplo/entrar?senha=*** status=200",
            "https://loja.exemplo/entrar?volta=https://loja.exemplo/b&senha=&x=1",
            "x http.url=https://loja.exemplo/b;user=sa;password=;timeout=30",
            "level=info (url=https://loja.exemplo/painel):status:200",
            "level=info http.url=https://loja.exemplo/esqueci-senha,status=200",
            "{\"message\":\"GET url=https://loja.exemplo/entrar?senha=\",\"status\":200}",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
        let (lists, _) = read(&["x http.url=https://loja.exemplo/b;jsessionid=9?pagina=1"]);
        assert_eq!(lists.paths, ["b"]);
        assert_eq!(lists.parameters, ["pagina"]);
    }

    #[test]
    fn a_quote_inside_the_url_does_not_hide_what_comes_after() {
        for line in [
            "level=info url=https://loja.exemplo/busca?q=d'agua&senha=Abc123 status=200",
            "level=info http.url=https://loja.exemplo/busca?q=d'agua&senha=Abc123 status=200",
            "<iframe src=https://loja.exemplo/busca?q='a'&senha=Abc123>",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["busca", "buscas"], "{line}");
            assert_eq!(lists.parameters, ["q", "senha"], "{line}");
        }
        for line in [
            "level=info url=https://maria:Abc'123@loja.exemplo/painel status=200",
            "level=info http.url=https://maria:Abc'123@loja.exemplo/painel status=200",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["painel", "paineis"], "{line}");
        }
    }

    #[test]
    fn a_url_in_a_value_never_replaces_the_rest_of_the_line() {
        for line in [
            "jdbc:mysql://10.0.0.5/banco?user=root&password=Abc123 http.url=https://loja.exemplo/b",
            "ftp://10.0.0.5/b?senha=Abc123 http.url=https://loja.exemplo/b",
            "loja.exemplo/b?senha=Abc123&x=https://outro.exemplo/conta http.url=https://loja.exemplo/b",
            "INFO:senha=https://loja.exemplo/b",
            "INFO:--url=https://maria:Abc/123@loja.exemplo/b",
            "<meta content=\"0;url=https://loja.exemplo/b?a=1;b=2&amp;senha=Abc123\">",
            "x nivel=info,url=https://loja.exemplo/b?ll=-23.5,-46.6&senha=Abc123,status=200",
            "/b;senha=Abc123;volta=https://outro.exemplo/conta",
            "Disallow: /b#senha=Abc123",
            "Disallow:/b#senha=Abc123",
            "Disallow: /b # /entrar?senha=Abc123",
            "Disallow:/b?q=\"x\"&senha=Abc123",
            "10:00 cpf:529.982.247-25;url=https://loja.exemplo/b status=200",
            "INFO:url=https://loja.exemplo/b;email=maria@loja.exemplo",
            "INFO:url=https://loja.exemplo/b,1:maria:Abc123",
            "http.url=https://loja.exemplo,senha=Abc123",
            "url=https://loja.exemplo;user=sa;password=Abc123",
            "level=info,http.url=https://loja.exemplo,senha=Abc123",
            "x http.url=https://loja.exemplo/b,cpf=529.982.247-25",
            "x http.url=https://loja.exemplo/b;v=1?email=maria@loja.exemplo",
            "x http.url=https://loja.exemplo/b%20c?cpf=529.982.247-25",
            "Disallow:/b?senha=*",
            "/clientes/52998224725,\"url=https://loja.exemplo/b\"",
            "/b?q=d'agua&cpf=529.982.247-25&volta=https://outro.exemplo/conta",
            "{\"msg\":\"url=https://loja.exemplo/b,1?x=2\",\"ref\":\"veja:https://loja.exemplo/b?senha=Abc123\"}",
            "jdbc:mysql://10.0.0.5/b?password=Abc123 http.url=https://loja.exemplo/b|ref:https://loja.exemplo/c",
            "/clientes/dados.csv:52998224725",
            "msg=d'agua http.url=https://loja.exemplo/b?q=d'agua&senha=Abc123",
            "x http.url=https://loja.exemplo/b,senha=\"Abc/xyz\"",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [1], "{line}");
        }
        for (line, name) in [
            ("/redirect/url=https://loja.exemplo/painel", "redirect"),
            (
                "loja.exemplo/entrar/volta=https://outro.exemplo/conta",
                "entrar",
            ),
            ("/entrar?x=\"url=https://outro.exemplo/conta\"", "entrar"),
            ("x url=https://loja.exemplo/produto,1/comprar", "comprar"),
            ("<a href=https://loja.exemplo/cama&mesa/ofertas>", "ofertas"),
            ("Disallow: /antigo # /novo/painel", "antigo"),
            ("Disallow: /antigo # /novo/painel", "novo"),
            ("Disallow:/produto/<id>/editar", "editar"),
            ("Allow:/loja/a:b:c/ver", "ver"),
            ("Disallow:/wiki/Especial:", "Especial:"),
            ("/clientes/dados.csv:52998224725", "clientes"),
            (
                "args: ['--url=https://loja.exemplo/a', '--volta=https://loja.exemplo/clientes']",
                "clientes",
            ),
        ] {
            assert!(has(&lists_from(&[line]).paths, name), "{line}");
        }
        for line in [
            "/entrar#volta=https://outro.exemplo/conta",
            "\"GET /entrar?q=d'agua&volta=https://outro.exemplo/conta HTTP/1.1\" 200",
            "GET /entrar?q='a'&volta=https://outro.exemplo/conta HTTP/1.1",
            "GET /entrar?q=<b>&volta=https://outro.exemplo/conta HTTP/1.1",
        ] {
            assert_eq!(lists_from(&[line]).paths, ["entrar"], "{line}");
        }
        assert_eq!(
            report_from(&["INFO:url=https://loja.exemplo/painel"]).urls,
            1
        );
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
            let (lists, report) = read(&[&format!("https://loja.exemplo/entrar?{query}")]);
            assert_eq!(personal_data_in(&report), [1], "{query}");
            assert!(tokens_and_phones_in(&report).is_empty(), "{query}");
            let mut terms = lists.paths.iter().chain(&lists.parameters);
            assert!(!terms.any(|term| term.contains("123")), "{query}");
        }
    }

    #[test]
    fn a_leaked_credential_is_reported_and_only_the_address_gives_names() {
        for line in [
            "https://loja.exemplo/entrar:maria:Abc123",
            "https://loja.exemplo/entrar:maria:/Abc123/xyz",
            "https://loja.exemplo/entrar:maria:?Abc123&xyz",
            "https://loja.exemplo/entrar:maria:#Abc123",
            "https://loja.exemplo/entrar:maria:<Abc123>/xyz",
            "https://loja.exemplo/entrar:LOJA\\maria:Abc123",
            "https://loja.exemplo/entrar:maria:!!!",
            "https://loja.exemplo/entrar%3Amaria%3aAbc123",
            "loja.exemplo/entrar:LOJA\\maria:/Abc123/xyz",
            "/entrar:maria:Abc123/xyz",
            "x,https://loja.exemplo/entrar:maria:Abc123/xyz,200",
            r#"{"url":"https://loja.exemplo/entrar:LOJA\\maria:Abc123/xyz","status":200}"#,
            "achei https://loja.exemplo/entrar:maria:Abc123 ontem",
            "GET /entrar:maria:Abc123/xyz HTTP/1.1",
            "https://loja.exemplo/entrar:LOJA\\tiago:Abc123",
            "loja.exemplo/entrar:LOJA\\nadia:Abc123/xyz",
            r#"{"url":"https://loja.exemplo/entrar:LOJA\\renata:Abc123/xyz"}"#,
            "https://loja.exemplo/entrar;jsessionid=AB12:maria:Abc/xyz",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, ["entrar"], "{line}");
            assert_eq!(lists.parameters, Vec::<String>::new(), "{line}");
        }
        for line in [
            "https://loja.exemplo:maria:/Abc123/xyz",
            "https://loja.exemplo:LOJA\\maria:Abc123/xyz",
            "loja.exemplo:maria:?Abc123",
            "loja.exemplo:8080:maria:Abc,123/xyz",
            "loja.exemplo:maria:Abc=1&xyz=2",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(report.urls, 1, "{line}");
            assert_eq!(
                [lists.paths, lists.parameters].concat(),
                Vec::<String>::new(),
                "{line}"
            );
        }
    }

    #[test]
    fn a_url_after_a_colon_is_read_and_what_comes_before_gives_no_name() {
        for line in [
            "INFO:root:https://loja.exemplo/painel",
            "WARNING:app.crawler:https://loja.exemplo/painel",
            "root:ERROR:https://loja.exemplo/painel",
            "2026-12-27 12:30:00,123:NOTICE:https://loja.exemplo/painel",
            "scm:git:https://loja.exemplo/painel",
            "C:/recon/urls:12:https://loja.exemplo/painel",
            "['url:https://loja.exemplo/painel']",
            "/home/ana/recon/urls.txt:12:https://loja.exemplo/painel [200] [Entrar]",
            "12:30:00 /home/ana/recon/urls:https://loja.exemplo/painel",
            "recon/gau.txt:123456:https://loja.exemplo/painel",
            "recon/.env:12:APP_URL=https://loja.exemplo/painel",
            "recon/caminhos.txt:/painel",
            "recon/gobuster.txt:3:/painel (Status: 200)",
            "url:https://loja.exemplo/painel",
            "{url:https://loja.exemplo/painel}",
            "Location:https://loja.exemplo/painel",
            "view-source:https://loja.exemplo/painel",
            "[INFO]:https://loja.exemplo/painel",
            "12:30:https://loja.exemplo/painel",
            "2026-12-27T12:30:00:https://loja.exemplo/painel",
            "recon/urls.txt:https://loja.exemplo/painel",
            "recon/urls.txt:12:https://loja.exemplo/painel",
            "recon/urls:12:https://loja.exemplo/painel",
            "urls.txt:12:5:https://loja.exemplo/painel",
            "C:/recon/urls.txt:12:https://loja.exemplo/painel",
            "C:\\dados\\urls.txt:https://loja.exemplo/painel",
            "10.0.0.5:8080:https://loja.exemplo/painel",
            "urn:saml:https://loja.exemplo/painel",
            "nome:valor,url:https://loja.exemplo/painel",
            "nome:valor url:https://loja.exemplo/painel",
            "maria::https://loja.exemplo/painel",
            ":nota:https://loja.exemplo/painel",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
            assert_eq!(lists.paths, ["painel", "paineis"], "{line}");
        }
    }

    #[test]
    fn a_leaked_credential_before_the_address_is_reported() {
        for line in [
            "maria:Abc123:https://loja.exemplo/painel",
            "maria@loja.exemplo:Abc123:https://loja.exemplo/painel",
            "maria:Abc/xyz:https://loja.exemplo/painel",
            "maria:/Abc123:https://loja.exemplo/painel",
            "maria:Abc:xyz:https://loja.exemplo/painel",
            "maria:Abc=1:https://loja.exemplo/painel",
            "maria:12345:https://loja.exemplo/painel",
            "maria.silva:1234:https://loja.exemplo/painel",
            "maria@loja.exemplo:12345:https://loja.exemplo/painel",
            "529.982.247-25:12345:https://loja.exemplo/painel",
            "maria85:12Abc:https://loja.exemplo/painel",
            "info:Abc123:https://loja.exemplo/painel",
            "maria:https://loja.exemplo/painel:Abc123",
            "maria@loja.exemplo:https://loja.exemplo/painel:Abc123",
            "recon/vazadas.txt:7:maria:Abc123:https://loja.exemplo/painel",
            "recon/vazadas.txt:7:https://loja.exemplo/painel:maria:Abc123",
            "recon/vazadas.txt:7:loja.exemplo/painel:maria:Abc123",
            "LOJA\\maria:Abc123:https://loja.exemplo/painel",
            "x,maria:Abc123:https://loja.exemplo/painel",
            "achei maria:Abc123:https://loja.exemplo/painel ontem",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let mut usage = NameUsage::default();
                let report = count_names(line, lone_word, &[], &mut usage);
                assert_eq!(personal_data_in(&report), [1], "{line}");
                let lists = build_target_lists(usage, None);
                assert_eq!(lists.paths, ["painel", "paineis"], "{line}");
                assert_eq!(lists.parameters, Vec::<String>::new(), "{line}");
            }
        }
    }

    #[test]
    fn a_word_ends_at_a_separator() {
        for separator in [
            "(", ")", "{", "}", "[", "]", "<", ">", "\"", "'", "`", ";", ",", "|", " ",
        ] {
            let line = format!("nome:valor{separator}url:https://loja.exemplo/painel");
            assert_eq!(
                personal_data_in(&report_from(&[&line])),
                Vec::<usize>::new(),
                "{line}"
            );
        }
        for level in [
            "CRITICAL", "DEBUG", "ERROR", "FATAL", "INFO", "NOTICE", "NOTSET", "TRACE", "WARN",
            "WARNING",
        ] {
            let line = format!("{level}:app:https://loja.exemplo/painel");
            assert_eq!(
                personal_data_in(&report_from(&[&line])),
                Vec::<usize>::new(),
                "{line}"
            );
        }
    }

    #[test]
    fn a_name_with_a_colon_stays_after_the_name_of_an_address() {
        for line in [
            "url:https://loja.exemplo/pedidos:cancelar",
            "INFO:https://loja.exemplo/pedidos:cancelar",
            "INFO:root:https://loja.exemplo/pedidos:cancelar",
            ":https://loja.exemplo/pedidos:cancelar",
            "maria:https://loja.exemplo/pedidos:cancelar/1a",
            "Location:https://loja.exemplo/pedidos:cancelar",
            "recon/urls:https://loja.exemplo/pedidos:cancelar",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
            assert!(has(&lists.paths, "pedidos:cancelar"), "{line}");
        }
        for address in ["loja.exemplo:8443/painel", "loja.exemplo:8443"] {
            let report = report_from(&[&format!("maria:https://{address}")]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{address}");
        }
    }

    #[test]
    fn every_url_of_a_line_is_read_after_a_colon() {
        let lists = lists_from(&["https://loja.exemplo/a?y=1 url:https://loja.exemplo/b"]);
        assert_eq!(lists.paths, ["a", "b"]);
    }

    #[test]
    fn an_at_sign_after_a_quote_is_not_a_login() {
        for line in [
            r#"{"homepage":"https://loja.exemplo","dependencies":{"@loja/ui":"1.0"}}"#,
            r#"{"url":"https://loja.exemplo:443","contato":"@loja"}"#,
            r#"{url:"https://loja.exemplo",nota:ana@loja}"#,
            "a{background:url(https://loja.exemplo);color:red}@media{b:c}",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn a_line_found_by_grep_is_read_like_the_file() {
        for text in ["DB_PASSWORD=Abc/xyz", "usuario=ana.silva&senha=Abc/xyz"] {
            let line = format!("recon/dump.txt:12:{text}");
            let (lists, report) = read(&[&line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn the_password_of_a_numeric_user_never_reaches_the_list() {
        for line in [
            "loja.exemplo/login.php:52998224725:Abc123",
            "loja.exemplo/login.php:11987654321:flamengo",
            "loja.exemplo/login.php:52998224725:/Abc123",
            "loja.exemplo/login.php:52998224725:Abc1/xyz==",
            "loja.exemplo/login.php:52998224725:Abc1/xyz:1",
            "loja.exemplo/login.php:52998224725: Abc123",
            "loja.exemplo/login.php:52998224725:Abc1 /xyz",
            "recon/vazamento.txt:12:52998224725:Abc1/xyz==",
            "recon/vazamento.txt:12:loja.exemplo/login.php:12345:Abc1/xyz",
            "web/dump.sql:loja.exemplo/login.php:12345:Abc1/xyz",
            "loja.exemplo/aluno/entrar.html:123456:Abc1/xyz",
            "loja.exemplo:8080/login.php:12345:Abc1/xyz",
            "loja.exemplo/login.aspx:12345:Abc1/xyz",
            "10.0.0.5/app/config.js:12345:Abc1@xyz ",
            "//loja.exemplo/login.php:123456:Abc123",
            "intranet/login.php:52998224725:Abc123",
            "recon/vazamento.txt:52998224725:Abc123",
            "recon/vazamento.txt:12:52998224725:Abc123",
            "recon/vazamento.txt:52998224725:https://loja.exemplo/entrar:Abc123",
            "recon/vazamento.txt:52998224725:https://loja.exemplo/entrar:Abc1/xyz",
            "web/dump.sql:12:52998224725:https://loja.exemplo/entrar:Abc123",
            "recon/vazamento.txt:12:52998224725:https://loja.exemplo/entrar:Abc123 | 200",
            "recon/vazamento.txt:12:52998224725:loja.exemplo/entrar:Abc123",
            "loja.exemplo/login.php:123456: Abc123",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                for piece in ["Abc123", "Abc1", "xyz", "flamengo", "entrar:Abc123"] {
                    assert!(!lists.paths.iter().any(|path| path == piece), "{line}");
                }
                assert_eq!(personal_data_in(&report), [1], "{line}");
            }
        }
    }

    #[test]
    fn the_password_of_a_user_before_the_address_never_reaches_the_list() {
        for line in [
            "maria:https://loja.exemplo/entrar:Abc1/xyz",
            "maria:https://loja.exemplo/entrar:Abc1/xyz | 200",
            "ana@loja.exemplo:https://loja.exemplo:8443/entrar.php:Abc1/xyz=",
            "52998224725:http://intranet/entrar:Abc1/xyz",
            "123456:https://loja.exemplo/entrar:Abc1/xyz",
            "recon/vazamento.txt:12:maria:https://loja.exemplo/entrar:Abc1/xyz",
            "web/dump.sql:maria:https://loja.exemplo/entrar:Abc1/xyz",
            "web/dump.sql:maria:https://loja.exemplo/entrar:Abc123",
            "web/dump.sql:ana@loja.exemplo:https://loja.exemplo/entrar:flamengo",
            "11.222.333/0001-81:https://loja.exemplo/entrar:Abc123",
            "1234/56789-0:https://loja.exemplo/entrar:Abc1/xyz",
            "(11) 98765-4321:https://loja.exemplo/entrar:Abc1/xyz",
            "11.222.333/0001-81:loja.exemplo/entrar:Abc123",
            "11.222.333/0001-81:intranet/entrar:Abc123",
            "12.ABC.345/01DE-35:https://loja.exemplo/entrar:Abc123",
            "maria:https://loja.exemplo/entrar:Abc1.2/xyz",
            "web/dump.sql:maria:https://loja.exemplo/entrar:Abc1.2/xyz",
            "12:maria:https://loja.exemplo/entrar:Abc1/xyz",
            "dump.bak:maria:https://loja.exemplo/entrar:Abc123",
            "Combo.java:12:maria:https://loja.exemplo/entrar:Abc1/xyz",
            r"C:\dump\a.bak:12:maria:https://loja.exemplo/entrar:Abc1/xyz",
            "ERROR:maria:https://loja.exemplo/entrar:Abc1/xyz",
            "LOJA/maria:https://loja.exemplo/entrar:Abc1/xyz",
            "web/dump.sql:LOJA/maria:https://loja.exemplo/entrar:Abc123",
            r#"{"login":"11.222.333/0001-81:https://loja.exemplo/entrar:Abc123"}"#,
            "INSERT INTO t VALUES ('11.222.333/0001-81:https://loja.exemplo/entrar:Abc123');",
            "1;1234/56789-0:https://loja.exemplo/entrar:Abc1/xyz;ativo",
            "recon/vazamento.txt:12:1234/56789-0:loja.exemplo:8443/entrar:Abc1/xyz",
        ] {
            assert_no_piece_of_a_password(line);
        }
    }

    #[test]
    fn the_password_of_a_user_written_with_signs_never_reaches_the_list() {
        for line in [
            "https://loja.exemplo/entrar:11.222.333/0001-81:Abc1/xyz",
            "https://loja.exemplo:8443/entrar:1234/56789-0:Abc1/xyz",
            "https://loja.exemplo:1234/56789-0:Abc1/xyz",
            "loja.exemplo/entrar:(11)98765-4321:Abc1?xyz",
            "/entrar:11.222.333/0001-81:Abc1/xyz",
            "https://loja.exemplo/entrar:12.ABC.345/01DE-35:Abc1/xyz",
            "dump.bak:12:https://loja.exemplo/entrar:1234/56789-0:Abc1/xyz",
            "HEAD:web/dump.sql:12:https://loja.exemplo/entrar:1234/56789-0:Abc1/xyz",
            "https://loja.exemplo/a:52998224725:Abc123,https://loja.exemplo/b:1234/56789-0:Abc1/xyz",
            "recon/vazamento.txt:12:https://loja.exemplo/entrar:+55 (11) 98765-4321:Abc1/xyz",
        ] {
            assert_no_piece_of_a_password(line);
        }
        for line in [
            "https://loja.exemplo/entrar;12.345.678-9;Abc1/xyz",
            "https://loja.exemplo/entrar|+5511987654321|Abc1/xyz",
            "https://loja.exemplo/entrar;1234/56789-0;Abc1/xyz",
            "https://loja.exemplo/entrar;+55-11-98765-4321;Abc1/xyz",
            "https://loja.exemplo/entrar;(11)-98765-4321;Abc1/xyz",
            "https://loja.exemplo/entrar|(11)98765-4321|Abc1?xyz",
            "loja.exemplo/entrar;12345-6;Abc1/xyz",
            "loja.exemplo/entrar;12.345-maria;Abc1/xyz",
            "https://loja.exemplo/entrar;1234/56789-0:Abc1/xyz",
            "web/dump.sql:loja.exemplo/entrar;maria;Abc1/xyz",
        ] {
            let (lists, report) = read(&[line]);
            for piece in ["Abc1", "xyz", "entrar:Abc1"] {
                assert!(!lists.paths.iter().any(|path| path == piece), "{line}");
            }
            assert_eq!(report.lines_without_a_url, 0, "{line}");
            assert_eq!(
                credentials_in(&report).len()
                    + personal_data_in(&report).len()
                    + tokens_and_phones_in(&report).len(),
                1,
                "{line}"
            );
        }
    }

    #[test]
    fn a_text_before_an_address_with_a_colon_is_still_read() {
        for line in [
            "recon/urls.txt:https://loja.exemplo/painel/Especial:Busca/abc",
            "app.cnf:12:https://loja.exemplo/painel/v1:Busca/abc",
            "12:https://loja.exemplo/painel/Especial:Busca/abc",
            "Referer:https://loja.exemplo/painel/Especial:Busca/abc",
            "ERROR:https://loja.exemplo/painel/Especial:Busca/abc",
            "maria:https://loja.exemplo/painel/2020/https://loja.exemplo/abc",
            "maria:https://loja.exemplo/painel?hora=10:20/abc",
            "maria:https://loja.exemplo/painel/projetos:buscar?hora=10h",
            "12:https://loja.exemplo/inicio,10.0.0.5:8080,/conta/painel",
            "12:https://loja.exemplo/inicio|10:20|/conta/painel",
            "retorno:https://loja.exemplo/inicio,ip:10.0.0.5,destino:/conta/painel",
            r#"{"a":"maria:https://loja.exemplo/entrar:Abc1/xyz","b":"https://loja.exemplo/painel"}"#,
            r#"{"a":"https://loja.exemplo/a:12345-6:Abc1/xyz","b":"https://loja.exemplo/painel"}"#,
            "https://loja.exemplo/painel/abc:10.0.0.5:Busca/x",
            "https://loja.exemplo/painel;2026-12-29;abc/def",
            "https://loja.exemplo/painel;10.0.0.5;abc/def",
            "https://loja.exemplo/inicio;5/1/2026;area/painel",
            "https://loja.exemplo/inicio;2026-1-5;area/painel",
            "https://loja.exemplo/inicio;29/12/26;area/painel",
            "https://loja.exemplo/inicio;10.0.0.0/24;area/painel",
            "origem:https://loja.exemplo/a:Bc/d,https://loja.exemplo/painel",
            "1;origem:https://loja.exemplo/a:Bc/d;https://loja.exemplo/painel;200",
            "['maria:https://loja.exemplo/a:Bc/d','https://loja.exemplo/painel']",
            "https://loja.exemplo/a:1234/56789-0:Abc123,https://loja.exemplo/painel",
            "https://loja.exemplo/a:1234/56789-0:Abc1/xyz,https://loja.exemplo/painel",
            r#"["https://loja.exemplo/a:1234/56789-0:Abc1/xyz","https://loja.exemplo/painel"]"#,
        ] {
            let (lists, _) = read(&[line]);
            assert!(lists.paths.iter().any(|path| path == "painel"), "{line}");
        }
    }

    #[test]
    fn a_number_with_signs_in_a_log_is_not_a_user() {
        for line in [
            "2026-12-29 10:20:30.123:INFO:oejs.Server:main: Started https://loja.exemplo/painel",
            "2026-12-29 10:20:30.123:/conta,https://loja.exemplo/painel",
            "[1:2:1229/102030.123456:ERROR:ssl.cc(980)] GET https://loja.exemplo/painel",
            "[INFO] com.exemplo:sdk:jar:1.12.261:compile https://loja.exemplo/painel",
            r#"{"a":"https://loja.exemplo/painel","b":"cpe:2.3:a:x:120.0.6099.109:*:*"}"#,
            "[29/Dec/2026:10:20:30.123:-0300] https://loja.exemplo/painel",
            "log/syslog:2026-12-29T10:20:30.123456-03:00 web01 GET https://loja.exemplo/painel",
            "logs/app.log.1:2026-12-29T10:20:30.123-0300:INFO https://loja.exemplo/painel",
            "https://loja.exemplo/a/2026-12-29T10:20:30.123-03:00/itens/painel",
            "logs/app:20261229-102030:INFO https://loja.exemplo/painel",
            "https://loja.exemplo/inicio;12.345;area/painel",
            "12345-6:/conta,https://loja.exemplo/painel",
            "(11)98765-4321:loja.exemplo/a,https://loja.exemplo/painel",
        ] {
            let (lists, report) = read(&[line]);
            assert!(lists.paths.iter().any(|path| path == "painel"), "{line}");
            assert_eq!(personal_data_in(&report), [], "{line}");
            assert_eq!(credentials_in(&report), [], "{line}");
        }
    }

    #[test]
    fn a_time_with_an_offset_does_not_hide_the_next_parameters() {
        let line = "https://loja.exemplo/a?inicio=2026-12-29T00:00:00.000-03:00&fim=2026-12-30T23:59:59.999-03:00&pagina=2";
        let (lists, report) = read(&[line]);
        assert_eq!(lists.parameters, ["fim", "inicio", "pagina"]);
        assert_eq!(personal_data_in(&report), []);
    }

    fn assert_no_piece_of_a_password(line: &str) {
        for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
            let (lists, report) = read_as(lone_word, line);
            for piece in [
                "Abc123",
                "Abc1",
                "xyz",
                "flamengo",
                "entrar:Abc123",
                "entrar:Abc1",
            ] {
                assert!(!lists.paths.iter().any(|path| path == piece), "{line}");
            }
            assert_eq!(personal_data_in(&report), [1], "{line}");
        }
    }

    #[test]
    fn a_lone_word_that_can_be_a_password_leaves_and_is_reported_apart() {
        for line in [
            "loja.exemplo/login.php:1234:Abc123",
            "loja.exemplo/login.php:1234:Abc123\t",
            "loja.exemplo/login.php:123456:flamengo",
            "intranet/login.php:123456:Abc123",
            "/login.php:123456:Abc123",
            "recon/vazamento.txt:12:1234:Abc123",
            "recon/vazamento.txt:12:123456:flamengo",
            "recon/vazamento.txt:123456:https://loja.exemplo/entrar:Abc123",
            "recon/vazamento.txt:12:123456:loja.exemplo/entrar:Abc123",
            "recon/vazamento.txt:12:123456: Abc123",
            "recon/vazamento.txt:12:123456:https://loja.exemplo/entrar:Abc123 | 200",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
            assert_eq!(credentials_in(&report), [1], "{line}");
        }
    }

    #[test]
    fn what_was_read_after_a_number_is_still_read() {
        for line in [
            "loja.exemplo/index.html:12:/painel",
            "loja.exemplo/index.html:12:painel",
            "loja.exemplo/index.html:12345:/painel",
            "loja.exemplo/app.js:12345:  https://loja.exemplo/painel",
            "loja.exemplo/app.js:12345:  painel2/painel",
            "loja.exemplo/sitemap.xml:12345:<loc>https://loja.exemplo/painel</loc>",
            "loja.exemplo/app.js:12:api/v1/painel/",
            "loja.exemplo/app.min.js:1:93491:/painel",
            "loja.exemplo/app.min.js:1:93491:v1/painel",
            "recon/urls.txt:1234567:/painel",
            "recon/urls.txt:12345:painel",
            "recon/subs.txt:12:1:api2.loja.exemplo/painel",
            "recon/urls.txt:12:https://loja.exemplo/painel/Especial:Busca",
            "recon/httpx.txt:1:https://loja.exemplo/a?hora=10:20 [302] [https://loja.exemplo/painel]",
            "recon/vazamento.txt:52998224725:https://loja.exemplo/painel",
            "web/config.php:12345:painel",
        ] {
            let (lists, report) = read(&[line]);
            assert!(lists.paths.iter().any(|path| path == "painel"), "{line}");
            assert_eq!(personal_data_in(&report), [], "{line}");
            assert_eq!(credentials_in(&report), [], "{line}");
        }
        for line in [
            "recon/vazamento.txt:12:52998224725:123456",
            "recon/vazamento.txt:12:1:loja.exemplo/entrar:maria:Abc123",
            "recon/vazamento.txt:108000000:DB_PASSWORD=Abc123",
            "recon/vazamento.txt:108000000:usuario=ana&senha=Abc123",
            "loja.exemplo/dump.sql:12345:maria:Abc123:https://loja.exemplo/entrar",
            "loja.exemplo/dump.sql:12345:maria:https://loja.exemplo/entrar:Abc123",
            "web/app.min.js:1:12298:usuario=ana&senha=Abc123",
            "web/app.min.js:1:12298:senha=\"Abc123\"",
            "web/app.min.js:1:17345:clientes/52998224725",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [1], "{line}");
        }
    }

    #[test]
    fn a_login_is_reported_beside_another_url() {
        for line in [
            "x-https://ana:Abc123@loja.exemplo/a b:https://loja.exemplo/painel",
            "https://loja.exemplo/painel mysql://root:Abc123@10.0.0.5/banco",
            r#"{"site":"https://loja.exemplo/painel","db":"mysql://root:Abc123@10.0.0.5/banco"}"#,
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(report.urls, 1, "{line}");
            assert_eq!(lists.paths, ["painel", "paineis"], "{line}");
        }
    }

    #[test]
    fn credentials_of_one_address_count_as_one_page() {
        let lists = lists_from(&[
            "https://loja.exemplo/zebra:maria:Abc1",
            "https://loja.exemplo/zebra:joana:Abc2",
            "https://loja.exemplo/abelha/a",
            "https://loja.exemplo/abelha/b",
        ]);
        assert_eq!(lists.paths[0], "abelha");
    }

    #[test]
    fn a_form_gives_its_fields_and_never_a_piece_of_the_password() {
        for line in [
            "usuario=ana&senha=Abc123",
            "usuario=ana.silva&senha=Abc123",
            "usuario=ana&senha=Abc.xyz",
            "usuario=ana&senha=Abc/xyz",
            "usuario=ana&senha=Abc?xyz=1",
            "usuario=ana&senha=Abc:xyz:1",
            "usuario=ana&senha=Abc=1",
            "usuario=ana,rui&senha=Abc123",
            "usuario=<ana>&senha=\"Abc123\"",
            "usuario=https%3A%2F%2Floja.exemplo%2Fana&senha=Abc123",
            "usuario=https://loja.exemplo&senha=Abc123",
            "usuario=https://loja.exemplo/conta&senha=Abc/xyz",
            "usuario=nome:cidade:asc&senha=Abc123",
            "usuario=&senha=Abc123",
            "&usuario=ana.silva&senha=Abc123",
            "usuario=Sant'Ana&senha=Abc/xyz",
            "usuario={\"a\":\"b.c\"}&senha=Abc123",
            "senha=Abc?xyz&usuario=ana",
            "senha=Abc/xyz?1&usuario=ana",
            "senha=Abc?xyz=1&usuario=ana",
            "  usuario=ana.silva&senha=Abc123]]></request>",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(lists.parameters, ["senha", "usuario"], "{line}");
            assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
        }
        let (lists, report) = read(&["entrar&usuario=ana.silva&senha=Abc123"]);
        assert_eq!(personal_data_in(&report), [1]);
        assert_eq!(lists.parameters, ["entrar", "senha", "usuario"]);
        let empty = report_from(&["usuario=ana&senha=]]></request>"]);
        assert_eq!(personal_data_in(&empty), Vec::<usize>::new());
    }

    #[test]
    fn a_login_is_reported_whatever_the_signs_in_it() {
        for sign in ")}]><\"'`({[!$*,;|".chars() {
            for middle in [
                format!("Abc{sign}123"),
                format!("Abc123{sign}"),
                format!("Abc%40{sign}123"),
                format!("Abc/123{sign}4"),
            ] {
                for line in [
                    format!("https://ana:{middle}@loja.exemplo/conta"),
                    format!("https://loja.exemplo/ir?u=https://ana:{middle}@10.0.0.5/"),
                    format!("mysql://root:{middle}@10.0.0.5/conta"),
                ] {
                    for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                        let (names, lines, _) = names_and_warnings(lone_word, &line);
                        assert_eq!(lines, [1], "{line}");
                        assert!(!has(&names, "123") && !has(&names, "Abc"), "{line}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_piece_of_a_password_with_a_sign_never_reaches_the_list() {
        for line in [
            "https://loja.exemplo/ir?u=https://ana:G&Abc>1@10.0.0.5/",
            "https://loja.exemplo/ir?u=https://ana:G&Abc\"1@10.0.0.5/",
            "https://loja.exemplo/ir?u=https://ana:G&Abc)1@10.0.0.5/",
        ] {
            let (names, lines, _) = names_and_warnings(LoneWord::IsAPath, line);
            assert_eq!(lines, [1], "{line}");
            assert!(has(&names, "ir"), "{line}");
            let (lists, _) = read(&[line]);
            assert_eq!(lists.parameters, ["u"], "{line}");
        }
    }

    #[test]
    fn a_login_encoded_in_a_parameter_is_reported() {
        for line in [
            "https://loja.exemplo/ir?u=https%3A%2F%2Fana%3AAbc)1%40loja.exemplo%2Fconta",
            "https://loja.exemplo/ir?u=https%3A%2F%2Fana%3AAbc%7D1%4010.0.0.5%2Fconta",
        ] {
            let (names, lines, _) = names_and_warnings(LoneWord::IsAPath, line);
            assert_eq!(lines, [1], "{line}");
            assert!(has(&names, "ir"), "{line}");
        }
    }

    #[test]
    fn an_internal_site_with_a_port_keeps_its_names() {
        for line in [
            "http://intranet:8080/busca?q=abc&email=ana@loja.exemplo",
            "[INF] http://intranet:8080/busca/ana@loja.exemplo?q=abc&email=1 [200]",
            "{\"url\":\"http://intranet:8080/busca?q=abc&email=ana@loja.exemplo\"}",
            "http://intranet:8080/busca?q=abc&email=@ana;200;nginx",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, _) = read_as(lone_word, line);
                assert!(lists.paths.contains(&"busca".to_owned()), "{line}");
                for name in ["q", "email"] {
                    assert!(
                        lists.parameters.contains(&name.to_owned()),
                        "{name} em {line}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_address_inside_a_query_keeps_the_other_parameters() {
        for address in [
            "ssh://gitlab.loja.exemplo:grupo/app.git",
            "ssh://gitlab:2222/grupo/app.git",
            "mysql://banco:3306/loja",
            "http://intranet:8080",
            "http://[2001:db8::1]:8080/b",
        ] {
            let line =
                format!("https://loja.exemplo/a?url={address}&filtro=/x&autor=ana@loja.exemplo");
            let (lists, _) = read(&[&line]);
            for name in ["url", "filtro", "autor"] {
                assert!(
                    lists.parameters.contains(&name.to_owned()),
                    "{name} em {line}"
                );
            }
        }
    }

    #[test]
    fn a_login_with_a_plus_is_reported_inside_a_value() {
        for address in [
            "root:Abc+123@10.0.0.5",
            "svc_app:Abc123+@banco",
            ":+Abc1@10.0.0.5",
        ] {
            for line in [
                format!("DATABASE_URL=postgres://{address}:5432/loja"),
                format!("https://loja.exemplo/ir?u=postgres://{address}/loja"),
                format!("https://loja.exemplo/ir?u=postgres%3A%2F%2F{address}%2Floja"),
                format!("usuario=ana&banco=mysql://{address}/loja"),
            ] {
                for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                    let (names, lines, _) = names_and_warnings(lone_word, &line);
                    assert_eq!(lines, [1], "{line}");
                    assert!(!has(&names, "Abc") && !has(&names, "123"), "{line}");
                }
            }
        }
    }

    #[test]
    fn a_site_and_the_rest_of_a_query_are_not_a_login() {
        for line in [
            "https://loja.exemplo/ir?volta=http://intranet:8080&q=@bia",
            "https://loja.exemplo/ir?volta=http://intranet:8080&q=tenis&canal=@loja",
            "https://loja.exemplo/ir?volta=http%3A%2F%2Fintranet%3A8080&q=%40bia",
            "https://loja.exemplo/ir?volta=http://[2001:db8::1]:8080&q=@bia",
            "https://loja.exemplo/ir?volta=http://loja.exemplo&hora=10:30&autor=@bia",
            "usuario=ana&volta=http://intranet:8080&q=@bia",
            "q=ver+http://loja:8080+com+a+@bia&pagina=1",
            "url=http://loja:8080&text=Veja%20isso%20de%20@bia",
            "https://loja.exemplo/ir?volta=http://loja&fonte=Inter:wght@400",
            "axios.post('https://loja.exemplo/a?volta=http://loja',{a:'ana@loja.exemplo'})",
            "https://loja.exemplo/ir?volta=https://loja.exemplo/b&scope=read:org+user:email",
            "https://loja.exemplo/ir?volta=https://loja.exemplo/b&id=urn:li:share:1",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [], "{line}");
        }
        for line in [
            "https://loja.exemplo/ir?u=https://ana:Abc&123@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana:Abc&b=1@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana:Abc&b=1:c@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana:8080&abc@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana:8080@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana:79&b=1@10.0.0.5",
            "https://loja.exemplo/ir?u=https://ana&bia:Abc@10.0.0.5",
            "https://loja.exemplo/ir?volta=http://loja:8080&u=https://ana:Abc@10.0.0.5",
            "x('url=https://ana:Abc123@10.0.0.5','b')",
            "DB_URL=mysql://ana:8080&b=1@10.0.0.5",
            "INFO user='-' http.url=https://loja.exemplo/a,usuario='ana',senha='Abc123'",
            "INFO user='' http.url=https://loja.exemplo/a,usuario='ana',senha='Abc123'",
            "msg='GET /' http.url=https://loja.exemplo/a,ip='10.0.0.5',senha=Abc123",
            "pedido='https://loja.exemplo/a?b=https://loja.exemplo/c',senha='Abc123'",
            "comando: ['--url=https://loja.exemplo/a','--password=Abc123']",
            "INFO user='-' http.url=https://loja.exemplo/a,usuario='ana@loja.exemplo'",
            "level=info db=mysql://ana:8080&b=1@10.0.0.5 status=200",
            "http.url=https://loja.exemplo/a:ana:Abc123,x=1",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [1], "{line}");
        }
    }

    #[test]
    fn a_plus_that_is_a_space_is_not_a_login() {
        for line in [
            "https://loja.exemplo/busca?q=a+b",
            "https://loja.exemplo/busca?q=ver+http://loja:8080+com+a+@bia",
            "https://loja.exemplo/enviar?url=http%3A%2F%2Floja%3A8080&text=Veja+isso+de+%40bia",
            "https://loja.exemplo/busca?q=ver+http%3A%2F%2Floja%3A8080+com+a+%40bia",
        ] {
            let (_, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn an_address_beside_an_at_sign_keeps_its_names() {
        for (address, expected) in [
            (
                "https://loja.exemplo/a?volta=https%3A%2F%2Floja.exemplo%3A8443%2Fb",
                vec![],
            ),
            (
                "https://loja.exemplo/a?volta=https://loja.exemplo:8443&b=(c)",
                vec![],
            ),
            ("https://loja.exemplo/a?volta=docker://loja:latest", vec![1]),
            ("http://loja:8080/a?volta=b'", vec![]),
        ] {
            let line = format!("{address}&filtro[nome]=c&perfil=@d");
            let (lists, report) = read(&[&line]);
            for name in ["volta", "filtro[nome]", "perfil"] {
                assert!(
                    lists.parameters.contains(&name.to_owned()),
                    "{name} em {line}"
                );
            }
            assert_eq!(personal_data_in(&report), expected, "{line}");
        }
    }

    #[test]
    fn a_login_inside_a_parameter_is_reported_whatever_the_host() {
        for line in [
            "aviso=https://ana:segredo@10.0.0.5/avisos&ativo=1",
            "aviso=https://ana:Abc123!@loja.exemplo/avisos&ativo=1",
            "banco=mysql://root:Abc123@127.0.0.1/loja&nome=ana",
            "https://loja.exemplo/a?u=https%3A%2F%2Fana%3AAbc123!%4010.0.0.5%2F",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [1], "{line}");
        }
        for line in [
            "https://loja.exemplo/a?u=https://loja.exemplo:8443/b",
            "https://loja.exemplo/a?u=https://loja.exemplo/b:c/@d",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn a_form_can_start_with_any_kind_of_field() {
        for field in [
            "_nome",
            "nome-completo",
            "conta.nome",
            "form:nome",
            "user[nome]",
            "dados%5Bnome%5D",
            "ctl00$nome",
            "Nome+completo",
            "nome*",
            "nome!",
            "~nome",
            "nome(1)",
        ] {
            let line = format!("{field}=ana.silva&form:senha=Abc123");
            let (lists, report) = read(&[&line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert!(has(&lists.parameters, "form:senha"), "{line}");
            assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn a_line_with_an_equal_sign_that_is_not_a_form_reads_as_before() {
        for line in [
            "maria:Abc=123",
            "maria.silva:Abc=123",
            "QUJDZGVm==",
            "ativo=a&&b;",
            "ativo=a&&b/c=d;",
            "ativo=a&&b.tipo==1;",
            "maria:Abc=1&xyz=2",
            "maria:Abc=1&x:yz=2",
            "url=base+\"&a=\"+b&c=1",
            "class=\"a&b=1&c=2\"",
            "class='a&b=1&c=2'",
            "=a&b",
        ] {
            assert_eq!(
                lists_from(&[line]).parameters,
                Vec::<String>::new(),
                "{line}"
            );
        }
        for (line, paths, parameters) in [
            ("LOGIN_URL=/conta/entrar", vec!["conta", "entrar"], vec![]),
            (
                "id=1&ordem=2 https://loja.exemplo/painel",
                vec!["painel"],
                vec![],
            ),
            ("loja.exemplo/a=b/painel", vec!["painel"], vec![]),
            (
                "url=loja.exemplo/painel?id=1&volta=2",
                vec!["painel"],
                vec!["id", "volta"],
            ),
            (
                "url=/conta/entrar?id=1&volta=2",
                vec!["conta", "entrar"],
                vec!["id", "volta"],
            ),
            ("loja.exemplo/painel&a=1&b=2", vec![], vec![]),
            (
                "url=https://loja.exemplo/painel?pagina=1&ordem=nome",
                vec!["painel"],
                vec!["ordem", "pagina"],
            ),
            ("entrar?id=1&volta=2", vec!["entrar"], vec!["id", "volta"]),
        ] {
            let lists = lists_from(&[line]);
            for name in &paths {
                assert!(has(&lists.paths, name), "{line} {name}");
            }
            assert_eq!(lists.parameters, parameters, "{line}");
        }
    }

    #[test]
    fn an_encoded_colon_in_a_form_does_not_hide_the_password() {
        for line in [
            "usuario=ana&senha=Abc123&hora=12%3A30",
            "usuario=ana&senha=Abc123&volta=https%3A%2F%2Fintranet%2Fpainel",
        ] {
            assert_eq!(personal_data_in(&report_from(&[line])), [1], "{line}");
        }
        assert_eq!(
            lists_from(&["pedidos%3Acancelar"]).paths,
            ["pedidos:cancelar"]
        );
    }

    #[test]
    fn a_name_with_colons_of_its_own_changes_nothing() {
        for (line, names) in [
            (
                "https://loja.exemplo/v1/pedidos:cancelar",
                vec!["pedidos:cancelar", "v1"],
            ),
            ("https://loja.exemplo/:w:/painel", vec!["painel"]),
            (
                "https://loja.exemplo/agenda/2026-12-27T12:30:00/painel",
                vec!["agenda", "painel"],
            ),
            (
                "https://loja.exemplo/http:grafana:80/proxy/login",
                vec!["login", "proxy"],
            ),
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
            for name in names {
                assert!(has(&lists.paths, name), "{line} {name}");
            }
        }
    }

    #[test]
    fn a_password_that_starts_with_an_encoded_symbol_is_reported() {
        for symbol in ["%23", "%26", "%3B", "%3b"] {
            for line in [
                format!("https://loja.exemplo/entrar?senha={symbol}Abc123"),
                format!("https://loja.exemplo/entrar?senha={symbol}"),
                format!("https://loja.exemplo/entrar?dbPass={symbol}Abc123&ordem=nome"),
                format!("https://loja.exemplo/a?volta=%2Fentrar%3Fsenha%3D{symbol}Abc123"),
                format!("usuario=ana&senha={symbol}Abc123"),
            ] {
                let (lists, report) = read(&[&line]);
                assert_eq!(personal_data_in(&report), [1], "{line}");
                let mut terms = lists.paths.iter().chain(&lists.parameters);
                assert!(!terms.any(|term| term.contains("123")), "{line}");
            }
        }
    }

    #[test]
    fn a_password_after_an_encoded_separator_is_reported() {
        for query in [
            "volta=%2Fentrar%3Fa%3D1%26senha%3DAbc123",
            "volta=%2Fentrar%3Fa%3D1%26pass%3DAbc123",
            "volta=%2Fentrar%3Fa%3D1%26amp%3Bpass%3DAbc123",
            "volta=%2Fentrar%23pass%3DAbc123",
            "dados=usuario%3Dana%3Bpass%3DAbc123",
            "dados=usuario%3dana%3bpass%3dAbc123",
            "dados=usuario%3Dana%3BPass=Abc123",
        ] {
            let report = report_from(&[&format!("https://loja.exemplo/a?{query}")]);
            assert_eq!(personal_data_in(&report), [1], "{query}");
        }
    }

    fn read_as(lone_word: LoneWord, text: &str) -> (TargetLists, TextReport) {
        let mut usage = NameUsage::default();
        let report = count_names(text, lone_word, &[], &mut usage);
        (build_target_lists(usage, None), report)
    }

    #[test]
    fn a_piece_of_a_password_never_reaches_the_list() {
        for line in [
            "DB_PASSWORD=Abc/xyz;",
            "DB_PASSWORD==Abc/xyz",
            "DB_PASSWORD+=Abc/xyz",
            "+DB_PASSWORD=Abc/xyz",
            "DB_PASSWORD=Abc /xyz",
            "DB_PASSWORD='Abc/xyz/w';",
            "recon/.env.production:3:DB_PASSWORD=Abc/xyz",
            "recon/deploy.sh:3:DB_PASSWORD=Abc/xyz",
            "recon/config.bak:3:DB_PASSWORD=Abc/xyz",
            "recon/.env-3-DB_PASSWORD=Abc/xyz",
            "/var/www/loja/.env.production:3:DB_PASSWORD=Abc/xyz",
            "mysql://root:Abc/xyz@10.0.0.5",
            "mysql://root:/Abc/xyz@10.0.0.5",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
                assert_eq!(personal_data_in(&report), [1], "{line}");
            }
        }
    }

    #[test]
    fn an_empty_password_keeps_the_names_after_it() {
        for line in [
            "curl -d 'usuario=ana&senha=' https://loja.exemplo/area",
            "url=\"https://loja.exemplo?senha=\" referer=https://loja.exemplo/area status=200",
            "\"https://loja.exemplo?senha=\",https://loja.exemplo/area,200",
            "\"GET /?senha=' HTTP/1.1\" 500 12 \"https://loja.exemplo/area\"",
            "level=info user=ana password= referer=https://loja.exemplo/area status=200",
            "DB_PASSWORD= APP_URL=https://loja.exemplo/area php artisan serve",
            "$senha=$_POST['senha'];header(\"Location:https://loja.exemplo/area\");",
            "$.get('/?senha='+senha.value,volta)</script><a href=\"https://loja.exemplo/area\">",
            "LoginForm(usuario=ana, senha=', url=https://loja.exemplo/area, perfil=')",
            "curl -d \"senha='&usuario=ana\" https://loja.exemplo/area -H 'X-Teste: 1'",
            "curl -d'senha=' https://loja.exemplo/area -H'X-Teste: 1'",
            "- senha=' em https://loja.exemplo/area deu 'erro de sintaxe'",
            "https://loja.exemplo?senha= [https://loja.exemplo/area]",
            "user=ana senha= GET /area 200",
            "user=ana senha= \"GET /area HTTP/1.1\" 200",
            "- senha='-- em POST /area deu erro 500",
            "| `senha='--` | `POST /area` | 500 |",
            "10.0.0.5 \"usuario=ana&senha=\" POST /area 200 \"Mozilla/5.0\"",
            "{\"body\":\"senha='--\",\"request\":\"POST /area HTTP/1.1\"}",
            "10.0.0.5|usuario=ana&senha=Abc123|POST /area HTTP/1.1|200",
            "- sem senha= **https://loja.exemplo/area** 200",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let paths = read_as(lone_word, line).0.paths;
                assert!(paths.iter().any(|path| path == "area"), "{line}");
            }
        }
    }

    #[test]
    fn a_request_after_an_empty_password_keeps_its_path() {
        for line in [
            "usuario=ana senha= [POST /entrar/cliente] 200",
            "usuario=ana senha= (POST /entrar/cliente) 200",
            "usuario=ana senha=\tPOST\t/entrar/cliente\t200",
            "usuario=ana senha=  POST  /entrar/cliente  200",
            "usuario=ana senha= [POST\t/entrar/cliente] 200",
            "\"usuario=ana&senha=\"\tPOST\t/entrar/cliente\t200",
            "senha= [POST /entrar/cliente] 200",
            "level=info usuario=ana senha= request=\"POST /entrar/cliente\" status=200",
            "10.0.0.5|usuario=ana&senha=|302|POST /entrar/cliente",
            "10.0.0.5|usuario=ana&senha=|POST|/entrar/cliente|200",
            "10.0.0.5;usuario=ana&senha=;302;POST;/entrar/cliente;200",
            "10.0.0.5,\"usuario=ana&senha=\",POST,/entrar/cliente,200",
            "10.0.0.5 | \"usuario=ana&senha=\" | POST | /entrar/cliente | 200",
            "10.0.0.5 | \"usuario=ana&senha=\" | 200 | POST | \"/entrar/cliente\"",
            "10.0.0.5 | \"usuario=ana&senha=\" | POST      \"/entrar/cliente\"",
            "10.0.0.5||usuario=ana&senha=||POST||/entrar/cliente||200",
            "INSERT INTO log VALUES (1,'usuario=ana&senha=','POST    ','/entrar/cliente',200);",
            "10.0.0.5|usuario=ana&senha=|302|[POST /entrar/cliente]|200",
            "[usuario=ana senha=][10:20:30][POST /entrar/cliente] 200",
            "api_key= [POST /entrar/cliente] 200",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                for name in ["entrar", "cliente"] {
                    assert!(lists.paths.iter().any(|path| path == name), "{line}");
                }
                assert_eq!(report.lines_to_check.len(), 0, "{line}");
            }
        }
    }

    #[test]
    fn a_password_glued_to_a_request_is_still_reported() {
        for line in [
            "senha=Abc123|POST /entrar/cliente|200",
            "senha=QWJjMTI=|POST /entrar/cliente|200",
            "senha=QWJjMTI==|POST /entrar/cliente|200",
            "senha=QWJjMTI=;[POST /entrar/cliente];200",
            "\"senha=QWJjMTI=\",\"POST /entrar/cliente\",\"200\"",
            "ana.log:12:senha=QWJjMTI=;POST /entrar/cliente;200",
            "usuario=ana senha=Abc123,[POST /entrar/cliente] 200",
            "10.0.0.5|usuario=ana&senha=Abc123|POST|/entrar/cliente|200",
            "10.0.0.5;usuario=ana&senha=Abc1/xyz;POST;/entrar/cliente;200",
            "10.0.0.5|usuario=ana&senha=Abc123|POST   |/entrar/cliente|200",
            "10.0.0.5|usuario=ana&senha=)Abc123|POST|/entrar/cliente|200",
            "10.0.0.5,usuario=ana&senha=Abc123,POST,\"/entrar/cliente\",200",
            "usuario=ana senha=Abc123](POST /entrar/cliente) 200",
            "usuario=ana senha = Abc123][POST /entrar/cliente] 200",
            "usuario=ana senha= request=[POST /entrar/cliente] 200",
            "usuario=ana senha= [10:20:30][POST /entrar/cliente] 200",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                assert!(lists.paths.iter().any(|path| path == "cliente"), "{line}");
                assert_eq!(personal_data_in(&report), [1], "{line}");
            }
        }
    }

    #[test]
    fn a_request_in_single_quotes_gives_the_whole_path() {
        for line in [
            "'POST /entrar/cliente' 200",
            "10.0.0.5 - 'POST /entrar/cliente', 200",
            "['POST /entrar/cliente'] 200",
            "'POST https://loja.exemplo/entrar/cliente' 200",
            "$this->pedir('GET /entrar/cliente');",
            "'GET /entrar/cliente'",
            "10.0.0.5|'POST /entrar/cliente'|200",
            "{\"message\":\"Nenhuma rota para 'GET /entrar/cliente'\"}",
            "Nenhuma rota para 'GET /entrar/cliente'.",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let paths = read_as(lone_word, line).0.paths;
                for name in ["entrar", "cliente"] {
                    assert!(paths.iter().any(|path| path == name), "{line}");
                }
            }
        }
        for line in ["'GET /copo/d'agua' 200", "'POST /entrar'|'ana'|'Abc123/d'"] {
            let paths = read_as(LoneWord::IsAPath, line).0.paths;
            assert!(!paths.iter().any(|path| path == "d"), "{line}");
        }
        let with_a_probe = read_as(LoneWord::IsAPath, "'GET /busca?q=x'&ordem=nome' 200").0;
        assert_eq!(with_a_probe.parameters, ["ordem", "q"]);
    }

    #[test]
    fn a_lone_path_after_an_empty_password_can_be_the_password() {
        for line in [
            "\"usuario=ana&senha=\" /entrar/cliente",
            "usuario=ana senha= /entrar/cliente",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
                assert_eq!(personal_data_in(&report), [1], "{line}");
            }
        }
    }

    #[test]
    fn a_password_in_quotes_never_reaches_the_list() {
        for line in [
            r#"        "DB_PASSWORD=\"!Abc /xyz\"","#,
            r#"{"level":"info","msg":"login user=ana password=\"Abc1 /xyz\""}"#,
            r#"{"Env":["PATH=/bin","DB_PASSWORD=\"Abc1 /xyz\""]}"#,
            r#""dsn": "host=10.0.0.5 user=loja password=\"Abc1 /xyz\"","#,
            r#""Default": "Server=10.0.0.5;User Id=sa;Password=\"Abc1 /xyz\";""#,
            r#"level=error msg="tela 24\" quebrada" user=ana password="Abc1 /xyz""#,
            r#"time=1 msg="login user=ana senha='Abc /xyz/w'""#,
            "UPDATE USUARIOS SET NOME='O\\'Brien', SENHA='Abc /xyz/w'",
            "EXEC SP_CRIA @NOME=N'ANA', @SENHA='Abc1 /xyz/w'",
            "connect(user=b'ana', password='Abc1 /xyz/w')",
            "senha=Abc!'1 senha_nova='Def1 /xyz/w'",
            "BANCO = 'Server=10.0.0.5;User Id=sa;Password=' + \"Abc /xyz/w\"",
            "ERRO empresa=C&A,senha=\"#Abc /xyz/w",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, line);
                assert!(!lists.paths.iter().any(|path| path == "xyz"), "{line}");
                assert_eq!(personal_data_in(&report), [1], "{line}");
            }
        }
    }

    #[test]
    fn a_quote_sent_as_a_password_keeps_the_next_parameters() {
        for quote in ["'", "'--", "'%20or%201=1--", "'+or+1=1--+"] {
            for name in ["senha", "client_secret", "ctl00$main$senha", "form:senha"] {
                let line = format!(
                    "https://loja.exemplo/area?{name}={quote}&user%5Bnome%5D={quote}&perfil=2"
                );
                let parameters = read(&[&line]).0.parameters;
                for expected in [name, "user[nome]", "perfil"] {
                    assert!(parameters.iter().any(|found| found == expected), "{line}");
                }
            }
        }
    }

    #[test]
    fn what_looks_like_a_credential_leaves_the_list_and_is_reported_apart() {
        for (line, names) in [
            ("https://loja.exemplo/b;maria;Abc/xyz", vec!["b"]),
            ("https://loja.exemplo/b|maria|Abc/xyz", vec!["b"]),
            ("https://loja.exemplo/b;maria:Abc/xyz", vec!["b"]),
            ("https://loja.exemplo/b;200;maria;Abc/xyz", vec!["b"]),
            ("loja.exemplo/b;maria;Abc/xyz", vec!["b"]),
            ("https://loja.exemplo/b:LOJA/maria:Abc123", vec![]),
            ("https://loja.exemplo/b:loja/maria:Abc123", vec![]),
            ("https://loja.exemplo/b:loja.local/maria:Abc123", vec![]),
            (
                "https://loja.exemplo/c/b;Vendas;Pedidos/Emitir;200",
                vec!["b", "c"],
            ),
            ("LOJA\\maria:Abc123", vec![]),
            ("LOJA/maria:Abc123", vec![]),
            ("loja.exemplo/b:LOJA/maria:Abc123", vec![]),
            (
                "https://loja.exemplo/b:LOJA/ana:Abc https://loja.exemplo/c:LOJA/bia:Def",
                vec![],
            ),
            ("CHAVE=Abc/xyz;", vec![]),
            ("recon/deploy.sh:3:DBPASS=Abc/xyz", vec![]),
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(lists.paths, names, "{line}");
            assert_eq!(credentials_in(&report), [1], "{line}");
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn a_document_can_be_the_user_of_a_credential() {
        let (lists, report) = read(&["https://loja.exemplo/b;529.982.247-25;Abc/xyz"]);
        assert_eq!(lists.paths, ["b"]);
        assert_eq!(personal_data_in(&report), [1]);
    }

    #[test]
    fn the_value_of_a_key_leaves_the_list_and_is_reported_as_a_token() {
        for line in [
            "API_KEY=/abc/xyz",
            "AWS_SECRET_ACCESS_KEY=/abc/xyz",
            "API_KEY=abc/xyz;",
            "client.secret=/abc/xyz",
            "API_KEY=Abc /xyz",
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(lists.paths, Vec::<String>::new(), "{line}");
            assert_eq!(tokens_and_phones_in(&report), [1], "{line}");
        }
        for line in ["CACHE_KEY=/api/b", "TOKEN_URL=/api/b"] {
            let (lists, report) = read(&[line]);
            assert_eq!(lists.paths, ["api", "b"], "{line}");
            assert_eq!(
                report,
                TextReport {
                    urls: 1,
                    paths_without_a_site: 1,
                    ..TextReport::default()
                },
                "{line}"
            );
        }
    }

    #[test]
    fn the_password_of_a_multipart_form_leaves_the_list() {
        let form = |value: &str| {
            [
                "--Limite",
                "Content-Disposition: form-data; name=\"retorno\"",
                "",
                "/conta/entrar",
                "--Limite",
                "Content-Disposition: form-data; name=\"senha\"",
                "Content-Type: text/plain",
                "",
                value,
                "--Limite",
                "Content-Disposition: form-data; name=\"volta\"",
                "",
                "/painel",
            ]
            .join("\r\n")
        };
        for value in ["Abc/xyz", "/Abc/xyz", "Abc123"] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, &form(value));
                for name in ["conta", "entrar", "painel"] {
                    assert!(has(&lists.paths, name), "{value} {name}");
                }
                for name in ["Abc", "xyz", "Abc123"] {
                    assert!(!has(&lists.paths, name), "{value} {name}");
                }
                assert_eq!(personal_data_in(&report), [9], "{value}");
            }
        }
        let found_by_grep: Vec<String> = form("Abc123")
            .lines()
            .enumerate()
            .map(|(index, line)| format!("recon/r.txt:{index}:{line}"))
            .collect();
        let (lists, report) = read_as(LoneWord::IsAPath, &found_by_grep.join("\n"));
        assert!(!has(&lists.paths, "Abc123"));
        assert_eq!(personal_data_in(&report), [9]);
        let (lists, report) = read_as(LoneWord::IsIgnored, &form(""));
        assert!(has(&lists.paths, "painel"));
        assert_eq!(personal_data_in(&report), Vec::<usize>::new());
    }

    #[test]
    fn a_table_without_a_password_keeps_its_names() {
        for (line, names) in [
            ("https://loja.exemplo/b;200;Painel", vec!["b"]),
            (
                "https://loja.exemplo/b;302;/conta/entrar",
                vec!["b", "conta", "entrar"],
            ),
            (
                "https://loja.exemplo/b;GET;/api/pedidos;200",
                vec!["b", "api", "pedidos"],
            ),
            (
                "https://loja.exemplo/b;Painel;200;/conta/entrar",
                vec!["b", "conta", "entrar"],
            ),
            ("https://loja.exemplo/b;alto;aberto", vec!["b"]),
            ("https://loja.exemplo/b;maria;Abc123", vec!["b"]),
            ("https://loja.exemplo/b;nginx;text/html", vec!["b"]),
            ("https://loja.exemplo/b;jsessionid=9A/c", vec!["b", "c"]),
            (
                "https://loja.exemplo:8443/npm/@loja/b",
                vec!["@loja", "b", "npm"],
            ),
            ("status=200 /conta/b", vec!["b", "conta"]),
            ("https://loja.exemplo/b?volta=1&ordem=nome", vec!["b"]),
        ] {
            let (lists, report) = read(&[line]);
            for name in &names {
                assert!(has(&lists.paths, name), "{line} {name}");
            }
            assert_eq!(credentials_in(&report), Vec::<usize>::new(), "{line}");
            assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn a_line_with_a_token_and_a_secret_is_reported_as_the_most_serious() {
        let token = "abcdefgh1".repeat(4);
        let report = report_from(&[&format!(
            "mysql://root:Abc/xyz@10.0.0.5 https://loja.exemplo/{token}"
        )]);
        assert_eq!(personal_data_in(&report), [1]);
        assert_eq!(tokens_and_phones_in(&report), Vec::<usize>::new());
    }

    #[test]
    fn a_name_that_leaves_one_line_stays_if_another_line_has_it() {
        let lists = lists_from(&[
            "https://loja.exemplo/b;maria;Abc/xyz",
            "https://loja.exemplo/b/xyz",
        ]);
        assert_eq!(lists.paths, ["b", "xyz"]);
    }

    #[test]
    fn a_setting_with_a_password_is_reported_and_its_value_goes_nowhere() {
        for line in [
            "DB_PASSWORD=Abc.123",
            "DB_PASSWORD=Abc/xyz",
            "DB_PASSWORD=/Abc/xyz",
            "DB_PASSWORD=\"Abc 123\"",
            "export DB_PASSWORD='Abc/xyz'",
            "db.password = Abc123",
            "DATABASE_URL=mysql://root:Abc123@127.0.0.1:3306/loja",
            "REDIS_URL=redis://:Abc123!@127.0.0.1:6379/0",
            "DB_PASSWORD=\"#Abc123\"",
            "RESET_PASSWORD=/Abc/xyz # nota",
            "BANCO=Server=10.0.0.5;Database=loja;Uid=sa;Pwd=Abc/xyz;",
            "BANCO=\"Server=10.0.0.5;User Id=sa;Password=Abc 123;\"",
            "SITE=loja.exemplo:maria:Abc123/xyz",
            "DATABASE_URL=\"postgres://ana:Abc123!@banco/loja\"",
            "  url: \"mysql://root:Abc123@10.0.0.5/loja\"",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let mut usage = NameUsage::default();
                let report = count_names(line, lone_word, &[], &mut usage);
                assert_eq!(personal_data_in(&report), [1], "{line}");
                let lists = build_target_lists(usage, None);
                let names = [lists.paths, lists.parameters].concat();
                assert_eq!(names, Vec::<String>::new(), "{line}");
            }
        }
    }

    #[test]
    fn a_setting_with_personal_data_is_reported_like_a_url() {
        for (lone_word, paths) in [(LoneWord::IsAPath, 2), (LoneWord::IsIgnored, 0)] {
            let text = [
                "EMAIL=maria@loja.exemplo",
                "CPF=\"529.982.247-25\"",
                "PORT=8080",
                "VERSAO=9f86d081884c7d659a2feaa0c55ad015",
                "maxNumberOfConcurrentConnectionsPerHost=10",
                "FOTO=/u/maria@loja.exemplo",
                "VOLTA=/entrar?senha=Abc123",
            ]
            .join("\n");
            let mut usage = NameUsage::default();
            let report = count_names(&text, lone_word, &[], &mut usage);
            assert_eq!(personal_data_in(&report), [1, 2, 6, 7]);
            assert_eq!(tokens_and_phones_in(&report), [4]);
            assert_eq!(report.paths_without_a_site, paths);
        }
    }

    #[test]
    fn a_setting_gives_names_only_from_an_address() {
        for (line, in_a_file, in_a_folder) in [
            ("LOGIN_URL=/conta/entrar", vec!["conta", "entrar"], vec![]),
            (
                "export LOGIN_URL=\"/conta/entrar\" # tela",
                vec!["conta", "entrar"],
                vec![],
            ),
            ("APP_URL=loja.exemplo/painel", vec!["painel"], vec![]),
            (
                "APP_URL=https://loja.exemplo/painel",
                vec!["painel"],
                vec!["painel"],
            ),
            (
                "PASSWORD_RESET_URL=https://loja.exemplo/conta/recuperar",
                vec!["conta", "recuperar"],
                vec!["conta", "recuperar"],
            ),
            ("AWS_SECRET_ACCESS_KEY=Abc/xyz", vec![], vec![]),
            ("APP_NAME=Loja", vec![], vec![]),
            ("PWD=/", vec![], vec![]),
        ] {
            for (lone_word, names) in [
                (LoneWord::IsAPath, in_a_file),
                (LoneWord::IsIgnored, in_a_folder),
            ] {
                let mut usage = NameUsage::default();
                let report = count_names(line, lone_word, &[], &mut usage);
                assert_eq!(personal_data_in(&report), Vec::<usize>::new(), "{line}");
                assert_eq!(report.urls, usize::from(!names.is_empty()), "{line}");
                assert_eq!(report.lines_without_a_url, 1 - report.urls, "{line}");
                let paths = build_target_lists(usage, None).paths;
                assert_eq!(paths.is_empty(), names.is_empty(), "{line}");
                for name in names {
                    assert!(has(&paths, name), "{line} {name}");
                }
            }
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
            "https://loja.exemplo/entrar?volta=%2Fconta%3Faction%3Dlostpassword%26error%3D1",
            "https://loja.exemplo/a?volta=%2Findex.php%3Fpagina%3Dalterar-senha%26id%3D7",
            "https://loja.exemplo/a?volta=%2Fnova-senha%23topo%3D1",
            "https://loja.exemplo/a?volta=%2Fentrar%3Fsenha%3D",
            "https://loja.exemplo/a?volta=%2Fnova-senha%3Fid%3D1",
            "https://loja.exemplo/a?volta=senha%2Fid%3D1",
            "https://loja.exemplo/a?dados=campo%3Dsenha%3Bid%3D1",
            "https://loja.exemplo/a?senha=;ordem=nome",
        ] {
            assert!(personal_data_in(&report_from(&[url])).is_empty(), "{url}");
        }
    }

    #[test]
    fn both_halves_of_a_document_split_by_a_slash_leave() {
        let (lists, report) = read(&[
            "https://loja.exemplo/empresa/AB.CDE.FGH/0001-95/ficha",
            "https://loja.exemplo/cliente/52998224725/boleto",
        ]);
        let from_the_urls: Vec<&String> = lists
            .paths
            .iter()
            .filter(|name| !name.ends_with('s'))
            .collect();
        assert_eq!(from_the_urls, ["boleto", "cliente", "empresa", "ficha"]);
        assert_eq!(personal_data_in(&report), [1, 2]);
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
            let lists = lists_from(&[&format!("https://exemplo.com.br/{name}")]);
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
            let report = report_from(&[url]);
            assert_eq!(tokens_and_phones_in(&report), [1], "{url}");
            assert!(personal_data_in(&report).is_empty(), "{url}");
        }
    }

    #[test]
    fn the_code_of_an_ad_is_not_a_token() {
        let code = "abc1".repeat(10);
        for parameter in [
            "gclid",
            "gbraid",
            "wbraid",
            "srsltid",
            "fbclid",
            "msclkid",
            "ttclid",
            "li_fat_id",
        ] {
            for line in [
                format!("https://loja.exemplo/oferta?{parameter}={code}"),
                format!("https://loja.exemplo/oferta?id=1&{parameter}={code}&pagina=2"),
                format!("/oferta?{parameter}={code}"),
                format!("https://loja.exemplo/ir?u=%2Foferta%3F{parameter}%3D{code}%26a%3D1"),
                format!("https://loja.exemplo/ir?u=%2Foferta%3Fa%3D1%26{parameter}%3D{code}"),
                format!("https://loja.exemplo/ir?u=%2Fb%3Fu%3D%252Fc%253F{parameter}%253D{code}"),
                format!("{parameter}={code}"),
                format!("{parameter}={code}&id=1"),
            ] {
                let report = report_from(&[&line]);
                assert_eq!(tokens_and_phones_in(&report), [0; 0], "{line}");
                assert_eq!(personal_data_in(&report), [0; 0], "{line}");
            }
        }
        for line in [
            "https://loja.exemplo/oferta?gad_source=1&gad_campaignid=1234567890",
            "gad_campaignid=1234567890",
        ] {
            let report = report_from(&[line]);
            assert_eq!(tokens_and_phones_in(&report), [0; 0], "{line}");
        }
        for start in ["oferta?", "oferta?id=1&", "oferta#"] {
            let line =
                format!("https://loja.exemplo/{start}_gl=1*ab1*_ga*{code}..*_ga_AB1*{code}.");
            let report = report_from(&[&line]);
            assert_eq!(tokens_and_phones_in(&report), [0; 0], "{line}");
        }
    }

    #[test]
    fn a_token_beside_the_code_of_an_ad_is_still_reported() {
        let code = "abc1".repeat(10);
        for line in [
            format!("https://loja.exemplo/oferta?gclid={code}&token={code}"),
            format!("https://loja.exemplo/oferta?token={code}&gclid={code}"),
            format!("https://loja.exemplo/oferta?gclid={code};token={code}"),
            format!("https://loja.exemplo/oferta?gclid={code}%26token%3D{code}"),
            format!("https://loja.exemplo/oferta?gclid={code}#{code}"),
            format!("https://loja.exemplo/{code}?gclid={code}"),
            format!("https://loja.exemplo/oferta?codigo={code}"),
            format!("https://loja.exemplo/oferta?meugclid={code}"),
            format!("https://loja.exemplo/oferta?gclid_token={code}"),
            format!("https://loja.exemplo/gclid/{code}"),
            "https://loja.exemplo/oferta?gclid=1&fone=11987654321".to_owned(),
            "https://loja.exemplo/oferta?campanha=1234567890".to_owned(),
            format!("codigo={code}"),
        ] {
            let report = report_from(&[&line]);
            assert_eq!(tokens_and_phones_in(&report), [1], "{line}");
        }
        for line in [
            "https://loja.exemplo/oferta?gclid=529.982.247-25",
            "https://loja.exemplo/oferta?gclid=ana@loja.exemplo",
            "https://loja.exemplo/oferta?gclid=abc&senha=Abc123",
            "https://loja.exemplo/oferta?gad_campaignid=52998224725",
            "gclid=529.982.247-25",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
        }
    }

    #[test]
    fn each_kind_of_data_has_its_own_warning() {
        let token = "abc1".repeat(10);
        let user_is_a_token = format!("https://{token}@loja.exemplo/a.git");
        let in_the_path = format!("https://loja.exemplo/convite/{token}");
        let key_in_one_line = format!("-----BEGIN {}-----", "PRIVATE KEY");
        let clone = format!("https://{}@git.exemplo/loja/app.git", "abc1".repeat(6));
        let mail_key = format!(
            "MAILER_DSN=mail+api://{}@default",
            "abc1-".repeat(5) + "abc1"
        );
        let key_with_dots = format!("MAILER_DSN=mail+api://SG.{0}.{0}@default", "abc1".repeat(6));
        let key_of_an_error_tracker = format!("https://{}@o12.exemplo/34", "abc1".repeat(8));
        for (line, expected) in [
            ("https://ana:Abc123@loja.exemplo/a", SensitiveData::Password),
            (
                "https://loja.exemplo/entrar?senha=Abc123",
                SensitiveData::Password,
            ),
            (
                "https://loja.exemplo/entrar:maria:Abc123",
                SensitiveData::Password,
            ),
            ("DB_PASSWORD=Abc123", SensitiveData::Password),
            (
                "MAILER_DSN=smtp://ana%40loja.exemplo:Abc123@smtp.exemplo:587",
                SensitiveData::Password,
            ),
            (
                "DATABASE_URL=postgres://ana@banco:Abc123@banco.exemplo/loja",
                SensitiveData::Password,
            ),
            (
                "DATABASE_URL=mysql://root:Abc%23123@banco.exemplo/loja",
                SensitiveData::Password,
            ),
            (
                "https://loja.exemplo/ir?u=https%3A%2F%2Fana%40l.br%3AAbc123%40outra.exemplo",
                SensitiveData::Password,
            ),
            (&clone, SensitiveData::Password),
            (&mail_key, SensitiveData::Password),
            (&key_with_dots, SensitiveData::Password),
            (
                "REDIS_URL=redis://Abc123@cache.exemplo:6379/0",
                SensitiveData::Password,
            ),
            (
                "https://loja.exemplo/a?b=c:ana@loja.exemplo:Abc123",
                SensitiveData::Password,
            ),
            (
                "https://loja.exemplo/a?b=mailto:ana@loja.exemplo:587",
                SensitiveData::EmailOrAccount,
            ),
            (
                "DATABASE_URL=mysql://ana@banco.exemplo/loja",
                SensitiveData::EmailOrAccount,
            ),
            (&key_of_an_error_tracker, SensitiveData::Token),
            (&user_is_a_token, SensitiveData::Password),
            (&key_in_one_line, SensitiveData::PrivateKey),
            ("529.982.247-25", SensitiveData::Document),
            ("a.txt:3:529.982.247-25", SensitiveData::Document),
            (
                "https://loja.exemplo/a/11.222.333/0001-81",
                SensitiveData::Document,
            ),
            (
                "https://529.982.247-25@loja.exemplo/a",
                SensitiveData::Document,
            ),
            (
                "https://loja.exemplo/a/ana@loja.exemplo",
                SensitiveData::EmailOrAccount,
            ),
            (
                "https://loja.exemplo/a/ana@intranet",
                SensitiveData::EmailOrAccount,
            ),
            ("https://ana@loja.exemplo/a", SensitiveData::EmailOrAccount),
            (
                "https://loja.exemplo/entrar;maria;Abc/xyz",
                SensitiveData::WhatLooksLikeACredential,
            ),
            (&in_the_path, SensitiveData::Token),
            ("API_KEY=/abc/xyz", SensitiveData::Token),
            ("https://loja.exemplo/a/11987654321", SensitiveData::Phone),
        ] {
            let report = report_from(&[line]);
            let kinds: Vec<&SensitiveData> = report.lines_to_check.keys().collect();
            assert_eq!(kinds, [&expected], "{line}");
            assert_eq!(report.lines_with(expected), [1], "{line}");
        }
    }

    #[test]
    fn a_model_in_the_place_of_a_password_is_not_reported() {
        for line in [
            "REDIS_URL=redis://:${REDIS_PASSWORD}@cache:6379/0",
            "REDIS_URL=redis://${REDIS_PASSWORD}@cache:6379/0",
            "DATABASE_URL=postgres://${DB_USER}:${DB_PASS}@db:5432/loja",
            "AMQP_URL=amqp://{{usuario}}:{{senha}}@fila:5672",
        ] {
            assert_eq!(report_from(&[line]).lines_to_check.len(), 0, "{line}");
        }
    }

    #[test]
    fn a_line_of_a_key_that_also_looks_like_a_credential_is_not_reported() {
        let body = "aB3/dE6gH9jK2mN5pQ8sT1vW4aB3/dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9jK2mN";
        let marks = ["BEGIN", "END"].map(|mark| format!("-----{mark} {}-----", "PRIVATE KEY"));
        let report = report_from(&[
            &format!("recon/chave.pem:1:{}", marks[0]),
            &format!("recon/chave.pem:2:{body}"),
            &format!("recon/chave.pem:3:{}", marks[1]),
        ]);
        assert_eq!(report.lines_with(SensitiveData::PrivateKey), [1]);
        assert_eq!(credentials_in(&report), [0; 0]);
    }

    #[test]
    fn a_line_with_two_kinds_of_data_has_only_the_most_serious_warning() {
        let token = "abc1".repeat(10);
        let key = format!("a -----BEGIN {}-----", "PRIVATE KEY");
        for (first, second, expected) in [
            (
                "a/529.982.247-25",
                "a?senha=Abc123",
                SensitiveData::Password,
            ),
            (
                "a/ana@loja.exemplo",
                "a/529.982.247-25",
                SensitiveData::Document,
            ),
            (&token, "a/ana@loja.exemplo", SensitiveData::EmailOrAccount),
            ("a/11987654321", &token, SensitiveData::Token),
            ("a/529.982.247-25", &key, SensitiveData::PrivateKey),
            ("a?senha=Abc123", &key, SensitiveData::Password),
        ] {
            for line in [
                format!("https://loja.exemplo/{first} https://loja.exemplo/{second}"),
                format!("https://loja.exemplo/{second} https://loja.exemplo/{first}"),
            ] {
                let report = report_from(&[&line]);
                let kinds: Vec<&SensitiveData> = report.lines_to_check.keys().collect();
                assert_eq!(kinds, [&expected], "{line}");
            }
        }
        for line in [
            "+5511999998888/Abc123".to_owned(),
            format!("https://loja.exemplo/{token};maria;Abc/xyz"),
        ] {
            assert_eq!(credentials_in(&report_from(&[&line])), [1], "{line}");
        }
    }

    #[test]
    fn a_line_with_a_token_and_a_password_is_reported_once_as_personal_data() {
        for line in [
            "https://loja.exemplo/abcdefghijklmnopqrstuvwxyzabcdefghij https://loja.exemplo/entrar?senha=Abc123",
            "https://loja.exemplo/entrar?senha=Abc123 https://loja.exemplo/abcdefghijklmnopqrstuvwxyzabcdefghij",
        ] {
            let report = report_from(&[line]);
            assert_eq!(personal_data_in(&report), [1], "{line}");
            assert_eq!(tokens_and_phones_in(&report), Vec::<usize>::new(), "{line}");
        }
    }

    #[test]
    fn the_address_of_the_target_is_not_personal_data() {
        let report = report_from(&[
            "https://192.168.1.100/painel",
            "http://192.168.10.25:8080/usuarios",
            "https://loja.exemplo/sobre",
        ]);
        assert_eq!(personal_data_in(&report), Vec::<usize>::new());
        assert_eq!(tokens_and_phones_in(&report), Vec::<usize>::new());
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
        let (lists, report) = read(&[
            "/admin/usuarios",
            "loja.exemplo/painel",
            "",
            "{\"url\":\"https://loja.exemplo/x\"}",
            "isto não é uma URL",
        ]);
        for name in ["admin", "usuarios", "painel"] {
            assert!(has(&lists.paths, name), "{name}");
        }
        assert_eq!((report.urls, report.lines_without_a_url), (3, 1));
    }

    fn sites(names: &[&str]) -> Vec<Site> {
        names.iter().filter_map(|name| Site::parse(name)).collect()
    }

    #[test]
    fn names_of_another_site_stay_out_and_its_passwords_are_still_reported() {
        let text = "https://loja.exemplo/pedidos?ordem=1\n\
                    https://api.loja.exemplo/clientes\n\
                    https://outro.exemplo/coleta?senha=Abc123\n\
                    https://minhaloja.exemplo/anuncios\n\
                    /painel\n";
        let mut usage = NameUsage::default();
        let report = count_names(
            text,
            LoneWord::IsAPath,
            &sites(&["loja.exemplo"]),
            &mut usage,
        );
        assert_eq!((report.urls, report.urls_of_other_sites), (5, 2));
        assert_eq!(report.paths_without_a_site, 1);
        assert_eq!(personal_data_in(&report), [3]);
        let lists = build_target_lists(usage, None);
        assert_eq!(lists.paths[..3], ["clientes", "painel", "pedidos"]);
        assert_eq!(lists.parameters, ["ordem"]);
        assert!(!has(&lists.paths, "coleta") && !has(&lists.paths, "anuncios"));
    }

    #[test]
    fn a_path_in_a_column_of_a_log_is_kept_as_one_without_a_site() {
        for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
            let mut usage = NameUsage::default();
            let report = count_names(
                "loja.exemplo;GET;/painel;200\n10.0.0.5|GET|/conta|200",
                lone_word,
                &sites(&["loja.exemplo"]),
                &mut usage,
            );
            let lists = build_target_lists(usage, None);
            assert_eq!(lists.paths, ["conta", "painel", "contas", "paineis"]);
            assert_eq!(
                (report.paths_without_a_site, report.urls_of_other_sites),
                (2, 0)
            );
        }
    }

    #[test]
    fn a_name_of_any_chosen_site_is_kept() {
        let text = "https://loja.exemplo/a\nhttps://blog.exemplo/b\nhttps://outro.exemplo/c\n";
        for (chosen, expected, others) in [
            (vec![], vec!["a", "b", "c"], 0),
            (vec!["loja.exemplo"], vec!["a"], 2),
            (vec!["loja.exemplo", "blog.exemplo"], vec!["a", "b"], 1),
        ] {
            let mut usage = NameUsage::default();
            let report = count_names(text, LoneWord::IsAPath, &sites(&chosen), &mut usage);
            assert_eq!(report.urls_of_other_sites, others, "{chosen:?}");
            assert_eq!(build_target_lists(usage, None).paths, expected);
        }
    }

    #[test]
    fn the_same_page_in_two_texts_counts_once_and_each_text_has_its_lines() {
        let mut usage = NameUsage::default();
        let mut read = |text| count_names(text, LoneWord::IsAPath, &[], &mut usage);
        let first = read("https://loja.exemplo/zebra\nhttps://loja.exemplo/zebra?senha=Abc123\n");
        let second = read(
            "https://loja.exemplo/zebra?senha=Abc123\n\
             https://loja.exemplo/abelha/a\nhttps://loja.exemplo/abelha/b\n",
        );
        assert_eq!(personal_data_in(&first), [2]);
        assert_eq!(personal_data_in(&second), [1]);
        assert_eq!(build_target_lists(usage, None).paths[0], "abelha");
    }

    #[test]
    fn the_limit_keeps_the_first_names_of_each_list() {
        let text = "https://loja.exemplo/a/painel?ordem=1&pagina=2&x=3\n\
                    https://loja.exemplo/b/painel?ordem=1\n";
        let lists_with = |limit: usize| {
            let mut usage = NameUsage::default();
            let _ = count_names(text, LoneWord::IsAPath, &[], &mut usage);
            build_target_lists(usage, NonZeroUsize::new(limit))
        };
        let all = lists_with(0);
        assert_eq!(all.paths, ["painel", "a", "b", "paineis"]);
        assert_eq!(all.parameters, ["ordem", "pagina", "x"]);
        assert_eq!(all.names_over_the_limit, 0);
        for (limit, over) in [(1, 5), (2, 3), (3, 1), (4, 0), (5, 0)] {
            let lists = lists_with(limit);
            assert_eq!(lists.paths, all.paths[..limit.min(4)], "{limit}");
            assert_eq!(lists.parameters, all.parameters[..limit.min(3)], "{limit}");
            assert_eq!(lists.names_over_the_limit, over, "{limit}");
        }
    }

    const PIECES_OF_A_LINE: [&str; 44] = [
        "https://loja.exemplo",
        "http://intranet:8080",
        "loja.exemplo",
        "/entrar",
        "/pedidos/novo",
        "/login.php",
        "maria",
        "ana.silva",
        "LOJA/maria",
        "maria@loja.exemplo",
        "52998224725",
        "123456",
        "12",
        "Abc123",
        "Abc1/xyz",
        "Abc)123",
        "flamengo",
        ":",
        ":",
        ":",
        ";",
        "|",
        ",",
        " ",
        "@",
        "@10.0.0.5",
        "?senha=",
        "&senha=",
        "?u=",
        "&pagina=1",
        "=",
        "DB_PASSWORD=",
        "API_KEY=",
        "LOGIN_URL=",
        "mysql://root:",
        "https://ana:",
        "recon/a.txt:",
        "web/app.js:12:",
        "ERROR:",
        "\"",
        "'",
        "/",
        "#",
        "%2F",
    ];

    #[test]
    fn the_screen_of_a_tool_is_read_from_a_file_and_from_a_folder() {
        for line in [
            "painel               (Status: 302) [Size: 355] [--> /entrar]",
            "recon/gobuster.txt:15:painel               (Status: 200)",
            "recon/gobuster.txt-15-painel               (Status: 200)",
            "|   /painel/: Possible admin folder",
            "|_/admin/ /painel/ /intranet/notas",
            "+ OSVDB-3092: /painel/: This might be interesting...",
            "[DATA] attacking http-post-form://loja.exemplo:80/conta/painel:a=^USER^&b=^PASS^:F=erro",
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let paths = read_as(lone_word, line).0.paths;
                assert!(paths.iter().any(|path| path == "painel"), "{line}");
            }
        }
    }

    #[test]
    fn the_report_of_an_xml_of_nmap_has_the_lines_of_the_file() {
        let text = concat!(
            "<nmaprun>\n",
            r#"<script id="http-enum" output="&#xa;  /a?senha=Abc123: Pasta&#xa;  /b?senha=Abc123: Pasta"/>"#,
            r#"<script id="http-ls" output="&#xa;  /c/529.982.247-25/: Pasta"/>"#,
            "\n</nmaprun>\n",
        );
        let (lists, report) = read_as(LoneWord::IsIgnored, text);
        assert_eq!(lists.paths, ["a", "b", "c"]);
        assert_eq!(report.lines_with(SensitiveData::Password), [2]);
        assert_eq!(report.lines_with(SensitiveData::Document), [2]);
        assert_eq!(report.lines_without_a_url, 2);
    }

    #[test]
    fn only_a_word_that_ffuf_does_not_explain_is_left_out() {
        let result = "[Status: 200, Size: 12, Words: 1, Lines: 1, Duration: 1ms]";
        for (word, left_out) in [("painel", 1), ("/painel", 0), ("http://loja.exemplo/a", 0)] {
            let line = format!("{word}                  {result}");
            let report = read_as(LoneWord::IsAPath, &line).1;
            assert_eq!(report.words_left_out_of_ffuf, left_out, "{line}");
        }
    }

    #[test]
    fn a_variable_is_read_like_the_site_in_its_place() {
        for rest in [
            "/api/{{id}}/pedidos?pagina=1",
            "/entrar?senha=Abc123",
            "/entrar/maria:Abc1/xyz",
            "/clientes/529.982.247-25",
        ] {
            for before in ["\"raw\": \"", "GET ", "url: "] {
                let [with_a_variable, with_a_site] = ["{{baseUrl}}", "https://loja.exemplo"]
                    .map(|site| read_as(LoneWord::IsIgnored, &format!("{before}{site}{rest}")));
                assert_eq!(with_a_variable.0, with_a_site.0, "{before}{rest}");
                assert_eq!(
                    with_a_variable.1.lines_to_check, with_a_site.1.lines_to_check,
                    "{before}{rest}"
                );
                assert_eq!(with_a_variable.1.paths_without_a_site, 1);
            }
        }
        for site in [
            "https://{{sub}}.loja.exemplo",
            "{{proto}}://{{sub}}.loja.exemplo:{{porta}}",
            "https://{sub}.loja.exemplo",
            "https://${sub}.loja.exemplo",
        ] {
            let line = format!("GET {site}/entrar/maria:Abc123");
            let (lists, report) = read_as(LoneWord::IsIgnored, &line);
            assert_eq!(lists.paths, ["entrar"], "{line}");
            assert_eq!(
                report.lines_with(SensitiveData::WhatLooksLikeACredential),
                [1],
                "{line}"
            );
        }
    }

    #[test]
    fn a_parameter_of_a_route_goes_to_the_list_of_parameters() {
        for line in [
            "/pedidos/:id/notas",
            "/pedidos/<int:id>/notas",
            "https://loja.exemplo/pedidos/{id}/notas",
            "GET {{baseUrl}}/pedidos/{{ id }}/notas",
        ] {
            let lists = lists_from(&[line]);
            assert_eq!(lists.paths, ["notas", "pedidos"], "{line}");
            assert_eq!(lists.parameters, ["id"], "{line}");
        }
        for line in ["$base/pedidos", "${base}/pedidos", "[Ana](/pedidos/2)"] {
            let lists = lists_from(&[line]);
            assert_eq!(lists.paths, ["pedidos"], "{line}");
            assert_eq!(lists.parameters, Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn a_mark_that_is_not_in_a_route_gives_no_name() {
        for line in [
            "[package]",
            "$ensure",
            ":root",
            "${SRC}/$OUT",
            "{{ pagina }}/{{ total }}",
            "[Entrar](/{id})",
            "$base/{{SAIDA}}.png",
            "https://loja.exemplo/FUZZ?FUZZ=1",
            "https://loja.exemplo/:foto.png",
            "https://schema.getpostman.com/json/collection/v2.1.0/collection.json",
            "https://equipe.postman.co/workspace/Loja?action=share",
            "https://www.postman.com./explore",
        ] {
            assert_eq!(lists_from(&[line]), TargetLists::default(), "{line}");
        }
        assert_eq!(
            lists_from(&["https://naopostman.com/conta"]).paths,
            ["conta", "contas"]
        );
    }

    #[test]
    fn a_secret_in_an_address_of_postman_is_still_reported() {
        for (line, data) in [
            (
                "https://api.postman.com/collections/1?access_key=abc1abc1abc1abc1abc1abc1abc1abc1abc1abc1",
                SensitiveData::Token,
            ),
            (
                "https://equipe.postman.co/entrar?senha=Abc123",
                SensitiveData::Password,
            ),
        ] {
            let (lists, report) = read(&[line]);
            assert_eq!(lists, TargetLists::default(), "{line}");
            assert_eq!(report.lines_with(data), [1], "{line}");
        }
    }

    #[test]
    fn a_variable_in_place_of_the_site_enters_with_the_host() {
        let sites = [Site::parse("loja.exemplo").unwrap()];
        for site in [
            "{{baseUrl}}",
            "https://{{host}}",
            "http://{{host}}:{{port}}",
        ] {
            let mut usage = NameUsage::default();
            let line = format!("GET {site}/pedidos/{{{{id}}}}");
            let report = count_names(&line, LoneWord::IsIgnored, &sites, &mut usage);
            assert_eq!(report.urls_of_other_sites, 0, "{line}");
            assert_eq!(build_target_lists(usage, None).paths, ["pedidos"], "{line}");
        }
        for site in [
            "https://outra.exemplo{{path}}",
            "https://{{sub}}.outra.exemplo",
        ] {
            let mut usage = NameUsage::default();
            let line = format!("GET {site}/pedidos");
            let report = count_names(&line, LoneWord::IsIgnored, &sites, &mut usage);
            assert_eq!(report.urls_of_other_sites, 1, "{line}");
            assert_eq!(
                build_target_lists(usage, None),
                TargetLists::default(),
                "{line}"
            );
        }
    }

    #[test]
    fn a_form_of_hydra_only_with_marks_is_not_reported() {
        let attack = "[DATA] attacking http-post-form://loja.exemplo:80/entrar:usuario=^USER^";
        for (value, warnings) in [("^PASS^", vec![]), ("Abc123", vec![1])] {
            let line = format!("{attack}&senha={value}:F=erro");
            let (lists, report) = read(&[&line]);
            assert!(lists.paths.iter().any(|path| path == "entrar"));
            assert_eq!(lists.parameters, ["senha", "usuario"]);
            assert_eq!(personal_data_in(&report), warnings, "{line}");
        }
    }

    #[test]
    fn a_letter_written_as_bytes_by_nmap_is_read_like_the_letter() {
        for (escaped, plain) in [
            (r"/usu\xC3\xA1rios/", "/usuários/"),
            (r"/entrar?senha=\xC3\xA7Abc1/xyz", "/entrar?senha=çAbc1/xyz"),
        ] {
            let read = |path: &str| read_as(LoneWord::IsIgnored, &format!("|   {path}: Pasta"));
            assert_eq!(read(escaped), read(plain), "{escaped}");
            assert_ne!(read(plain).0.paths, Vec::<String>::new());
        }
    }

    #[test]
    fn a_letter_written_as_bytes_in_a_log_is_read_like_the_letter() {
        for (escaped, plain) in [
            (r"/servi\xC3\xA7os/lista", "/serviços/lista"),
            (r"/servi\xe7os/lista", "/serviços/lista"),
            (
                r"/a?cidade=S\xC3\xA3o&senha=Abc123",
                "/a?cidade=São&senha=Abc123",
            ),
            (
                r"/a?nome=\xC3\x89der&cpf=529.982.247-25",
                "/a?nome=Éder&cpf=529.982.247-25",
            ),
            (
                r"/login/maria.silva:cora\xC3\xA7ao2024",
                "/login/maria.silva:coraçao2024",
            ),
            (r"/n\xB0/lista?senha=Abc123", "/n°/lista?senha=Abc123"),
            (r"/login/jo\xE3o:Abc123", "/login/joão:Abc123"),
        ] {
            for line in [
                "127.0.0.1 - - \"GET {} HTTP/1.1\" 200 2",
                "127.0.0.1|GET|{}|200",
            ] {
                let read = |path: &str| read_as(LoneWord::IsIgnored, &line.replace("{}", path));
                assert_eq!(read(escaped), read(plain), "{escaped}");
                assert_ne!(read(plain).0.paths, Vec::<String>::new());
            }
        }
    }

    #[test]
    fn a_word_in_the_rules_of_nmap_does_not_hide_the_others() {
        let text = "| http-robots.txt: 4 disallowed entries \n|_/painel/ admin /conta/ index.php\n";
        for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
            let paths = read_as(lone_word, text).0.paths;
            for name in ["painel", "admin", "conta", "index.php"] {
                assert!(paths.iter().any(|path| path == name), "{name}");
            }
        }
    }

    #[test]
    fn a_lone_word_in_a_message_of_burp_is_not_a_path() {
        let text = "vendas\n<request base64=\"false\"><![CDATA[POST /conta HTTP/1.1\n\n\
                    --Limite\nContent-Disposition: form-data; name=\"nome\"\n\n\
                    maria\n--Limite--]]></request>\nrelatorios\n";
        for (lone_word, expected) in [
            (LoneWord::IsAPath, vec!["conta", "relatorios", "vendas"]),
            (LoneWord::IsIgnored, vec!["conta"]),
        ] {
            let paths = read_as(lone_word, text).0.paths;
            assert_eq!(paths[..expected.len()], expected);
            for name in ["maria", "--Limite", "--Limite--"] {
                assert!(!paths.iter().any(|path| path == name), "{name}");
            }
        }
    }

    #[test]
    fn a_wordlist_in_a_folder_is_not_read() {
        let (lists, _) = read_as(
            LoneWord::IsIgnored,
            "admin\npainel\nconta/entrar\nlogin.php\n",
        );
        assert_eq!(lists.paths, Vec::<String>::new());
    }

    #[test]
    fn a_password_in_a_colored_output_is_reported() {
        for line in [
            "\x1b[32mhttps://loja.exemplo/area?senha=Abc123\x1b[0m",
            "\x1b[35mrecon/.env\x1b[m\x1b[36m:\x1b[m\x1b[32m3\x1b[m\x1b[36m:\x1b[mDB_\x1b[1;31mPASSWORD\x1b[m=Abc123",
            "\x1b[2K\x1b[1Grecon/.env:3:DB_PASSWORD=Abc123",
            r#"{"log":"\u001b[1G\u001b[0Krecon/.env:3:DB_PASSWORD=Abc123\n"}"#,
            "Dec 31 10:20:30 web loja[812]: #033[32mhttps://loja.exemplo/area?senha=Abc123#033[0m",
            r#"{"log":"\u001b[32mhttps://loja.exemplo/area?senha=Abc123\u001b[0m\n"}"#,
        ] {
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let report = read_as(lone_word, line).1;
                assert_eq!(personal_data_in(&report), [1], "{line:?}");
            }
        }
    }

    #[test]
    fn a_password_beside_a_colored_user_never_reaches_the_list() {
        let line = "https://loja.exemplo/area;\x1b[01;31m\x1b[Kmaria\x1b[m\x1b[K;Abc/xyz";
        for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
            let (lists, report) = read_as(lone_word, line);
            assert!(!lists.paths.iter().any(|path| path == "xyz"));
            assert_eq!(credentials_in(&report), [1]);
        }
    }

    proptest::proptest! {
        #[test]
        fn the_colors_of_a_terminal_do_not_change_what_is_read(
            pieces in proptest::collection::vec(
                proptest::sample::select(PIECES_OF_A_LINE.to_vec()),
                1..10,
            ),
            color in proptest::sample::select(vec!["\x1b[1;31m\x1b[K", "\x1b[m", r"\u001b[32m"]),
        ) {
            let colored: String = pieces.iter().flat_map(|piece| [color, piece]).collect();
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (lists, report) = read_as(lone_word, &pieces.concat());
                let (colored_lists, colored_report) = read_as(lone_word, &colored);
                proptest::prop_assert_eq!(colored_lists.paths, lists.paths);
                proptest::prop_assert_eq!(colored_lists.parameters, lists.parameters);
                proptest::prop_assert_eq!(colored_report.lines_to_check, report.lines_to_check);
            }
        }

        #[test]
        fn a_secret_never_reaches_the_list(
            first in "[A-Z][a-z]{3,5}",
            second in "[a-z]{4,6}",
            sign in proptest::sample::select(vec!["/", "$1/", "&d/", "(1)/", "%/", "@2/", "+/"]),
            shape in 0_usize..10,
        ) {
            let secret = format!("{first}{sign}{second}");
            let line = [
                format!("DB_PASSWORD={secret};"),
                format!("DB_PASSWORD=={secret}"),
                format!("recon/a.sh:3:DB_PASSWORD={secret}"),
                format!("https://loja.exemplo/b;maria;{secret}"),
                format!("https://loja.exemplo/b|maria|{secret}"),
                format!("https://loja.exemplo/b:LOJA/maria:{secret}"),
                format!("mysql://root:{secret}@10.0.0.5"),
                format!("API_KEY=/{secret}"),
                format!("https://loja.exemplo/b,maria,{secret}"),
                format!("https://loja.exemplo/b::1{secret}"),
            ][shape].clone();
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                for name in read_as(lone_word, &line).0.paths {
                    proptest::prop_assert!(
                        !name.contains(&first) && !name.contains(&second),
                        "{line} {name}"
                    );
                }
            }
        }

        #[test]
        fn the_lock_never_adds_a_name_nor_hides_what_it_takes(
            pieces in proptest::collection::vec(
                proptest::sample::select(PIECES_OF_A_LINE.to_vec()),
                1..10,
            ),
        ) {
            let line = pieces.concat();
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let urls = find_urls(&line, lone_word);
                let every_name: HashSet<String> = urls
                    .iter()
                    .flat_map(|found| clean_names_in(&found.url))
                    .map(|(_, name)| name)
                    .collect();
                let mut usage = NameUsage::default();
                let report = count_names(&line, lone_word, &[], &mut usage);
                let names: HashSet<String> =
                    usage.paths.into_keys().chain(usage.parameters.into_keys()).collect();
                proptest::prop_assert!(names.is_subset(&every_name), "{line} {names:?}");
                let warning = report.lines_to_check.keys().max().copied();
                let warning_of_the_urls = urls.iter().filter_map(what_to_check).max();
                proptest::prop_assert!(warning >= warning_of_the_urls, "{line}");
                proptest::prop_assert!(
                    names.len() == every_name.len() || warning.is_some(),
                    "{line} perdeu {:?}",
                    every_name.difference(&names)
                );
            }
        }

        #[test]
        fn every_path_can_be_appended_to_a_url(text in "(https?://a\\.b/)?\\PC{0,60}") {
            for name in lists_from(&[&text]).paths {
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
            let lists = lists_from(&[&format!(
                "https://loja.exemplo/{prefix}{number}/{prefix}-{number}.pdf?{prefix}{number}=1"
            )]);
            proptest::prop_assert!(lists.paths.is_empty(), "{:?}", lists.paths);
            proptest::prop_assert!(lists.parameters.is_empty(), "{:?}", lists.parameters);
        }
    }

    fn key_file(kind: &str, line_start: &str, line_end: &str) -> String {
        let body = "/Abc/xyz+D3f0uVw".repeat(4);
        [
            "https://loja.exemplo/antes".to_owned(),
            format!("{line_start}-----BEGIN {kind}-----{line_end}"),
            format!("{line_start}{body}{line_end}"),
            format!("{line_start}{body}{line_end}"),
            format!("{line_start}/Ghi/jkl=={line_end}"),
            format!("{line_start}-----END {kind}-----{line_end}"),
            "https://loja.exemplo/depois".to_owned(),
        ]
        .join("\n")
    }

    #[test]
    fn a_piece_of_a_private_key_never_reaches_the_list() {
        for (line_start, line_end) in [
            ("", ""),
            ("    ", "\r"),
            ("+", ""),
            ("< ", ""),
            ("'", "\\n',"),
            ("notas.txt:", ""),
            ("notas.txt:12:", ""),
            ("/home/ana/id_rsa-", ""),
            ("     2\t", ""),
            ("2026-12-28 10:00:01 ", ""),
        ] {
            for kind in ["RSA PRIVATE KEY", "PRIVATE KEY", "PGP PRIVATE KEY BLOCK"] {
                let whole = key_file(kind, line_start, line_end);
                let cut: Vec<&str> = whole
                    .lines()
                    .filter(|line| !line.contains("-END "))
                    .collect();
                for text in [&whole, &cut.join("\n")] {
                    for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                        let (lists, report) = read_as(lone_word, text);
                        let names = lists.paths.join(" ").to_lowercase();
                        for piece in ["abc", "xyz", "d3f0uvw", "ghi", "jkl"] {
                            assert!(!names.contains(piece), "{piece} em {text}");
                        }
                        assert!(names.contains("antes") && names.contains("depois"));
                        assert_eq!(personal_data_in(&report), [2], "{text}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_list_of_paths_after_a_quoted_mark_is_read() {
        for kind in ["CERTIFICATE", "PRIVATE KEY"] {
            let text = format!(
                "a.pem:1:-----BEGIN {kind}-----\n/api/clientes/listar\n/api/clientes/editar\n/Conta"
            );
            let (lists, _) = read_as(LoneWord::IsIgnored, &text);
            for name in ["listar", "editar", "Conta"] {
                assert!(has(&lists.paths, name), "{kind} {name}");
            }
        }
    }

    const LINE_OF_A_KEY: &str = "aB3/dE6gH9jK2mN5pQ8sT1vW4aB3/dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9jK2mN";

    fn names_and_warnings(
        lone_word: LoneWord,
        text: &str,
    ) -> (Vec<String>, Vec<usize>, Vec<usize>) {
        let (lists, report) = read_as(lone_word, text);
        (
            lists.paths,
            personal_data_in(&report),
            tokens_and_phones_in(&report),
        )
    }

    #[test]
    fn a_piece_of_a_putty_key_never_reaches_the_list() {
        for (line_start, line_end) in [("", ""), ("", "\r"), ("    ", ""), ("a.ppk:9:", "")] {
            let text = [
                "PuTTY-User-Key-File-3: ssh-rsa",
                "Encryption: none",
                "Public-Lines: 2",
                LINE_OF_A_KEY,
                "/aB3/dE6gH9=",
                "Private-Lines: 2",
                LINE_OF_A_KEY,
                "/abc/def/ghi",
                "Private-MAC: 0123456789abcdef",
                "/entrar",
            ]
            .map(|line| format!("{line_start}{line}{line_end}"))
            .join("\n");
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (names, keys, tokens) = names_and_warnings(lone_word, &text);
                assert!(has(&names, "entrar") || line_start == "a.ppk:9:", "{text}");
                for piece in ["aB3", "abc", "def", "ghi"] {
                    assert!(!has(&names, piece), "{piece} em {text}");
                }
                assert_eq!(keys, [6], "{text}");
                assert_eq!(tokens, Vec::<usize>::new(), "{text}");
            }
        }
    }

    #[test]
    fn the_end_of_a_private_key_without_its_start_is_reported() {
        let end = format!("-----END {}-----", "RSA PRIVATE KEY");
        for line_start in ["", "    ", "recon/id_rsa-9-"] {
            let text = [
                "/entrar",
                LINE_OF_A_KEY,
                LINE_OF_A_KEY,
                "/aB3/dE6gH9=",
                &end,
                "/sair",
            ]
            .map(|line| format!("{line_start}{line}"))
            .join("\n");
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (names, keys, _) = names_and_warnings(lone_word, &text);
                assert!(!has(&names, "aB3") && !has(&names, "dE6"), "{text}");
                assert_eq!(keys, [5], "{text}");
            }
        }
        let (names, keys, _) = names_and_warnings(LoneWord::IsAPath, &format!("/entrar\n{end}"));
        assert!(has(&names, "entrar") && keys.is_empty());
    }

    #[test]
    fn an_end_quoted_after_a_key_is_not_reported() {
        let end = format!("-----END {}-----", "PRIVATE KEY");
        let text = [LINE_OF_A_KEY, &end, "/entrar", &end].join("\n");
        let (names, keys, _) = names_and_warnings(LoneWord::IsAPath, &text);
        assert!(has(&names, "entrar"));
        assert_eq!(keys, [2]);
    }

    #[test]
    fn an_end_that_is_only_quoted_hides_nothing() {
        for kind in ["CERTIFICATE", "PRIVATE KEY"] {
            let text = format!(
                "https://loja.exemplo/entrar\nGET /pedidos HTTP/1.1\nsplit(\"-----END {kind}-----\")\n/sair"
            );
            for lone_word in [LoneWord::IsAPath, LoneWord::IsIgnored] {
                let (names, keys, tokens) = names_and_warnings(lone_word, &text);
                for name in ["entrar", "pedidos", "sair"] {
                    assert!(has(&names, name), "{name} em {text}");
                }
                assert_eq!((keys, tokens), (vec![], vec![]), "{text}");
            }
        }
    }

    #[test]
    fn a_line_of_base64_without_any_mark_gives_no_names() {
        let with_a_word = "aB3/word/dE6gH9jK2mN5pQ8sT1vW4aB3/dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9";
        let text = [
            "/entrar",
            with_a_word,
            LINE_OF_A_KEY,
            with_a_word,
            "aB3/dE6gH9=",
            "/sair",
        ];
        let (names, keys, tokens) = names_and_warnings(LoneWord::IsAPath, &text.join("\n"));
        assert!(has(&names, "entrar") && has(&names, "sair"));
        assert!(!has(&names, "aB3") && !has(&names, "word") && !has(&names, "dE6"));
        assert_eq!((keys, tokens), (vec![], vec![2, 3, 4, 5]));
        let without_names = LINE_OF_A_KEY.replace('/', "+");
        let (names, _, tokens) = names_and_warnings(LoneWord::IsIgnored, &without_names);
        assert_eq!((names, tokens), (vec![], vec![]));
        let long = "/api/clientes/aB3dE6gH9jK2mN5pQ8sT1vW4aB3dE6gH9jK2mN5pQ8sT1vW4aB3/listar";
        let (names, ..) = names_and_warnings(LoneWord::IsAPath, long);
        for name in ["api", "clientes", "listar"] {
            assert!(has(&names, name), "{name}");
        }
    }

    #[test]
    fn a_line_without_marks_does_not_change_the_lines_of_a_key_near_it() {
        let whole = key_file("PRIVATE KEY", "", "").replace("/Abc/xyz+D3f0uVw", "/aB3/dE6gH9jK2mN");
        for (text, expected) in [
            (
                format!("Private-Lines: 1\n{LINE_OF_A_KEY}\n{LINE_OF_A_KEY}"),
                vec![3],
            ),
            (format!("{LINE_OF_A_KEY}\n/entrar\n{whole}"), vec![1]),
        ] {
            let (_, _, tokens) = names_and_warnings(LoneWord::IsAPath, &text);
            assert_eq!(tokens, expected, "{text}");
        }
    }

    #[test]
    fn a_public_key_gives_no_names_and_is_not_reported() {
        for kind in ["CERTIFICATE", "PUBLIC KEY"] {
            let (lists, report) = read_as(LoneWord::IsAPath, &key_file(kind, "", ""));
            assert_eq!(lists.paths, ["antes", "depois"]);
            assert_eq!(
                report,
                TextReport {
                    urls: 2,
                    lines_without_a_url: 5,
                    ..TextReport::default()
                }
            );
        }
    }

    #[test]
    fn a_private_key_in_one_line_is_reported() {
        let key = key_file("PRIVATE KEY", "", "");
        let key: Vec<&str> = key.lines().skip(1).take(5).collect();
        for line in [
            format!("{{\"private_key\": \"{}\"}}", key.join("\\n")),
            format!("TLS={}", key.join(" ")),
        ] {
            let (lists, report) = read(&[&line, "/entrar"]);
            assert_eq!(lists.paths, ["entrar"], "{line}");
            assert_eq!(personal_data_in(&report), [1], "{line}");
        }
    }

    #[test]
    fn a_password_below_a_cut_key_is_still_reported() {
        for kind in ["CERTIFICATE", "PRIVATE KEY"] {
            for line in [
                "DB_PASSWORD=Abc123",
                "loja.exemplo/entrar:maria:Abc123",
                "mysql://root:Abc/xyz@10.0.0.5/Loja",
                "$senha = /Ab1/Cd2;",
            ] {
                let body = "/Abc/xyz+D3f0uVw".repeat(4);
                let text = format!("-----BEGIN {kind}-----\n{body}\n{line}\n/fim");
                let (_, report) = read_as(LoneWord::IsAPath, &text);
                let lines = personal_data_in(&report);
                assert!(lines.ends_with(&[3]), "{kind} {line}");
            }
        }
    }

    #[test]
    fn a_password_inside_a_key_is_reported_and_a_token_is_not() {
        let kind = "PRIVATE KEY";
        let body = "aB3dE6gH9jK2mN5pQ8sT1vW4".repeat(2);
        let password = "$senha = /Ab1/Cd2;";
        let text = format!("-----BEGIN {kind}-----\n{body}\n{password}\n-----END {kind}-----");
        let (lists, report) = read_as(LoneWord::IsAPath, &text);
        assert_eq!(lists.paths, Vec::<String>::new());
        assert_eq!(personal_data_in(&report), [1, 3]);
        assert_eq!(tokens_and_phones_in(&report), Vec::<usize>::new());
    }

    #[test]
    fn a_line_with_a_token_after_a_quoted_mark_is_read() {
        let code = "aB3dE6gH9jK2mN5pQ8sT1vW4";
        for line in [
            format!("GET /convite/{code}/aceitar 200"),
            format!("/convite/{code}/aceitar"),
            format!("POST /convite/aceitar?token={code}.{code}"),
        ] {
            let text = format!("a.md:3:-----BEGIN {}-----\n{line}", "PRIVATE KEY");
            let (lists, report) = read_as(LoneWord::IsAPath, &text);
            let (expected_lists, expected_report) = read_as(LoneWord::IsAPath, &line);
            for name in expected_lists.paths {
                assert!(has(&lists.paths, &name), "{name} em {line}");
            }
            assert_eq!(
                tokens_and_phones_in(&report).len(),
                tokens_and_phones_in(&expected_report).len(),
                "{line}"
            );
        }
    }

    #[test]
    fn a_private_key_sent_in_a_form_is_reported_as_a_key() {
        let kind = "PRIVATE KEY";
        let (_, report) = read(&[
            "Content-Disposition: form-data; name=\"private_key\"",
            "",
            &format!("-----BEGIN {kind}-----"),
        ]);
        assert_eq!(personal_data_in(&report), [3]);
        assert_eq!(tokens_and_phones_in(&report), Vec::<usize>::new());
    }
}
