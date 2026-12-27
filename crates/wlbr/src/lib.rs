#![forbid(
    clippy::dbg_macro,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "a biblioteca só tem regras: disco, tela, ambiente e relógio ficam em src/bin/wlbr, e o wlbr não usa a rede"
)]

pub mod combine;
pub mod diff;
pub mod directives;
pub mod generate;
pub mod pii;
pub mod target;
pub mod terms;
pub mod text_decoding;
pub mod url_terms;
pub mod variations;
pub mod verify;
