use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;

use crate::pii::is_personal_data_in_curated_list;
use crate::target::urls::parse_address;

const START_OF_A_SITE: &str = "://";
const AT_SIGNS: [&str; 7] = ["@", "%40", "%2540", "\\u0040", "\\x40", "&#64;", "&#x40;"];
const ENDS_OF_A_SITE: &str = "/?#:\\,;|\"'`<>()[]{}";

#[derive(Debug, Default)]
pub struct SitesOfTheNames {
    usage_by_site: HashMap<String, SiteUsage>,
}

#[derive(Debug, Default)]
struct SiteUsage {
    urls: usize,
    name: SiteName,
}

#[derive(Debug, Default)]
enum SiteName {
    #[default]
    MayBeASecret,
    CanBeShown,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SiteSummary {
    pub urls_by_shown_site: Vec<(String, usize)>,
    pub hidden_sites: usize,
    pub urls_of_hidden_sites: usize,
}

impl SitesOfTheNames {
    pub fn add_a_line_with_a_warning(&mut self, sites: &[&str]) {
        for site in sites {
            self.usage_by_site
                .entry((*site).to_owned())
                .or_default()
                .urls += 1;
        }
    }

    pub fn add_a_line(&mut self, sites: &[&str], text: &str) {
        self.add_a_line_with_a_warning(sites);
        let is_shown = |site: &&str| {
            self.usage_by_site
                .get(*site)
                .is_some_and(|usage| matches!(usage.name, SiteName::CanBeShown))
        };
        if sites.iter().all(is_shown) {
            return;
        }
        for site in sites_written_in(text) {
            if let Some(usage) = self.usage_by_site.get_mut(&site) {
                usage.name = SiteName::CanBeShown;
            }
        }
    }

    #[must_use]
    pub fn summary(&self) -> SiteSummary {
        let mut summary = SiteSummary::default();
        for (site, usage) in &self.usage_by_site {
            match usage.name {
                SiteName::CanBeShown => summary.urls_by_shown_site.push((site.clone(), usage.urls)),
                SiteName::MayBeASecret => {
                    summary.hidden_sites += 1;
                    summary.urls_of_hidden_sites += usage.urls;
                }
            }
        }
        summary
            .urls_by_shown_site
            .sort_by(|(site, urls), (other_site, other_urls)| {
                other_urls.cmp(urls).then_with(|| site.cmp(other_site))
            });
        summary
    }
}

fn sites_written_in(text: &str) -> HashSet<String> {
    let text_in_lowercase = text.to_ascii_lowercase();
    if AT_SIGNS.iter().any(|sign| text_in_lowercase.contains(sign)) {
        return HashSet::new();
    }
    let as_written: HashSet<&str> = text
        .split(START_OF_A_SITE)
        .skip(1)
        .filter_map(|after_the_scheme| after_the_scheme.split(is_after_a_site).next())
        .collect();
    as_written
        .into_iter()
        .filter_map(|site| parse_address(&format!("https://{site}")))
        .filter_map(|url| url.host_str().map(str::to_owned))
        .filter(|site| is_an_ip(site) || !is_personal_data_in_curated_list(site))
        .collect()
}

fn is_after_a_site(character: char) -> bool {
    character.is_whitespace() || ENDS_OF_A_SITE.contains(character)
}

fn is_an_ip(site: &str) -> bool {
    site.parse::<Ipv4Addr>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::target::{LoneWord, NameUsage, count_names};

    fn summary_of(lines: &[&str]) -> SiteSummary {
        let mut usage = NameUsage::default();
        let report = count_names(&lines.join("\n"), LoneWord::IsAPath, &[], &mut usage);
        assert!(report.urls >= lines.len());
        usage.sites()
    }

    fn shown(sites: &[(&str, usize)]) -> Vec<(String, usize)> {
        sites
            .iter()
            .map(|(site, urls)| ((*site).to_owned(), *urls))
            .collect()
    }

    #[test]
    fn the_sites_with_more_urls_come_first() {
        let summary = summary_of(&[
            "https://b.exemplo/a",
            "https://loja.exemplo/a",
            "https://loja.exemplo/b?senha=Abc123",
            "https://A.exemplo/a",
            "https://sem-nome.exemplo/",
            "/a",
        ]);
        assert_eq!(
            summary,
            SiteSummary {
                urls_by_shown_site: shown(&[
                    ("loja.exemplo", 2),
                    ("a.exemplo", 1),
                    ("b.exemplo", 1)
                ]),
                hidden_sites: 0,
                urls_of_hidden_sites: 0,
            }
        );
    }

    #[test]
    fn a_site_written_in_any_common_way_is_shown() {
        for (line, site) in [
            (r#"{"url":"https:\/\/loja.exemplo\/a"}"#, "loja.exemplo"),
            ("https://clínica.exemplo/a", "xn--clnica-4va.exemplo"),
            ("ver http://192.168.11.22:8080/a", "192.168.11.22"),
            ("wss://LOJA.exemplo/a", "loja.exemplo"),
            ("http://intranet/a", "intranet"),
        ] {
            assert_eq!(
                summary_of(&[line]).urls_by_shown_site,
                shown(&[(site, 1)]),
                "{line}"
            );
        }
    }

    #[test]
    fn a_site_that_may_be_a_secret_is_only_counted() {
        for line in [
            "loja.exemplo/a",
            "Abc123.xyz/a",
            "https://loja.exemplo/a?senha=Abc123",
            "https://Abc123/xyz!@loja.exemplo/painel",
            "https://Abc123/xyz)@loja.exemplo/painel",
            "https://maria:2024/Abc!@loja.exemplo/painel",
            "https://ana:12/xyz}1@loja.exemplo",
            "https://Abc123/xyz!%40loja.exemplo/painel",
            "https://maria:2024/Abc!%2540loja.exemplo/painel",
            r"https://Abc123/xyz!\u0040loja.exemplo/painel",
            r"https://Abc123/xyz!\x40loja.exemplo/painel",
            "https://Abc123/xyz!&#64;loja.exemplo/painel",
            "https://Abc123/x>y z)@loja.exemplo/painel",
            "https://Abc123?x\"y;@loja.exemplo/painel",
            "https://529.982.247-25.loja.exemplo/a",
            "https://52998224725.loja.exemplo/a",
            "https://11987654321.loja.exemplo/a",
            "https://abc1abc1abc1abc1abc1abc1abc1abc1.loja.exemplo/a",
            "sftp://ana%40loja.exemplo/a",
        ] {
            let summary = summary_of(&[line]);
            assert_eq!(summary.urls_by_shown_site, [], "{line}");
        }
        let summary = summary_of(&[
            "https://loja.exemplo/a",
            "outra.exemplo/b",
            "outra.exemplo/c",
        ]);
        assert_eq!((summary.hidden_sites, summary.urls_of_hidden_sites), (1, 2));
    }

    #[test]
    fn a_huge_line_with_many_sites_is_read_only_once() {
        let line: String = (0..60_000)
            .map(|number| {
                let site = number % 30_000;
                format!(r#"{{"url":"https:\/\/s{site}.exemplo\/a?id={number}"}},"#)
            })
            .collect::<Vec<String>>()
            .concat();
        let mut usage = NameUsage::default();
        let report = count_names(&line, LoneWord::IsAPath, &[], &mut usage);
        assert_eq!(report.urls, 60_000);
        assert_eq!(usage.sites().urls_by_shown_site.len(), 30_000);
    }
}
