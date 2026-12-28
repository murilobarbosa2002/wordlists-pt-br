use std::sync::LazyLock;

use regex::Regex;

use crate::target::secrets::{SecretKind, kind_of_a_name};

static FIELD_OF_A_FORM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^\s*content-disposition\s*:\s*form-data\s*;(.*;)?\s*name="?([^";]*)"#)
        .unwrap()
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormPart {
    Outside,
    HeadersOf(SecretKind),
    ValueStart(SecretKind),
    ValueOf(SecretKind),
}

impl FormPart {
    pub fn next(self, line: &str) -> Self {
        if let Some(kind) = secret_field(line) {
            return Self::HeadersOf(kind);
        }
        match self {
            Self::HeadersOf(kind) if line.trim().is_empty() => Self::ValueStart(kind),
            Self::HeadersOf(kind) if line.contains(':') => Self::HeadersOf(kind),
            Self::ValueStart(kind) => Self::ValueOf(kind),
            Self::Outside | Self::HeadersOf(_) | Self::ValueOf(_) => Self::Outside,
        }
    }
}

fn secret_field(line: &str) -> Option<SecretKind> {
    let groups = FIELD_OF_A_FORM.captures(line)?;
    let has_a_file = line.to_ascii_lowercase().contains("filename=");
    kind_of_a_name(&groups[2]).filter(|_| !has_a_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values_of(lines: &[&str]) -> Vec<usize> {
        let mut part = FormPart::Outside;
        let mut values = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            part = part.next(line);
            if let FormPart::ValueOf(_) = part {
                values.push(index);
            }
        }
        values
    }

    #[test]
    fn the_value_comes_after_the_headers_and_an_empty_line() {
        let field = "Content-Disposition: form-data; name=\"senha\"";
        assert_eq!(values_of(&["--a", field, "", "Abc", "/b"]), [3]);
        assert_eq!(
            values_of(&[field, "Content-Type: text/plain", "", "Abc"]),
            [3]
        );
        assert_eq!(values_of(&[field, "", "--Abc/x", "/b"]), [2]);
        assert_eq!(values_of(&[field, "", "", "--a", "/b"]), [2]);
        assert_eq!(values_of(&[field, "Abc", "", "/b"]), Vec::<usize>::new());
    }

    #[test]
    fn only_a_field_with_the_name_of_a_secret_counts() {
        for (header, expected) in [
            ("Content-Disposition: form-data; name=\"api_key\"", vec![2]),
            ("content-disposition: form-data; name=senha", vec![2]),
            ("Content-Disposition: form-data; name=\"volta\"", vec![]),
            (
                "Content-Disposition: form-data; name=\"senha\"; filename=\"a.txt\"",
                vec![],
            ),
        ] {
            assert_eq!(values_of(&[header, "", "Abc/x"]), expected, "{header}");
        }
    }
}
