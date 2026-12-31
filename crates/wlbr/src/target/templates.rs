use std::borrow::Cow;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::target::CAMEL_CASE_BOUNDARY;
use crate::target::urls::{HOST_OF_A_VARIABLE, REQUEST_METHODS};

const START_OF_A_VARIABLE: &str = "{{";
const END_OF_A_VARIABLE: &str = "}}";
const NAME_OF_A_PART: &str = "variable";
const VARIABLE: &str = r"\{\{[^{}]+\}\}";
const VARIABLE_IN_A_SITE: &str = r"(?:\{\{[^{}]+\}\}|\$?\{[^{}]+\})";
const ADDRESS_OF_POSTMAN: &str = "\"raw\"";
const SIGNS_AFTER_A_ROUTE: &str = r#"['"`),]"#;
const WORDS_OF_AN_ADDRESS: [&str; 2] = ["uri", "url"];
const LAST_WORDS_OF_A_SITE: [&str; 7] = [
    "api", "domain", "dominio", "endpoint", "host", "hostname", "site",
];
const TYPES_OF_A_PARAMETER: &str = "alpha|any|bool|date|datetime|decimal|double|float|guid|int|long|number|path|regex|slug|str|string|uuid";
const PATHS_WITH_A_DOLLAR_SIGN: [&str; 54] = [
    "$about",
    "$all",
    "$apply",
    "$batch",
    "$closure",
    "$convert",
    "$count",
    "$crossjoin",
    "$defaultview",
    "$delta",
    "$discovery",
    "$document",
    "$each",
    "$entity",
    "$evaluate",
    "$everything",
    "$expand",
    "$export",
    "$file",
    "$filter",
    "$first",
    "$graphql",
    "$help",
    "$icon",
    "$import",
    "$links",
    "$logs",
    "$lookup",
    "$match",
    "$meta",
    "$metadata",
    "$populate",
    "$query",
    "$ref",
    "$root",
    "$rpc",
    "$searchdomain",
    "$snapshot",
    "$stapler",
    "$stats",
    "$status",
    "$submit",
    "$subsumes",
    "$summary",
    "$translate",
    "$transform",
    "$users",
    "$validate",
    "$value",
    "$versions",
    "$view",
    "$views",
    "$web",
    "$zip",
];

