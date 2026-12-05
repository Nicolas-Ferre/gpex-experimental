---
name: gpex-implement
description: Implement a change.
---

## Preconditions

- Never run the skill if not explicitly referenced by another skill or the user.

## Task

Implement a change autonomously.

## Workflow

1. Resolve the change context (see `## Change context`). Stop and inform the user if no change is
   found.
2. Delete `./tmp/implement-decisions.md` if existing.
3. Delete `./tmp/implement-plan.md` if existing.
4. Explore the codebase and create a detailed plan of the requested change in
   `./tmp/implement-plan.md`.
5. Apply the plan from `./tmp/implement-plan.md`.
6. Simplify the applied change following `#### Simplification` of `gpex-review`.
7. Check the applied change against `## Conventions` and fix every violation.

## Change context

Skills resolve the change of a branch from the given text (arguments or conversation):

1. Step references (e.g. `step 2`) are not a change: text given with them only refines it.
   A GitHub issue reference or specifications given with them are still the change.
2. Change: the given text, else the branch issue (see `doc/conventions/git.md`,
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
    - The change becomes the specifications with design sections restricted to the points (or
      point parts) named by the covered steps.
    - Settled sections and the full `## Steps` are kept, with the covered steps marked.
    - Points covered only by other steps are ignored.
5. Else, if the change is the branch issue and the branch covers only part of it, ask the user for
   the scope: the change becomes the branch issue restricted to it.

Each skill defines what it does when no change is found.

## Taken decisions

Any decision taken by this skill or an inner sub-agent that is not provided by the user should be
documented in `./tmp/implement-decisions.md`, and user should be notified at the end of the skill
running that the file is not empty.

Only decisions impacting the following should be documented:

- behavior
- public interface
- security
- safety

## Conventions

Respect the settled sections (see `gpex-specify`) of the specifications (see `## Change context`),
if any. Always apply the following conventions, except those waived in `## Decisions` of the
specifications:

- Always implement the simplest possible solution, don't over-engineer.
- Follow existing coding style and naming in the repository.
- Follow the conventions defined in `doc/conventions/` files.
- Apply Single Responsibility Principle.
- Add or update tests covering every new or changed behavior, including edge cases.
- Update the documentation impacted by the change.
- Make configured checks pass at the end of the implementation (see `./AGENTS.md`)
- Add code comments only when strictly required: document only the "why" and details that cannot be
  understood from the code only, never "what" the code is doing. Always favor code readability and
  improvements over adding a comment. Only exception is for public interfaces such as libraries.
