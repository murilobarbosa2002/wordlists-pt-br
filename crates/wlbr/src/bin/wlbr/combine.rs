use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use wlbr::combine::{COMBINED_LIST, is_in_sync, write_combined};

pub fn run_combine(root: &Path, check: bool) -> Result<ExitCode> {
    if !check {
        let (_, lines) = write_combined(root)?;
        eprintln!("escrito {COMBINED_LIST} ({lines} linhas)");
        return Ok(ExitCode::SUCCESS);
    }
    if is_in_sync(root)? {
        eprintln!("lista combinada em sincronia");
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("fora de sincronia (rode `wlbr combine`): {COMBINED_LIST}");
    Ok(ExitCode::from(1))
}
