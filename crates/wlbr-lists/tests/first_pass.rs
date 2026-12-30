use std::fs;
use std::path::Path;

use wlbr_lists::term_lines::parse_terms;

fn terms_of(path: &str) -> Vec<String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    parse_terms(&fs::read_to_string(file).unwrap())
}

#[test]
fn the_first_pass_has_every_technology_name_and_no_action() {
    let first_pass = terms_of("lists/content/directories-first-pass.txt");
    for name in terms_of("vocabulary/sectors/02-stack-markers.txt") {
        assert!(first_pass.contains(&name), "{name}");
    }
    let actions = terms_of("vocabulary/sectors/01-actions.txt");
    for name in ["logout", "delete", "excluir"] {
        assert!(actions.iter().any(|action| action == name), "{name}");
    }
    for action in actions {
        assert!(!first_pass.contains(&action), "{action}");
    }
}
