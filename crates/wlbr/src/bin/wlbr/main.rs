mod cli;
mod combine;
mod diff;
mod generate;
mod verify;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;
use wlbr::target_files::create_target_lists;

use crate::cli::{Cli, Command};
use crate::combine::run_combine;
use crate::diff::run_diff;
use crate::generate::run_generate;
use crate::verify::run_verify;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("erro: {error:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let root = cli.root;
    match cli.command {
        Command::Generate { check } => return run_generate(&root, check),
        Command::Verify => return run_verify(&root),
        Command::Combine { check } => return run_combine(&root, check),
        Command::Target { urls, output } => {
            eprintln!("{}", create_target_lists(urls.as_deref(), &output)?);
        }
        Command::Diff { seclists, list } => run_diff(&seclists, &list)?,
    }
    Ok(ExitCode::SUCCESS)
}
