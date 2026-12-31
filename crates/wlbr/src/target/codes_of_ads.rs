use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

const PARAMETERS_OF_ADS: [&str; 10] = [
    "_gl",
    "fbclid",
    "gad_campaignid",
    "gbraid",
    "gclid",
    "li_fat_id",
    "msclkid",
    "srsltid",
    "ttclid",
    "wbraid",
];

static CODE_OF_AN_AD: LazyLock<Regex> = LazyLock::new(|| {
    let start = "[?&;#]|%(?:25)*(?:3f|26|3b|23)";
    let equal_sign = "=|%(?:25)*3d";
    let names = PARAMETERS_OF_ADS.join("|");
    let code = "(?:[a-z0-9_.*~-]|%(?:25)*2a)*";
    Regex::new(&format!(
        "(?i)(?<parameter>(?:{start})(?:{names})(?:{equal_sign})){code}"
    ))
    .unwrap()
});

pub fn is_a_parameter_of_an_ad(name: &str) -> bool {
    PARAMETERS_OF_ADS
        .iter()
        .any(|parameter| parameter.eq_ignore_ascii_case(name))
}

pub fn without_codes_of_ads(text: &str) -> Cow<'_, str> {
    CODE_OF_AN_AD.replace_all(text, "$parameter")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_leaves_and_the_other_parameters_stay() {
        for (text, expected) in [
            ("/a?gclid=Ab-c_1", "/a?gclid="),
            ("/a?b=1&GCLID=Ab1&c=2", "/a?b=1&GCLID=&c=2"),
            ("/a?_gl=1*ab1*_ga*Ab1..&c=2", "/a?_gl=&c=2"),
            (
                "/a?u=%2Fb%3F_gl%3D1%2Aab1%2A_ga%26c%3D2",
                "/a?u=%2Fb%3F_gl%3D%26c%3D2",
            ),
            ("/a?fbclid=Ab1&gclid=Ab1", "/a?fbclid=&gclid="),
            ("/a?b=1;gclid=Ab1", "/a?b=1;gclid="),
            (
                "/a?u=%2Fb%3Fc%3D1%26gclid%3DAb1",
                "/a?u=%2Fb%3Fc%3D1%26gclid%3D",
            ),
            (
                "/a?u=%2Fb%3Fc%3D1%3Bgclid%3DAb1",
                "/a?u=%2Fb%3Fc%3D1%3Bgclid%3D",
            ),
            (
                "/a?u=b%253F_gl%253D1%252AAb1%2526token%253DAb1",
                "/a?u=b%253F_gl%253D%2526token%253DAb1",
            ),
            ("/a#_gl=1~ab1~", "/a#_gl="),
            ("/a?u=%2Fb%23_gl%3D1", "/a?u=%2Fb%23_gl%3D"),
        ] {
            assert_eq!(without_codes_of_ads(text), expected);
        }
    }

    #[test]
    fn what_is_not_the_code_of_an_ad_stays() {
        for text in [
            "/a?gclid",
            "/a?meugclid=Ab1",
            "/a?gclid_b=Ab1",
            "/gclid=Ab1",
            "/a?token=Ab1",
            "/a?_ga=2.1.1",
        ] {
            assert_eq!(without_codes_of_ads(text), text);
        }
    }
}
