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

## Default Process
1. Members pull the latest default branch and branch off it.
2. Members work on a feature branch, commit with a descriptive message, push, and open a PR.
3. The team lead reviews, verifies and merges PRs.
4. After merge, the next delegation starts from the updated default branch.

## Notes
- The team lead updates this file to reflect the owner's preferences (outside the managed
  block above, which is overwritten when the owner changes the allow-listed repositories).
