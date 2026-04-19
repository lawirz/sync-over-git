use anyhow::{bail, Result};
use std::path::Path;
use std::process::Command;

pub fn pull_rebase(workdir: &Path, remote: &str, branch: &str) -> Result<()> {
    let status = Command::new("git")
        .current_dir(workdir)
        .args(["pull", "--rebase", remote, branch])
        .status()?;

    if !status.success() {
        bail!(
            "pull --rebase failed — resolve conflicts:\n  \
             git status\n  \
             # edit conflicting files\n  \
             git add <resolved files>\n  \
             git rebase --continue\n  \
             sog"
        );
    }
    Ok(())
}

pub fn push(workdir: &Path, remote: &str, branch: &str) -> Result<()> {
    let status = Command::new("git")
        .current_dir(workdir)
        .args(["push", remote, branch])
        .status()?;

    if !status.success() {
        bail!("push failed — check network or remote permissions");
    }
    Ok(())
}
