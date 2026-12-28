---
name: gpex-implement
description: Implement a change.
---

## Task

Implement a change autonomously.

## Workflow

1. Resolve the change context (see `## Change context`). Stop and inform the user if no change is
   found.
2. Run `git fetch origin`. If the current branch is not related to the change (e.g. `main` or a
   detached HEAD for a new change), switch to a related one. If a command fails, show its error
   and stop.

   A branch is related if the change refines its changes (e.g. review findings, follow-up edit) or
   is its whole branch issue. It is also related if its name both has the issue ID of the change
   (if any) and describes the change or its covered steps. A branch with a merged PR
   (`gh pr list --head <name> --state merged --json number`) is not related, unless the change
   refines changes missing from `origin/main`.

    1. If another local or `origin` branch is related, ask the user whether to use it instead of
       creating one.
    2. If creating a branch while a covered step depends on an earlier step missing from
       `origin/main`, inform the user and stop.
    3. If `git status --porcelain` is not empty, ask the user whether to carry these changes over
       or stop.
    4. Run `git switch <name>`, or `git switch --no-track -c <name> origin/main` for a new branch
       (short kebab-case name following `### Git` of `AGENTS.md`).
    5. Read `AGENTS.md` again, as it can differ between branches.
    6. Drop the constraints from the previous branch issue. Use those of the new one, if any.
3. Delete `./tmp/implement-plan.md` if existing.
4. Explore the codebase and create a detailed plan of the requested change in
   `./tmp/implement-plan.md`.
5. Apply the plan from `./tmp/implement-plan.md`.
6. Simplify the applied change following `#### Simplification` of `gpex-review`.
7. Check the applied change against the following and fix every violation:
    - The settled sections (see `gpex-specify`) of the specifications (see `## Change context`),
      if any.
    - `AGENTS.md`, except rules waived in `## Decisions` of the specifications.

## Change context

Skills resolve the change of a branch from the given text (arguments or conversation):

1. Step references (e.g. `step 2`) are not a change: text given with them only refines it.
   A GitHub issue reference or specifications given with them are still the change.
2. Change: the given text, else the branch issue (see `### Git` of `AGENTS.md`,
   `gh issue view <id> --json title,body`).
    - A GitHub issue reference given as the change is replaced by that issue's title and body.
      Other text given with it only refines it.
    - If fetching an issue fails for another reason than a missing branch issue, show its error
      and stop.
3. Specifications: the first that applies of:
    - The issue body when the change is an issue.
    - Those given, in the change or as constraints.
    - The settled sections (see `gpex-specify`) of the branch issue, as constraints only.
4. If the specifications used as the change have a `## Steps` section:
    - Covered steps come from the given text, else from multi-select questions (split if needed)
      offering one option per step title.
    - The change becomes the specifications with design sections restricted to the scope of the
      covered steps, adjusted by the `Interim:` bullets of `## Steps`.
    - Settled sections and the full `## Steps` are kept, with the covered steps marked.
5. Else, if the change is the branch issue and the branch covers only part of it, ask the user for
   the scope: the change becomes the branch issue restricted to it.

Each skill defines what it does when no change is found.
