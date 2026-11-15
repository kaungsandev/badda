---
name: log-iteration
description: Use only when the User asks to add the work to git and commit. Reconciling task - writes the IT-NNN entry in docs/ITERATIONS.md, reconciles the tree in docs/PROJECT_STRUCTURE.md against the working copy, then stages and commits. Never use at the end of an ordinary task, never to plan future iterations, never to record quality claims.
---

# Log an iteration (commit task only)

`docs/ITERATIONS.md` and `docs/PROJECT_STRUCTURE.md` are **commit-gated** (`AGENTS.md` §7.2). This skill is the only procedure allowed to write them, and it runs **only** when the User asks to add the work to git and commit.

## When to use

- The User says to add the work to git, stage it, commit it, or "update the docs and commit".
- One or more completed tasks are waiting to be recorded.

## When not to use

- The end of an ordinary task. There you produce files and the `AGENTS.md` §10 report, and stop. Gated docs stay untouched.
- The workspace is not a git repository → report the blocker, do not write the gated docs.
- Planning or forecasting work → that is the User's roadmap, not a record.

## Inputs required

| Input | Required | Source |
| --- | --- | --- |
| Which tasks to record | yes | User brief, or every unrecorded task since the last `IT-NNN` |
| Commit message | yes | User brief; if absent, ask — never invent one |
| Scope of the commit (paths) | yes | User brief; if absent, list the changed paths and confirm |

## Procedure

1. **Refuse if this is not a commit task.** Ask the User to confirm before touching either gated file.
2. **Confirm the repository exists.** A workspace without `.git` → blocker, stop. Do not initialise a repository on your own.
3. **Read the working copy.** List the untracked and modified paths. Nothing is committed that the User did not see listed.
4. **Reconcile `docs/PROJECT_STRUCTURE.md`.** Walk the tree against the actual folders on disk. Add every folder and file that exists and is missing; remove entries that no longer exist. Update the applicable change-log row. This document always describes the committed state.
5. **Append to `docs/ITERATIONS.md`.** Take the highest `IT-NNN` and add one per recorded task, zero-padded to three digits. One entry, at the end, never inserted, never reordered, never edited later:

```md
## IT-NNN — <title>

- **Assigned by:** User
- **Date:** <yyyy-mm-dd>
- **Single responsibility:** <one sentence>
- **State:** completed | blocked

### Scope

| Item | Result |
| --- | --- |
| <artifact> | created / modified / skipped |

### Files

| Path | Action |
| --- | --- |

### Explicitly not done

- <bullet>

### Decisions recorded

<ADR ids or "none">

### Blockers for the next iteration

<none | the exact question the User must answer>
```

6. **Record approved exceptions.** Any `AGENTS.md` §1 exception the User granted goes into the entry verbatim.
7. **Stage the paths.** Only the paths in the confirmed scope. Never `git add -A` on a scope that was not listed, never stage credentials, build output or untracked scratch files.
8. **Commit.** Use the message the User gave. No force, no amend of shared history, no rebase, no push unless the User asked for the push in the same brief (`AGENTS.md` P10).
9. **Report** in the `AGENTS.md` §10 format, with the real `IT-NNN`, the commit hash and the staged path list.
10. **Stop.**

## Rules

| Rule | Reason |
| --- | --- |
| Only on an explicit commit task | The pair records commits, not drafts |
| Append-only | Reviewers need a trustworthy history |
| Facts only | No "works", "tested", "verified", "clean" |
| One entry per task | No bundling |
| Structure tree describes the committed state | A stale tree after a commit is a defect |
| Blockers are questions, not suggestions | The User owns the roadmap |
| Every committed path is listed first | Makes scope violations visible |

## Checklist

- [ ] the User explicitly asked for a commit
- [ ] `.git` exists
- [ ] changed paths listed and confirmed
- [ ] `docs/PROJECT_STRUCTURE.md` tree matches disk
- [ ] one entry appended per recorded task, at the end
- [ ] number continues the sequence
- [ ] every committed file listed
- [ ] "explicitly not done" filled
- [ ] approved exceptions recorded
- [ ] no quality or test claims
- [ ] no recommendation for the next iteration
- [ ] report matches §10 with the real `IT-NNN`

## Forbidden

- Writing the gated docs outside a commit task.
- `git init`, `git reset --hard`, `git clean`, force-push, rebase or amend of shared history.
- Rewriting an existing entry to make it look better.
- Recording verification, build or test results.
- Adding a roadmap.
