use anyhow::Result;
use chrono::Local;
use std::path::Path;

use crate::{git, repo::Repo};

pub fn run(path: &Path) -> Result<()> {
    let repo = Repo::open(path)?;
    let workdir = repo.workdir()?.to_path_buf();

    repo.check_clean_state()?;

    let branch = repo.current_branch()?;
    let remote = repo.primary_remote()?;

    if repo.is_dirty()? {
        repo.stage_all()?;
        let msg = format!("sync: {}", Local::now().format("%Y-%m-%d %H:%M:%S"));
        repo.commit(&msg)?;
        println!("committed local changes");
    }

    println!("pulling ({remote}/{branch})...");
    git::pull_rebase(&workdir, &remote, &branch)?;

    println!("pushing ({remote}/{branch})...");
    git::push(&workdir, &remote, &branch)?;

    println!("synced");
    Ok(())
}