static SPACES_IN_A_ROUTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/\{\{\s*([^{}\s]+)\s*\}\}").unwrap());
static SCHEME_IN_A_VARIABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("{VARIABLE}://")).unwrap());
static ADDRESS_WITHOUT_A_SCHEME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"({ADDRESS_OF_POSTMAN}\s*:\s*")((?:localhost|[\w-]+(?:\.[\w-]+)+)(?::[0-9]+|:{VARIABLE})?[/?])"#
    ))
    .unwrap()
});
static VARIABLE_WITHOUT_A_SCHEME: LazyLock<Regex> = LazyLock::new(|| {
    let port = format!("(?::(?:[0-9]+|{VARIABLE}))?");
    let methods = REQUEST_METHODS.join("|");
    let before = format!(
        r#"["']?\b(?i:endpoint|raw|uri|url)["']?\s*[:=]\s*["'`]?|\b(?:{methods})\s+["'`]?"#
    );
    Regex::new(&format!(
        r#"(?x)
        (?<start> {before} ) (?<site> {VARIABLE} (?: {VARIABLE} | \.{VARIABLE} | \.\w[\w-]* )* {port} )
          (?<rest> [/?] )
        | (?<start_of_glued> {before} ) (?<glued_site> (?:{VARIABLE})+ {port} )
          (?<glued> (?: v[0-9][0-9.]* | [A-Za-z][\w-]* ) (?: [/?"'\s] | $ ) )
        | (?<start_of_line> ^\s*["'`]? ) (?<site_with_a_domain> {VARIABLE} (?: \.?{VARIABLE} )* (?: \.\w[\w-]* ){{2,}} {port} )
          (?<rest_of_line> [/?] )
        | (?<start_of_named> ^ | [\s"'`(=>,;|\[] ) (?<name> {VARIABLE} (?: \.?{VARIABLE} )* ) (?<port> {port} )
          (?<rest_of_named> [/?] )
        "#
    ))
    .unwrap()
});
static PORT_IN_A_VARIABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"((?i:https?|wss?)://(?:[\w.-]|{VARIABLE_IN_A_SITE})+):{VARIABLE_IN_A_SITE}([/?"'`\s]|$)"#
    ))
    .unwrap()
});
static SITE_WITH_A_VARIABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"((?i:https?|wss?)://)([\w.-]*{VARIABLE_IN_A_SITE}(?:[\w.-]|{VARIABLE_IN_A_SITE})*)([/?"'`\s]|:[0-9]|$)"#
    ))
    .unwrap()
});
static LAST_VARIABLES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("(?:{VARIABLE_IN_A_SITE})+$")).unwrap());
static PART_OF_A_SITE: LazyLock<Regex> = LazyLock::new(|| Regex::new(VARIABLE_IN_A_SITE).unwrap());
static MARKED_SEGMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?x) ^(?:
            : (?<colon> [A-Za-z_]\w* (?: -\w+ )* ) (?: [*+?] | \.[A-Za-z]\w* )?
              (?: {SIGNS_AFTER_A_ROUTE}+ :? )?
            | \$ (?<dollar> [A-Za-z_]\w* ) (?: {SIGNS_AFTER_A_ROUTE}+ :? )?
            | (?: \$?\{{\$? | \{{\{{ | \[{{1,2}}(?:\.\.\.)? | < (?: (?:{TYPES_OF_A_PARAMETER}) : )? )
              (?: [A-Za-z_]\w*\. )* (?<inside> [A-Za-z_][\w-]* )
              (?: : (?: (?:{TYPES_OF_A_PARAMETER}) | [\[\\(.^] [^{{}}]* ) | [?*] )?
              (?: \}}{{1,2}} | \]{{1,2}} | > ) (?: \.[A-Za-z]\w* )? {SIGNS_AFTER_A_ROUTE}* :?
        )$"
    ))
    .unwrap()
});
static WORD_OF_A_FUZZER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[^A-Za-z])FUZ[0-9]?Z(?:[^A-Za-z]|$)").unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentOfARoute<'a> {
    Name,
    Parameter(&'a str),
    Variable,
}

pub fn with_a_site_in_place_of_a_variable(line: &str) -> Cow<'_, str> {
    if !line.contains('{') && !line.contains(ADDRESS_OF_POSTMAN) {
        return Cow::Borrowed(line);
    }
    let line = SPACES_IN_A_ROUTE.replace_all(line, "/{{$1}}");
    let line = SCHEME_IN_A_VARIABLE.replace_all(&line, "http://");
    let line = ADDRESS_WITHOUT_A_SCHEME.replace_all(&line, "${1}http://$2");
    let line = VARIABLE_WITHOUT_A_SCHEME.replace_all(&line, with_a_scheme);
    let line = PORT_IN_A_VARIABLE.replace_all(&line, "$1$2");
    let line = SITE_WITH_A_VARIABLE.replace_all(&line, |parts: &Captures| {
        format!("{}{}{}", &parts[1], without_variables(&parts[2]), &parts[3])
    });
    Cow::Owned(line.into_owned())
}

fn without_variables(site: &str) -> Cow<'_, str> {
    let start = LAST_VARIABLES
        .find(site)
        .map_or(site, |last| &site[..last.start()]);
    let last_part = start.rsplit('.').next().unwrap_or_default();
    let has_a_domain =
        start.contains('.') && last_part.contains(char::is_alphabetic) && !last_part.ends_with('-');
    if has_a_domain {
        PART_OF_A_SITE.replace_all(start, NAME_OF_A_PART)
    } else {
        Cow::Borrowed(HOST_OF_A_VARIABLE)
    }
}

fn with_a_scheme(parts: &Captures) -> String {
    if let Some(name) = parts.name("name") {
        if !is_of_a_site(name.as_str()) {
            return parts[0].to_owned();
        }
        return format!(
            "{}http://{}{}{}",
            &parts["start_of_named"],
            name.as_str(),
            &parts["port"],
            &parts["rest_of_named"]
        );
    }
    if let Some(site) = parts.name("site_with_a_domain") {
        let (start, rest) = (&parts["start_of_line"], &parts["rest_of_line"]);
        return format!("{start}http://{}{rest}", site.as_str());
    }
    if let Some(glued) = parts.name("glued") {
        let (start, site) = (&parts["start_of_glued"], &parts["glued_site"]);
        return format!("{start}http://{site}/{}", glued.as_str());
    }
    format!(
        "{}http://{}{}",
        &parts["start"], &parts["site"], &parts["rest"]
    )
}

fn is_of_a_site(variables: &str) -> bool {
    variables.split(END_OF_A_VARIABLE).any(|variable| {
        let name = CAMEL_CASE_BOUNDARY
            .replace_all(variable, "${1}_${2}")
            .to_lowercase();
        let words: Vec<&str> = name
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        words.iter().any(|word| WORDS_OF_AN_ADDRESS.contains(word))
            || words
                .last()
                .is_some_and(|word| LAST_WORDS_OF_A_SITE.contains(word))
    })
}

