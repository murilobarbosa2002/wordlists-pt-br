mod cli;
mod combine;
mod diff;
mod generate;
mod repository;
mod target;
mod text_files;
mod verify;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Command};
use crate::combine::run_combine;
use crate::diff::run_diff;
use crate::generate::run_generate;
use crate::target::run_target;
use crate::verify::run_verify;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("erro: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let root = cli.root;
    match cli.command {
        Command::Generate { check } => return run_generate(&root, check),
        Command::Verify => return run_verify(&root),
        Command::Combine { check } => return run_combine(&root, check),
        Command::Target { urls, output } => run_target(urls.as_deref(), &output)?,
        Command::Diff { seclists, list } => run_diff(&seclists, &list)?,
    }
    Ok(ExitCode::SUCCESS)
}
