#![forbid(
    clippy::dbg_macro,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "a biblioteca só tem regras: disco, tela, ambiente e relógio ficam em src/bin/wlbr-lists, e nada aqui usa a rede"
)]

pub mod combine;
pub mod diff;
pub mod directives;
pub mod generate;
pub mod term_lines;
pub mod verify;