pub fn starts_as_a_variable(segment: &str) -> bool {
    segment.starts_with(['$', '[']) || segment.starts_with(START_OF_A_VARIABLE)
}

pub fn segment_of_a_route(segment: &str) -> SegmentOfARoute<'_> {
    if PATHS_WITH_A_DOLLAR_SIGN.contains(&segment.to_ascii_lowercase().as_str()) {
        return SegmentOfARoute::Name;
    }
    let Some(parts) = MARKED_SEGMENT.captures(segment) else {
        return SegmentOfARoute::Name;
    };
    let name = ["colon", "dollar", "inside"]
        .into_iter()
        .find_map(|name| parts.name(name))
        .map(|name| name.as_str());
    let is_of_the_environment =
        |name: &str| segment.starts_with('$') && !name.contains(char::is_lowercase);
    let may_be_a_password = |name: &str| name.contains(|digit: char| digit.is_ascii_digit());
    match name {
        Some(name) if may_be_a_password(name) => SegmentOfARoute::Name,
        Some(name) if !is_of_the_environment(name) => SegmentOfARoute::Parameter(name),
        _ => SegmentOfARoute::Variable,
    }
}

pub fn is_a_word_of_a_fuzzer(name: &str) -> bool {
    WORD_OF_A_FUZZER.is_match(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_can_be_in_place_of_the_site() {
        for (line, expected) in [
            (
                r#""raw": "{{x}}/a""#,
                r#""raw": "http://variable.invalid/a""#,
            ),
            (
                r#""url":"{{ _.x }}/a""#,
                r#""url":"http://variable.invalid/a""#,
            ),
            (
                "url: {{ x }}:{{ porta }}/{{ id }}",
                "url: http://variable.invalid/{{id}}",
            ),
            ("url: {{x}}a/b", "url: http://variable.invalid/a/b"),
            ("url: '{{x}}?a=1'", "url: 'http://variable.invalid?a=1'"),
            ("url: {{ x }}{{ y }}/a", "url: http://variable.invalid/a"),
            (
                "url: https://api.{{x}}/a",
                "url: https://variable.invalid/a",
            ),
            (
                "GET {{x}}:8080/a HTTP/1.1",
                "GET http://variable.invalid:8080/a HTTP/1.1",
            ),
            ("GET {{y}}://{{x}}/a", "GET http://variable.invalid/a"),
            ("https://{{x}}:{{porta}}/a", "https://variable.invalid/a"),
            (
                "https://{{y}}.{{x}}:{{porta}}/a",
                "https://variable.invalid/a",
            ),
            ("GET {{y}}://{{z}}.{{x}}/a", "GET http://variable.invalid/a"),
            ("GET {{$dotenv HOST}}/a", "GET http://variable.invalid/a"),
            ("url: {{ x | trim }}/a", "url: http://variable.invalid/a"),
            ("url: {{x}}.0.10/a", "url: http://variable.invalid/a"),
            ("https://api-{{x}}/a", "https://variable.invalid/a"),
            ("http://loja{{x}}/a", "http://variable.invalid/a"),
            ("https://api.loja-{{x}}/a", "https://variable.invalid/a"),
            ("https://${x}:${porta}/a", "https://variable.invalid/a"),
            (
                "url: '{{x}}pedidos'",
                "url: 'http://variable.invalid/pedidos'",
            ),
            ("url: {{x}}v1.0/a", "url: http://variable.invalid/v1.0/a"),
            (
                "curl '{{apiHost}}/{{id}}'",
                "curl 'http://variable.invalid/{{id}}'",
            ),
            (
                "<td>{{base_url}}/a</td>",
                "<td>http://variable.invalid/a</td>",
            ),
            ("{{urlDaLoja}}/a", "http://variable.invalid/a"),
        ] {
            assert_eq!(with_a_site_in_place_of_a_variable(line), expected, "{line}");
        }
    }

    #[test]
    fn a_site_beside_a_variable_stays() {
        for (line, expected) in [
            ("url: {{x}}://loja.exemplo/a", "url: http://loja.exemplo/a"),
            ("http://localhost:{{porta}}/a", "http://localhost/a"),
            (
                "https://{{x}}.loja.exemplo:{{porta}}/a",
                "https://variable.loja.exemplo/a",
            ),
            (
                "url: {{x}}.loja.exemplo/a",
                "url: http://variable.loja.exemplo/a",
            ),
            ("{{x}}.loja.exemplo/a", "http://variable.loja.exemplo/a"),
            (
                r#""raw": "localhost:3000/a""#,
                r#""raw": "http://localhost:3000/a""#,
            ),
            (
                r#""raw": "loja.exemplo/a""#,
                r#""raw": "http://loja.exemplo/a""#,
            ),
            (
                "https://{{x}}.loja.exemplo/a",
                "https://variable.loja.exemplo/a",
            ),
            (
                "https://{x}.loja.exemplo/a",
                "https://variable.loja.exemplo/a",
            ),
            (
                "https://${x}.loja.exemplo/a",
                "https://variable.loja.exemplo/a",
            ),
            ("https://outra.exemplo{{x}}/a", "https://outra.exemplo/a"),
        ] {
            assert_eq!(with_a_site_in_place_of_a_variable(line), expected, "{line}");
        }
    }

    #[test]
    fn a_variable_in_another_place_stays() {
        for line in [
            r#""value": "{{token}}/a""#,
            "{{pagina}}/{{total}} pedidos",
            "{{preco}}/mes",
            "{{security_dir}}/a/b",
            "{{api_dir}}/a/b",
            "/etc/{{hostname}}/a",
            "DB_PASSWORD={{ db_password }}",
            "https://git:${{ secrets.token }}@loja.exemplo/a",
            "<a href=\"{{ entrar }}/sso?volta=https://loja.exemplo/a\">",
            "{{ preco }}/mes",
            "{{ pasta }}.old/a",
            "image: {{ registro }}.azurecr.io/loja-api:1.0",
            "url: {{x}}.loja.exemplo",
            "url: {{ repo_url }}.git",
            "\"raw\": \"nome=ana\"",
            "https://{{usuario}}:{{valor}}@loja.exemplo/a",
            "url: {{x}}loja.exemplo/a",
            r#""host": ["{{baseUrl}}"]"#,
            "https://loja.exemplo/a",
        ] {
            assert_eq!(with_a_site_in_place_of_a_variable(line), line);
        }
    }

    #[test]
    fn a_parameter_of_a_route_has_many_forms() {
        for (segment, name) in [
            (":id", "id"),
            (":id?", "id"),
            (":id.json", "id"),
            (":id-pedido", "id-pedido"),
            (":id'", "id"),
            ("{id}':", "id"),
            ("$id", "id"),
            ("{id}", "id"),
            ("{id}:", "id"),
            ("{id}.json", "id"),
            ("{id:int}", "id"),
            (r"{id:[0-9]+}", "id"),
            ("{id?}", "id"),
            ("{$id}", "id"),
            ("${id}", "id"),
            ("${pedido.id}", "id"),
            ("{{id}}", "id"),
            ("{{_.id_pedido}}", "id_pedido"),
            ("[id]", "id"),
            ("[...slug]", "slug"),
            ("[[...slug]]", "slug"),
            ("<id>", "id"),
            ("<int:id>", "id"),
        ] {
            assert_eq!(
                segment_of_a_route(segment),
                SegmentOfARoute::Parameter(name),
                "{segment}"
            );
        }
    }

    #[test]
    fn a_variable_of_the_environment_is_not_a_parameter() {
        for segment in ["$BASE_URL", "${SRC_DIR}"] {
            assert_eq!(
                segment_of_a_route(segment),
                SegmentOfARoute::Variable,
                "{segment}"
            );
        }
        for (segment, expected) in [
            ("$base", true),
            ("${base}", true),
            ("{{base}}", true),
            ("[base]", true),
            (":empresa", false),
            ("{empresa}", false),
        ] {
            assert_eq!(starts_as_a_variable(segment), expected, "{segment}");
        }
    }

    #[test]
    fn a_name_with_a_symbol_stays_a_name() {
        for segment in [
            "@maria",
            "$metadata",
            "$Expand",
            "$FILE",
            "$pa_dashboard.do",
            "pedidos",
            "v2:cancelar",
            ":8080",
            ":w:",
            ":Abc123",
            "{Abc123}",
            "[Abc123]",
            "{Abc:99x}",
            "{Abc=123}",
            "{Abc}.2026",
            "{99.Abc}",
        ] {
            assert_eq!(
                segment_of_a_route(segment),
                SegmentOfARoute::Name,
                "{segment}"
            );
        }
    }

    #[test]
    fn only_the_word_in_capitals_is_of_a_fuzzer() {
        for word in ["FUZZ", "FUZZ.php", "FUZ2Z", "admin-FUZZ"] {
            assert!(is_a_word_of_a_fuzzer(word), "{word}");
        }
        for word in ["fuzz", "Fuzz", "FUZZY", "FUZZFILE"] {
            assert!(!is_a_word_of_a_fuzzer(word), "{word}");
        }
    }
}
