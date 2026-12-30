use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Wordlists em português do Brasil: lista sob medida para um alvo, num teste autorizado"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(
        about = "Monta listas sob medida para um teste autorizado, a partir das URLs do alvo (não usa a rede)"
    )]
    Target {
        #[arg(
            long,
            help = "Arquivo com URLs, como sai do Burp, do httpx ou do katana, ou uma pasta com vários; pode se repetir (sem ele, lê a entrada padrão)"
        )]
        urls: Vec<PathBuf>,
        #[arg(
            long,
            help = "Só aproveita os nomes deste site e dos subdomínios dele, como `loja.exemplo`; pode se repetir"
        )]
        host: Vec<String>,
        #[arg(
            long,
            help = "Grava só os N primeiros nomes de cada lista, que são os mais usados"
        )]
        max: Option<NonZeroUsize>,
        #[arg(
            long,
            help = "Arquivo novo para os caminhos; os parâmetros vão para outro, com `-parameters` no nome"
        )]
        output: PathBuf,
    },
}
