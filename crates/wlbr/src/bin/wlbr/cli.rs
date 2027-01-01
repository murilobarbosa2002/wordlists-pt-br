use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "wlbr",
    version,
    about = "Num teste autorizado, monta a lista de um alvo com as URLs que você já tem e aponta nelas senha, chave, CPF e e-mail (não usa a rede)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(
        about = "Monta listas sob medida para um teste autorizado, a partir das URLs do alvo, e aponta nessas URLs as linhas com senha, chave, CPF ou e-mail (não usa a rede)",
        after_help = "Leia a lista antes de usá-la: ela pode ter uma senha, o nome de uma pessoa ou uma ação do alvo, como `excluir`.\nO comando aponta as senhas e os documentos que reconhece, e não é um buscador de segredos: confira o resto.\nSe o que você juntou pode ter senhas, passe a pasta no --urls, e não os arquivos dela nem a saída de outro comando.\nOs cuidados, o filtro das ações e o que o comando não lê:\nhttps://murilobarbosa2002.github.io/wordlists-pt-br/guide/target-list/"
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
