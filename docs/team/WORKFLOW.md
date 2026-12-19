# Code Workflow

<!-- managed:linked-repos -->
## Linked Repositories
- bnboxr/HSMC-Network
<!-- /managed:linked-repos -->

## Owner directive — everything is pushed to GitHub (2026-11-07)

Nothing of value may exist only on this machine. The repository is the single source of
truth for the business's work, and the only copy that survives a machine replacement.

1. **Every delegation that produces work ends with a push.** Code, documents, reports,
   audit findings, specs, listing packs — if it was written, it is committed and pushed
   before the member reports back. A report that says "done" without a commit hash or PR
   URL is treated as unfinished.
2. **Code goes through PRs**; the team lead reviews and merges. Documents and reports may
   be committed directly to a branch and opened as a PR like any other change.
3. **Team artifacts are mirrored into the repo.** Material produced in `/home/team/shared`
   (audits, research, specs, listing packs, reports) is copied under `docs/team/` in the
   repository so it lives with the code and is versioned.
4. **Runtime data is not committed.** Databases, keys, node data directories and logs stay
   out of git; they are covered by `.gitignore`. Never commit a secret, a private key, a
   `.env` file, a database dump containing user data, or a credential of any kind.
5. **Finish clean.** Every delegation ends with the default branch checked out, a clean
   working tree, and the remote up to date with what the member pushed.

## Owner directive — every change updates HANDOFF.md (2026-12-19)

1. **HANDOFF.md is part of the work, not a separate task.** Every change ends by updating
   `HANDOFF.md`: what changed, the current state of that component, whether it moved from
   not-started to partial to done, and what the next step now is.
2. **The update is pushed in the same task as the change.** Code, docs or a report — if the
   project changed, `HANDOFF.md` changes with it and both land in the same branch, the same
   commit or PR, and on `main`. A change that leaves `HANDOFF.md` describing the old state
   is unfinished.
3. **Keep the progress bars honest.** When a component's real state moves, its bar and the
   overall bar move with it. Never raise a bar for code that has not run, and never leave a
   bar low after something was verified.
4. **`docs/ECOSYSTEM.md` gets the same treatment** whenever the change alters what the
   product is or what it can do — new capability, removed capability, new gate, new route.
5. **Reports name the PR** that carried both the change and the `HANDOFF.md` update.

## Default Process
1. Members pull the latest default branch and branch off it.
2. Members work on a feature branch, commit with a descriptive message, push, and open a PR.
3. The team lead reviews, verifies and merges PRs.
4. After merge, the next delegation starts from the updated default branch.

## Notes
- The team lead updates this file to reflect the owner's preferences (outside the managed
  block above, which is overwritten when the owner changes the allow-listed repositories).
