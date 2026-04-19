use anyhow::{bail, Context, Result};
use git2::{IndexAddOption, Repository, RepositoryState, StatusOptions};
use std::path::Path;

pub struct Repo {
    inner: Repository,
}

impl Repo {
    pub fn open(path: &Path) -> Result<Self> {
        let inner = Repository::discover(path).context("not a git repository")?;
        Ok(Self { inner })
    }

    pub fn workdir(&self) -> Result<&Path> {
        self.inner
            .workdir()
            .context("bare repositories are not supported")
    }

    pub fn check_clean_state(&self) -> Result<()> {
        match self.inner.state() {
            RepositoryState::Clean => Ok(()),
            RepositoryState::Merge => {
                bail!("merge in progress — resolve with git, then run sog again")
            }
            RepositoryState::Rebase
            | RepositoryState::RebaseInteractive
            | RepositoryState::RebaseMerge => {
                bail!(
                    "rebase in progress — resolve conflicts, then:\n  \
                     git rebase --continue\n  sog"
                )
            }
            RepositoryState::CherryPick | RepositoryState::CherryPickSequence => {
                bail!("cherry-pick in progress — finish or abort it first")
            }
            state => bail!("repository in unexpected state: {state:?}"),
        }
    }

    pub fn current_branch(&self) -> Result<String> {
        let head = self.inner.head().map_err(|e| match e.code() {
            git2::ErrorCode::UnbornBranch => {
                anyhow::anyhow!("repository has no commits — make an initial commit first")
            }
            _ => anyhow::anyhow!("{e}"),
        })?;
        if head.is_branch() {
            Ok(head.shorthand().unwrap_or("HEAD").to_string())
        } else {
            bail!("detached HEAD — checkout a branch first")
        }
    }

    pub fn primary_remote(&self) -> Result<String> {
        let remotes = self.inner.remotes()?;
        // prefer "origin", fall back to first available
        let name = if remotes.iter().flatten().any(|r| r == "origin") {
            "origin"
        } else {
            remotes.get(0).context("no remote configured")?
        };
        Ok(name.to_string())
    }

    pub fn is_dirty(&self) -> Result<bool> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true)
            .recurse_untracked_dirs(true)
            .exclude_submodules(true);
        let statuses = self.inner.statuses(Some(&mut opts))?;
        Ok(!statuses.is_empty())
    }

    pub fn stage_all(&self) -> Result<()> {
        let mut index = self.inner.index()?;
        // new + modified files
        index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
        // deletions of tracked files
        index.update_all(["*"].iter(), None)?;
        index.write()?;
        Ok(())
    }

    pub fn commit(&self, message: &str) -> Result<()> {
        let mut index = self.inner.index()?;
        let tree_oid = index.write_tree()?;
        let tree = self.inner.find_tree(tree_oid)?;
        let sig = self
            .inner
            .signature()
            .context("git user.name / user.email not configured")?;

        match self.inner.head() {
            Ok(head) => {
                let parent = head.peel_to_commit()?;
                self.inner
                    .commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])?;
            }
            Err(_) => {
                // initial commit — no parent
                self.inner
                    .commit(Some("HEAD"), &sig, &sig, message, &tree, &[])?;
            }
        }
        Ok(())
    }
}
