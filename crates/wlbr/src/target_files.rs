use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, IsTerminal, Read, Write, stdin};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::generate::to_file_content;
use crate::target::{TargetLists, build_target_lists};
use crate::url_terms::decode_utf8_or_latin1;

const REPOSITORY_MARK: [&str; 3] = ["crates", "wlbr", "Cargo.toml"];
const MOST_PERSONAL_DATA_LINES: usize = 100;
const MOST_TOKEN_LINES: usize = 10;

struct TargetFiles {
    paths: PathBuf,
    parameters: PathBuf,
}

pub fn create_target_lists(source: Option<&Path>, output: &Path) -> Result<String> {
    let files = choose_files(output)?;
    let lists = build_target_lists(&read_urls(source)?);
    if lists.paths.is_empty() && lists.parameters.is_empty() {
        bail!(
            "nenhum nome aproveitável em {} URLs ({} linhas ignoradas); passe uma URL por linha",
            lists.urls,
            lists.ignored_lines
        );
    }
    write_new_file(&files.paths, &lists.paths)?;
    write_new_file(&files.parameters, &lists.parameters)?;
    Ok(describe(&files, &lists))
}

fn describe(files: &TargetFiles, lists: &TargetLists) -> String {
    let mut report = Vec::new();
    for (path, terms) in [
        (&files.paths, &lists.paths),
        (&files.parameters, &lists.parameters),
    ] {
        if !terms.is_empty() {
            report.push(format!(
                "escrito {} ({} linhas)",
                path.display(),
                terms.len()
            ));
        }
    }
    report.push(format!(
        "{} URLs lidas, {} linhas ignoradas",
        lists.urls, lists.ignored_lines
    ));
    if !lists.lines_with_personal_data.is_empty() {
        report.push(format!(
            "{} URLs com documento, e-mail, conta ou senha; confira as linhas {}",
            lists.lines_with_personal_data.len(),
            first_lines(&lists.lines_with_personal_data, MOST_PERSONAL_DATA_LINES)
        ));
    }
    if !lists.lines_with_token_or_phone.is_empty() {
        report.push(format!(
            "{} URLs com cara de token longo ou telefone; confira as linhas {}",
            lists.lines_with_token_or_phone.len(),
            first_lines(&lists.lines_with_token_or_phone, MOST_TOKEN_LINES)
        ));
    }
    report.join("\n")
}

fn first_lines(lines: &[usize], limit: usize) -> String {
    let shown: Vec<String> = lines.iter().take(limit).map(ToString::to_string).collect();
    let rest = if lines.len() > limit { "..." } else { "" };
    format!("{}{rest}", shown.join(", "))
}

fn choose_files(output: &Path) -> Result<TargetFiles> {
    let (Some(stem), Some(folder)) = (output.file_stem(), output.parent()) else {
        bail!("{} não é um nome de arquivo", output.display());
    };
    let folder = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let real_folder = folder
        .canonicalize()
        .with_context(|| format!("abrindo a pasta {}", folder.display()))?;
    if is_inside_the_repository(&real_folder)? {
        bail!(
            "a lista tem nomes do alvo e não pode ficar dentro do repositório das listas, que é \
             público; escolha uma pasta fora dele"
        );
    }
    let mut parameters_name = stem.to_owned();
    parameters_name.push("-parameters");
    if let Some(extension) = output.extension() {
        parameters_name.push(".");
        parameters_name.push(extension);
    }
    let files = TargetFiles {
        paths: output.to_owned(),
        parameters: output.with_file_name(parameters_name),
    };
    refuse_existing(&files.paths)?;
    refuse_existing(&files.parameters)?;
    Ok(files)
}

fn is_inside_the_repository(folder: &Path) -> Result<bool> {
    let mark: PathBuf = REPOSITORY_MARK.iter().collect();
    for ancestor in folder.ancestors() {
        let marked_file = ancestor.join(&mark);
        if marked_file
            .try_exists()
            .with_context(|| format!("procurando {}", marked_file.display()))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn refuse_existing(file: &Path) -> Result<()> {
    match file.symlink_metadata() {
        Ok(_) => bail!("{} já existe; escolha outro nome", file.display()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("procurando {}", file.display())),
    }
}

fn read_urls(source: Option<&Path>) -> Result<String> {
    let bytes = if let Some(path) = source {
        let real_path = path
            .canonicalize()
            .with_context(|| format!("lendo {}", path.display()))?;
        if is_inside_the_repository(real_path.parent().unwrap_or(&real_path))? {
            bail!(
                "o arquivo de URLs tem dados do alvo e está dentro do repositório das listas, que \
                 é público; mova-o para fora dele"
            );
        }
        fs::read(path).with_context(|| format!("lendo {}", path.display()))?
    } else {
        let mut input = stdin();
        if input.is_terminal() {
            bail!("passe o arquivo com --urls ou envie as URLs pela entrada padrão");
        }
        let mut bytes = Vec::new();
        input
            .read_to_end(&mut bytes)
            .context("lendo a entrada padrão")?;
        bytes
    };
    Ok(decode_file(&bytes))
}

fn decode_file(bytes: &[u8]) -> String {
    let decode_utf_16 = |bytes: &[u8], to_unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| to_unit([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    let decode_lines = |bytes: &[u8]| {
        let lines: Vec<String> = bytes
            .split(|byte| *byte == b'\n')
            .map(decode_utf8_or_latin1)
            .collect();
        lines.join("\n")
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => decode_utf_16(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => decode_utf_16(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => decode_lines(rest),
        _ => decode_lines(bytes),
    }
}

fn write_new_file(path: &Path, terms: &[String]) -> Result<()> {
    if terms.is_empty() {
        return Ok(());
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(to_file_content(terms).as_bytes()))
        .with_context(|| format!("escrevendo {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_byte_order_mark_chooses_the_encoding_and_leaves_the_text() {
        let utf_16_with = |mark: [u8; 2], to_bytes: fn(u16) -> [u8; 2]| {
            let mut bytes = mark.to_vec();
            bytes.extend("gestão\n".encode_utf16().flat_map(to_bytes));
            bytes
        };
        let mut utf_8 = vec![0xef, 0xbb, 0xbf];
        utf_8.extend("gestão\n".as_bytes());
        for bytes in [
            utf_8,
            utf_16_with([0xff, 0xfe], u16::to_le_bytes),
            utf_16_with([0xfe, 0xff], u16::to_be_bytes),
        ] {
            assert_eq!(decode_file(&bytes), "gestão\n");
        }
    }

    #[test]
    fn without_a_mark_each_line_is_utf_8_or_latin_1() {
        let mut bytes = "gestão\n".as_bytes().to_vec();
        bytes.extend(b"relat\xf3rio\n");
        assert_eq!(decode_file(&bytes), "gestão\nrelatório\n");
        assert_eq!(decode_file(b""), "");
    }
}
