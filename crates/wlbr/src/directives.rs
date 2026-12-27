use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

const MARK: &str = "#!";
const LITERAL: &str = "#! literal";
const NO_PLURAL: &str = "#! no-plural";
const TECHNOLOGY: &str = "#! technology";
const ACTION: &str = "#! action";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Directive {
    Literal,
    NoPlural,
    Technology,
    Action,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownDirective {
    pub line: usize,
}

impl Display for UnknownDirective {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        write!(
            formatter,
            "linha {}: {}",
            self.line,
            describe_unknown_directive()
        )
    }
}

impl Error for UnknownDirective {}

fn known_directive(line: &str) -> Option<Directive> {
    match line.trim() {
        LITERAL => Some(Directive::Literal),
        NO_PLURAL => Some(Directive::NoPlural),
        TECHNOLOGY => Some(Directive::Technology),
        ACTION => Some(Directive::Action),
        _ => None,
    }
}

#[must_use]
pub fn is_unknown_directive(line: &str) -> bool {
    line.trim().starts_with(MARK) && known_directive(line).is_none()
}

#[must_use]
pub fn describe_unknown_directive() -> String {
    format!(
        "diretiva desconhecida; só existem `{LITERAL}`, `{NO_PLURAL}`, `{TECHNOLOGY}` e `{ACTION}`"
    )
}

pub fn directives_in(text: &str) -> Result<Vec<Directive>, UnknownDirective> {
    let mut directives = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if is_unknown_directive(line) {
            return Err(UnknownDirective { line: index + 1 });
        }
        directives.extend(known_directive(line));
    }
    Ok(directives)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_without_the_mark_is_not_a_directive() {
        for line in [
            "",
            "painel",
            "# comentário",
            "# literal",
            "# ! literal",
            "!literal",
        ] {
            assert!(!is_unknown_directive(line), "{line}");
            assert_eq!(directives_in(line), Ok(vec![]), "{line}");
        }
    }

    #[test]
    fn a_misspelled_directive_is_unknown() {
        for line in [
            "#!literal",
            "#! Literal",
            "#!  literal",
            "#! literals",
            "#! no-plurals",
            "#! no plural",
            "#! actions",
            "#! technologies",
            "#! literal # marcas",
            "#!",
        ] {
            assert!(is_unknown_directive(line), "{line}");
        }
        for line in [
            "#! literal",
            "  #! no-plural ",
            "#! technology",
            "#! action",
        ] {
            assert!(!is_unknown_directive(line), "{line}");
        }
    }

    #[test]
    fn the_first_unknown_directive_is_reported_with_its_line() {
        let known = "# marcas\n#! literal\npainel\n#! no-plural\n#! technology\n#! action\n";
        assert_eq!(
            directives_in(known),
            Ok(vec![
                Directive::Literal,
                Directive::NoPlural,
                Directive::Technology,
                Directive::Action
            ])
        );
        let error = directives_in("# marcas\n#! literal\n#!no-plural\n#!x\n").unwrap_err();
        assert_eq!(
            error.to_string(),
            "linha 3: diretiva desconhecida; só existem `#! literal`, `#! no-plural`, `#! technology` e \
             `#! action`"
        );
    }
}
