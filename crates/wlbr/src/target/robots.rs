use std::sync::LazyLock;

use regex::Regex;

const FIELDS: [&str; 2] = ["allow", "disallow"];

static RULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?i)^\s*(?:{})\s*:\s*\*?(/\S*)(?:\s+#.*)?\s*$",
        FIELDS.join("|")
    ))
    .unwrap()
});

pub fn path_of_a_rule(line: &str) -> Option<&str> {
    Some(RULE.captures(line)?.get(1)?.as_str())
}

pub fn is_the_field_of_a_rule(host: &str) -> bool {
    FIELDS.contains(&host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_space_and_the_comment_are_optional() {
        for line in [
            "Disallow: /painel",
            "Disallow:/painel",
            "allow :\t/painel  ",
            "  ALLOW:/painel # privado",
            "Disallow: */painel",
        ] {
            assert_eq!(path_of_a_rule(line), Some("/painel"), "{line}");
        }
        assert_eq!(path_of_a_rule("Disallow:/a#b"), Some("/a#b"));
    }

    #[test]
    fn another_line_is_not_a_rule() {
        for line in [
            "Disallow:",
            "Disallow: # nada",
            "Disallow: *.php",
            "Disallow: /meus pedidos",
            "Disallowed: /painel",
            "Sitemap: /painel",
            "/painel",
        ] {
            assert_eq!(path_of_a_rule(line), None, "{line}");
        }
    }
}
