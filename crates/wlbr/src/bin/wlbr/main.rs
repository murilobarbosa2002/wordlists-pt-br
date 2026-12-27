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
use crate::combine::{run_combine, run_combine_check};
use crate::diff::run_diff;
use crate::generate::{run_generate, run_generate_check};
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
        Command::Generate { check: true } => return run_generate_check(&root),
        Command::Generate { check: false } => run_generate(&root)?,
        Command::Verify => return run_verify(&root),
        Command::Combine { check: true } => return run_combine_check(&root),
        Command::Combine { check: false } => run_combine(&root)?,
        Command::Target {
            urls,
            host,
            max,
            output,
        } => run_target(&urls, &host, max, &output)?,
        Command::Diff { seclists, list } => run_diff(&seclists, &list)?,
    }
    Ok(ExitCode::SUCCESS)
}
