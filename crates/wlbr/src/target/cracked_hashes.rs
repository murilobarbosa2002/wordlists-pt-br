use std::sync::LazyLock;

use regex::Regex;

use crate::target::secrets::{Certainty, Secret, SecretKind};
use crate::url_terms::URL_START;

const SHORTEST_TEXT_AFTER_THE_MARK: usize = 16;

static HASH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r#"(?x)
        (?: ^ | [\s:;,|"'}}+-] )
        (
          (?:
              \$ (?: 1 | 2[abxy]? | [5-9] | 7z | DCC2 | H | LM | NT | P | RAR3 | S | ScryptKDF\.pm | apr1 | argon2\w*
                   | bcrypt[\w-]* | bitlocker | bitwarden | cram_md5 | django | dynamic_[0-9]+ | episerver | ethereum
                   | g?y | keepass | krb5\w+ | md5 | metamask | mongodb-scram | mskrb5 | (?:old)?office | pbkdf2[\w-]*
                   | pdf | pkzip2? | rar5 | scrypt | sha1 | shiro1 | sm3 | solarwinds | zip2
                 ) \$
            | \{{ (?i: crypt | pbkdf2[\w-]* | pkcs5s2 | s?md5 | s?sha[0-9]* ) \}}
            | (?: argon2 | bcrypt\w* | md5 | pbkdf2_\w+ | scrypt | sha1 ) \$
            | (?: pbkdf2 | scrypt ) : [\w:]+ \$
          )
          [^\s"'<>]{{{SHORTEST_TEXT_AFTER_THE_MARK},}}
        )"#
    ))
    .unwrap()
});
static USER_THAT_JOHN_DOES_NOT_KNOW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[\s:+-])\?:(\S)").unwrap());
static END_OF_THE_PASSWORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r#"(?i)\s|[:,;|"'(\]]+{URL_START}"#)).unwrap());

pub fn cracked_hashes_in(text: &str) -> Vec<Secret> {
    let mut secrets = Vec::new();
    for start in [&HASH, &USER_THAT_JOHN_DOES_NOT_KNOW] {
        let mut position = 0;
        while let Some(found) = start
            .captures_at(text, position)
            .and_then(|groups| groups.get(1))
        {
            let rest = &text[found.start()..];
            let length = END_OF_THE_PASSWORD
                .find(rest)
                .map_or(rest.len(), |end| end.start());
            position = found.start() + length.max(found.len());
            secrets.push(Secret {
                range: found.start()..position,
                kind: SecretKind::LooksLikeACredential,
                certainty: Certainty::OnlyIfANameLeaves,
            });
        }
    }
    secrets
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<&str> {
        cracked_hashes_in(text)
            .into_iter()
            .map(|secret| &text[secret.range])
            .collect()
    }

    #[test]
    fn a_hash_and_the_password_after_it_are_a_secret() {
        let salted = "abcdefgh/ijklmnopqrstuv";
        for hash in [
            format!("$1$abcdefgh${salted}"),
            format!("$2y$10${salted}{salted}"),
            format!("$5$rounds=5000$abcdefgh${salted}"),
            format!("$6$abcdefgh${salted}{salted}"),
            format!("$y$j9T$abcdefgh${salted}"),
            format!("$P$B{salted}"),
            format!("$S$D{salted}"),
            format!("$apr1$abcdefgh${salted}"),
            format!("$argon2id$v=19$m=65536,t=3,p=4${salted}"),
            format!("$krb5tgs$23$*svc$LOJA$loja/svc*${salted}"),
            format!("$NT${salted}"),
            format!("{{SSHA}}{salted}=="),
            format!("{{ssha512}}{salted}"),
            format!("pbkdf2_sha256$260000$abcdefgh${salted}="),
            format!("scrypt:32768:8:1$abcdefgh${salted}"),
            format!("$django$*1*pbkdf2_sha256$1${salted}"),
            format!("$episerver$*0*{salted}"),
            format!("{{PKCS5S2}}{salted}"),
        ] {
            assert_eq!(found(&hash), [&hash], "{hash}");
            let cracked = format!("{hash}:Abc1/x<yz");
            assert_eq!(found(&cracked), [&cracked], "{cracked}");
            let with_a_user = format!("maria:{cracked} ok");
            assert_eq!(found(&with_a_user), [&cracked], "{with_a_user}");
            for before in ["{bcrypt}", "a.pot-12-", "+"] {
                let line = format!("{before}{cracked}");
                assert_eq!(found(&line), [&cracked], "{line}");
            }
            let before_a_url = format!("{cracked},https://l.br/a");
            assert_eq!(found(&before_a_url), [&cracked], "{before_a_url}");
        }
    }

    #[test]
    fn the_password_of_a_user_that_john_does_not_know_is_a_secret() {
        for (text, expected) in [
            ("?:Abc1", "Abc1"),
            ("?:Abc1/xyz", "Abc1/xyz"),
            ("a.pot:3:?:Abc1", "Abc1"),
            ("a.pot-3-?:Abc1", "Abc1"),
        ] {
            assert_eq!(found(text), [expected], "{text}");
        }
    }

    #[test]
    fn a_common_line_has_no_hash() {
        for text in [
            "/a/$1/b/$2/c/pedidos/novo",
            "$1$is_args$args",
            "$url$/painel/clientes/pedidos/novo",
            "https://l.br/a?b=$1&c=$2/painel/clientes",
            "https://l.br/a?b=$1$abcdefgh$ijklmnop/qrstuvwxyz&c=1",
            "{sha}/painel",
            "sha1 $/painel/clientes/pedidos/novo",
            "a ? b : c",
            "a ?: b",
            "?a=1:b",
            "(?:/painel)",
        ] {
            assert_eq!(found(text), Vec::<&str>::new(), "{text}");
        }
    }
}
