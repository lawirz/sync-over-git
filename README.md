# sync-over-git

*DISCLAIMER*: 100% vibecoded

A minimal file sync tool backed by git. Trivial changes (no conflicts) are handled automatically. Hard cases are left to git.

## Install

```sh
cargo install --path .
```

## Usage

```sh
sog            # sync current directory
sog /path/repo # sync a specific repo
```

On each run, `sog`:

1. Commits any local changes (staged, unstaged, untracked) with a timestamp message
2. `git pull --rebase` to integrate remote changes
3. `git push` to publish

## Conflict handling

`sog` stops and tells you what to do:

```
error: pull --rebase failed — resolve conflicts:
  git status
  # edit conflicting files
  git add <resolved files>
  git rebase --continue
  sog
```

After resolving, run `sog` again to push.

## Requirements

- git in `$PATH` (for pull/push — credential handling, SSH agent, etc.)
- `user.name` and `user.email` configured in git
- A branch checked out (not detached HEAD)
- At least one remote configured

## Design rationales(Written by a human)

I'm aware that file synchronization over git is a rather bizzare approach. 

Git is already established which gives us:

- Different ways of connection SSH/HTTPS
- Well-known tools for resolving merge conflicts
- Stable backend

The project could have been written in bash as well, but I think Rust makes sense if you want to keep more complex configurations on the table. In it's current state, it's not much more than `git commit -am (<timestamp>); git push; git pull` with some error handling and additional output. I do consider it useful as is nonetheless.

## TODOs
- Proper testing(only trivial testcases so far)
- Document sane ways of using it(eg cron job)
- enable fancier configuration
- Add wait-time if last edit is very recent(would indicate, that changes are still going on)
