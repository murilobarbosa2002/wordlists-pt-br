use url::{Host, Url};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site(String);

impl Site {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let name = text
            .strip_prefix("*.")
            .unwrap_or(text)
            .trim_end_matches('.');
        let host = Host::parse(name).or_else(|_| Host::parse(&format!("[{name}]")));
        match host.ok()? {
            Host::Domain(domain) => has_only_labels(&domain).then_some(Self(domain)),
            Host::Ipv4(address) => (address.to_string() == name).then_some(Self(name.to_owned())),
            address @ Host::Ipv6(_) => Some(Self(address.to_string())),
        }
    }

    #[must_use]
    pub fn contains(&self, url: &Url) -> bool {
        url.host_str()
            .and_then(|host| host.trim_end_matches('.').strip_suffix(self.0.as_str()))
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    }
}

fn has_only_labels(domain: &str) -> bool {
    domain.split('.').all(|label| {
        !label.is_empty()
            && label
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains(site: &str, address: &str) -> bool {
        Site::parse(site)
            .unwrap()
            .contains(&Url::parse(address).unwrap())
    }

    #[test]
    fn a_site_contains_itself_and_its_subdomains() {
        for (site, address) in [
            ("loja.exemplo", "https://loja.exemplo/a"),
            ("loja.exemplo", "http://loja.exemplo:8080/a"),
            ("loja.exemplo", "wss://chat.loja.exemplo/a"),
            ("loja.exemplo", "https://api.interna.loja.exemplo/a"),
            ("loja.exemplo", "https://LOJA.exemplo./a"),
            ("LOJA.Exemplo.", "https://loja.exemplo/a"),
            ("*.loja.exemplo", "https://api.loja.exemplo/a"),
            ("*.loja.exemplo", "https://loja.exemplo/a"),
            ("órgão.exemplo", "https://xn--rgo-nla1f.exemplo/a"),
            ("10.0.0.5", "http://10.0.0.5:8080/a"),
            ("[::1]", "http://[::1]:8080/a"),
            ("::1", "http://[::1]:8080/a"),
            ("intranet", "http://intranet/a"),
        ] {
            assert!(contains(site, address), "{site} {address}");
        }
    }

    #[test]
    fn a_name_that_only_looks_like_the_site_is_another_site() {
        for (site, address) in [
            ("loja.exemplo", "https://minhaloja.exemplo/a"),
            ("loja.exemplo", "https://loja.exemplo.outro/a"),
            ("loja.exemplo", "https://outro.exemplo/loja.exemplo"),
            ("loja.exemplo", "https://loja.exemplo@outro.exemplo/a"),
            ("api.loja.exemplo", "https://loja.exemplo/a"),
            ("10.0.0.5", "http://110.0.0.5/a"),
        ] {
            assert!(!contains(site, address), "{site} {address}");
        }
    }

    #[test]
    fn a_text_that_is_not_only_a_site_is_refused() {
        for text in [
            "",
            "*.",
            "*",
            "https://loja.exemplo",
            "loja.exemplo/admin",
            "loja.exemplo:8443",
            "loja.exemplo,outra.exemplo",
            "loja exemplo",
            "192.168.1",
            "10",
            "0x7f.0.0.1",
            "loja..exemplo",
            ".loja.exemplo",
            "*.*.exemplo",
        ] {
            assert_eq!(Site::parse(text), None, "{text}");
        }
    }
}
