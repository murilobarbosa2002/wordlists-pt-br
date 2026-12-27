use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Wordlists em português do Brasil: geração, conferência e lista sob medida para um alvo"
)]
pub struct Cli {
    #[arg(
        long,
        global = true,
        default_value = ".",
        help = "Raiz do repositório das listas"
    )]
    pub root: PathBuf,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(
        about = "Gera as listas finais a partir de `vocabulary/sectors/` e `vocabulary/seeds/`"
    )]
    Generate {
        #[arg(
            long,
            help = "Não escreve: falha se os arquivos commitados diferirem do que seria gerado, ou se sobrar uma lista que ele não gera"
        )]
        check: bool,
    },
    #[command(
        about = "Checagens de qualidade das listas (duplicadas, vazias, UTF-8, LF, forma do termo, dados pessoais)"
    )]
    Verify,
    #[command(
        about = "Junta a lista própria, o raft e o SecLists em lists/combined/directories.txt (GPL-3.0 ou posterior)"
    )]
    Combine {
        #[arg(
            long,
            help = "Não escreve: falha se o arquivo commitado diferir do que seria gerado, ou se sobrar outra lista na pasta"
        )]
        check: bool,
    },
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
    #[command(about = "Compara uma lista com o SecLists")]
    Diff {
        #[arg(long, help = "Pasta local do SecLists (commit fixado)")]
        seclists: PathBuf,
        #[arg(long, help = "Arquivo de lista a comparar")]
        list: PathBuf,
    },
}
