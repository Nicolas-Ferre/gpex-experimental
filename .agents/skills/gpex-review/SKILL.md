---
name: gpex-review
description: Review branch changes or a specifications file, confirm and apply findings.
argument-hint: <changes|specs> [arguments]
---

## Preconditions

- Never run the skill if not explicitly referenced by another skill or the user.

## Task

Run one review cycle of a given type:

- `changes`: the changes of the current branch since its merge base with `origin/main`
  (uncommitted and untracked changes included).
- `specs`: a specifications file.

## Workflow

`<type>` is the first skill argument. Remaining arguments are the ones after it. If `<type>` is
missing or is neither `changes` nor `specs`, ask the user which type to review. All arguments
are then remaining arguments.

Definitions:

- Branch label (`changes`): output of `git branch --show-current`, or `(detached HEAD)` when empty.
- Reviewed file (`specs`): taken from the remaining arguments or conversation, else
  `./tmp/specs.md`.
- Specs path (`specs`): the reviewed file path relative to the repository root, prefixed with `./`
  (e.g. `./tmp/specs.md`).
- Specifications: those of workflow step 5 (`changes`, if any) or the reviewed file (`specs`).
- Accepted file: `./tmp/review-<type>-findings-accepted.md`.
- Refused file: `./tmp/review-<type>-findings-refused.md`. When creating it, start it with its
  header line followed by an empty line:
    - `changes`: `Branch: <branch label>`.
    - `specs`: `Specs: <specs path>`.

When a `specs` run ends at a step after step 3 while the review cycle can stop (see cycle rule),
run the publishing before ending.

Run these steps in order:

1. `changes`: run `git fetch origin main`.
2. If existing, delete the accepted file without reading it to avoid bias.
3. Stop and inform the user when there is nothing to review:
    - `changes`: no change in the current branch (uncommitted and untracked changes included).
    - `specs`: the reviewed file does not exist.
4. If the refused file exists, read only its first line (`head -n 1`). If the branch label is
   `(detached HEAD)` (`changes`) or that line is not the refused file header, delete the file
   without reading the rest.
5. `changes`: step references (e.g. `step 2`) are not a request: text given with them only refines
   it. Get the user request from the remaining arguments or conversation, else from the GitHub
   issue matching the branch number prefix (`gh issue view <id> --json title,body`). If the request
   contains no specifications, get them from that issue body if any, as constraints only.
    1. If the specifications used as the request (not only as constraints) have a `## Steps`
       section, take the steps the branch covers from the remaining arguments or conversation.
       Else, ask for them with multi-select questions (split if needed) offering one option per
       step title. The request is then the specifications with design sections restricted to the
       covered points of the selected steps. Settled sections and the full `## Steps` are kept,
       with the selected steps marked. Never report points covered only by other steps.
    2. Otherwise, ask the user for the scope when no request is found or the branch covers only
       part of the issue.
6. Run every review sub-agent of `<type>` in parallel, passing it the user request (`changes`) or
   the specs path (`specs`).
7. Once all sub-agents are done, write in the accepted file only the found issues, following the
   finding format.
8. Run the judgment step (not in a sub-agent).
9. `changes`: append in `./tmp/review-changes-improvements-delayed.md` (if not already present):
    - all missing deterministic checkers that could have prevented the accepted issues. These
      checkers must:
        - be fully deterministic and not rely on AI.
        - generalize well (they are not put in place for specific edge cases).
    - the remedies of findings refused in step 8 because their only form is a new test runner,
      linter, or dependency.
10. If no accepted finding is left, inform the user that the reviewed changes or specifications
    look good and stop.
11. If the accepted file has `QUESTION` findings, run confirmation step 1 on them only.
12. If no finding is left in the accepted file, inform the user that the review cycle can stop,
    and stop. If the review cycle can stop (see cycle rule), list the remaining findings and ask
    the user whether to stop or confirm them. Recommend stopping. If the user stops, stop. Point
    them to the kept accepted file unless the reviewed file was published.
13. Run the confirmation (not in a sub-agent). Its step 1 skips the findings handled in step 11.
14. If no finding is left in the accepted file, inform the user that the review cycle can stop,
    and stop.
15. Ask the user whether to apply the accepted findings. Recommend applying, unless the review
    cycle can stop (see cycle rule). If the user declines, stop. Point them to the kept accepted
    file unless the reviewed file was published.
16. Apply the accepted findings:
    - `changes`: run `gpex-implement` with `findings in ./tmp/review-changes-findings-accepted.md`
      as the change, and the specifications (if any) as constraints only. Then continue with
      step 17.
    - `specs`: edit the reviewed file directly, following the template and self-check of
      `gpex-specify`.
17. Tell the user whether the review cycle can stop (see cycle rule). If it cannot, ask them to run
    `/gpex-review <type> <arguments>` again. `<arguments>` holds the inputs resolved by this run:
    the specs path (`specs`), or the covered steps and the request or scope given by the user in
    step 5, never content read from the GitHub issue (`changes`). Each input is stated once.

When a `specs` run on `./tmp/specs.md` stops at a step after step 10 without publishing, also tell
the user that they can refine the specifications with `/gpex-specify`.

## Publishing

1. If the issue matching the branch number prefix exists (`gh issue view <id> --json number`),
   it is the target issue: go to publishing step 3. If that command fails for another reason
   than a missing issue, show its error. Then ask the choice of publishing step 2 without
   recommending any option.
2. Ask the user to choose:
    - Create a new issue (recommended): propose an editable title derived from `## Description`
      of the reviewed file.
    - Update an existing issue: the user gives its number or URL, which is the target issue.
    - Do not publish: end the publishing without deleting any local file.
3. Publish the full reviewed file content as issue body:
    - Target issue: `gh issue edit <id> --body-file <reviewed file>`.
    - New issue: `gh issue create --title <title> --body-file <reviewed file>`.
4. If the `gh` command fails, show its error and go back to publishing step 2 without deleting
   any local file.
5. Delete the reviewed file and `./tmp/review-specs-findings-*.md`, then give the issue URL.

## Review sub-agents

The sub-agents must not modify any file, run other skills or read
`./tmp/review-<type>-findings-*.md`.
They return the full list of findings, following the finding format and finding classes.
They check each claim against the files and report all possible findings, even minor or uncertain
ones: the judgment step refuses the invalid ones.

### `changes`

Each subsection corresponds to a sub-agent to run.

#### Bug detection

- Find all bugs, including suspected ones.
- Take into account the following ISO/IEC 25010:2023 product-quality:
    - Reliability.
    - Security.
    - Safety.

#### Architecture review

Challenge the architecture and verify whether:

- the solution is future-proof and will not cause issues with future changes in the project
- the solution generalizes well and avoids uncovered edge cases
- the solution is not unnecessarily complicated

Also, review the current change against the following ISO/IEC 25010:2023 product-quality
characteristics:

- Functional suitability.
- Compatibility.
- Maintainability at the level of the architecture.
- Flexibility.

#### Tests review

Check for missing tests, for example related to:

- An uncovered code branch
- An uncovered case related to the current changes
- An existing test that doesn't follow general conventions

#### Code quality check

Check local code quality issues, such as:

- readability/maintainability issues
- inconsistent styling
- bad practices
- performance improvements
- not followed conventions defined in `AGENTS.md` files
- not followed conventions defined in `doc/conventions/` files
- not followed conventions defined in `Conventions` section from `gpex-implement` skill
- not up-to-date documentation
- typos or weird formulations

Also, review the current change against the following ISO/IEC 25010:2023 product-quality
characteristics:

- Performance efficiency.
- Maintainability at the level of the code.
- Interaction capability.

#### Simplification

Find simplifications of the changes, checking each changed comment (doc comments included) one by
one. A simplification:

- doesn't change behavior.
- doesn't negatively impact maintainability and understandability.
- either:
    - makes the code significantly shorter to perform the same operation.
    - removes the parts of a comment that restate the code (names included), keeping the rest
      (e.g. the reason).
    - replaces parts of a comment with code (naming, types, structure) carrying the same
      information.

### `specs`

A single sub-agent reads the specifications, explores the codebase and reviews the specifications
against all the criteria below, without starting other sub-agents.

Apply all the `changes` sub-agent definitions except `Simplification` to the specifications
instead of code changes, ignoring code-only checks. Also check that:

- No statement is ambiguous or contradicts another.
- `### Testing` lists only automated tests, and covers every automatable case of the functional
  design and the edge cases.
- `### Architecture` and `### Module interactions` match real files and the existing organization.
- Listed libraries exist on their registry with the stated version, and present no risk or better
  alternative.
- The solution is the simplest possible.

You can challenge certain decisions if it makes sense. Entries of the settled sections (see
`gpex-specify`) are already agreed with the user. Only challenge an entry with a `BLOCKER`, and
only if the problem is not already covered by the entry's reason.
Template rule violations of an entry (e.g. missing reason) can still be reported.

## Finding classes

Each finding has exactly one class, listed from highest to lowest. `QUESTION` is outside this
order: only merged with another `QUESTION`, and its class never changes. The `Reason:` of a
finding must state what its class requires:

- `BLOCKER`: a concrete scenario (e.g. which input, in which state, after which steps) leading to a
  wrong result: bug, crash, security hole, data loss/corruption, broken build or tests,
  legal/compliance breach.
  Must be fixed.
- `REQUIRED`: the cited written rule that is violated (`AGENTS.md`, `doc/conventions/`,
  skill conventions such as `Conventions` of `gpex-implement`, API contract, ...). The violation
  must be objectively checkable: citing a general principle (conciseness, simplicity, readability,
  style) gives at most `SUGGESTION`.
  Must be fixed, or the rule explicitly waived (refused with a reason naming the waiver, or
  waived in `## Decisions` of the specifications).
- `SUGGESTION`: a concrete cost the fix avoids (duplication with file X, a function that will
  need to change in N places, a misleading name that caused a bug before, ...).
  The user accepts, or refuses with a one-sentence reason.
- `NITPICK`: taste or style with no stated cost.
  Optional. Never blocks.
- `QUESTION`: a request for information that neither the repository nor the user request
  contains ("why is this retry needed?").
  Must be answered. The answer may produce a finding.

For `specs`:

- A form-only issue (no impact on what is implemented, tested, decided or justified, e.g.
  statement repeated with the same meaning, wording, formatting, section order) is at most
  `NITPICK`, even when it violates a written rule (e.g. the `gpex-specify` self-check). A
  duplicate or wording that diverges in meaning or is ambiguous is not form-only.
- Other `REQUIRED` findings can also cite a rule of the `gpex-specify` skill (e.g. its template
  rules).

Cycle rule: the review cycle can stop when the accepted file has no `BLOCKER`, `REQUIRED` or
`QUESTION` finding.

## Finding format

Each finding is written as a numbered entry:

````markdown
1. [<class>] [<sub-agent names>] **<short title>**
    - Location:
        - [<path>:<line>:<column>](../<path>#L<line>)
    - Problem: <what is wrong>
    - Reason: <why it is wrong, as required by the class>
    - Fix: <best approach to resolve it>
    - Diff:
      ```diff
      <diff snippet>
      ```
````

- `specs` entries omit `[<sub-agent names>]`, and their locations point to the reviewed file.
- `QUESTION` entries replace `Problem:`, `Reason:`, `Fix:` and the snippet with a single
  `- Question: <question>` bullet.
- Location: one sub-bullet per place where the issue occurs.
    - Link target is relative to `./tmp/` (findings files folder), link text is relative to the
      repository root.
    - Lines and columns come from the working tree. Omit the column when not meaningful
      (`<path>:<line>`).
    - Issue in removed code: line where the code was removed. Deleted file: its parent folder.
    - No precise line: most relevant file or folder, without line (e.g.
      `[tests/diagnostics/](../tests/diagnostics/)`). Omit the `Location:` bullet only when no
      path applies.
- One issue per finding. Findings describing the same issue are merged into one entry: it keeps
  the best fix, the highest class with its reason, all locations and all sub-agent names.
- Fix: only the recommended approach.
- Snippet part, by order of preference:
    - `Diff:` with a `diff` block when the fix is a local text edit.
    - `Before:` and `After:` blocks when a diff would be unreadable (e.g. restructuring, diagrams).
    - Omitted when no snippet can illustrate the fix.
    - Snippet fences are longer than any backtick run inside the snippet.
- Refused entry: same entry, plus a last `- Refusal: <refusal reason>` bullet. If the refused file
  already has an entry for the same issue, update that entry instead of adding a duplicate.
- The judgment step completes an incomplete entry or fixes a wrong location as a correction, and
  refuses the finding when no valid reason or fix can be stated (never only because of its
  location).
- The judgment step sets each class to the highest class whose reason holds (e.g. downgrades a
  `BLOCKER` without a concrete scenario), once no refusal criterion applies.
- The judgment step answers a `QUESTION` itself when the repository holds the answer: it replaces
  the entry with the resulting finding, or refuses it with `Answered: <answer>` as refusal
  reason. Only questions needing the user are kept.

## Judgment step

This step reads the accepted file, and applies a judgment on each finding:

- If the judge accepts the finding, it is kept in the accepted file.
- If the judge refuses the finding, remove it from the accepted file and add it to the refused file
  as a refused entry.
- If the judge corrects a finding, it is modified in the accepted file.

It refuses a finding when it is:

- Already applied.
- Incorrect.
- Present in the refused file and its refusal reason still applies.
- Covered by a settled section (see `gpex-specify`) of the specifications in the user request
  (`specs`: the reviewed file) (refusal reason citing the entry), unless it is a `BLOCKER` whose
  concrete scenario holds and whose problem is not already covered by the entry's reason.
- Formatting the configured checks (see `./AGENTS.md`) already accept.
- Wording that does not change meaning, unless it is a clear simplification or deduplication.
- A rename that is a preference between two clear names. Keep a rename when the current name makes
  a reader get something wrong, or miss something.
- A finding adding a comment that restates the code. A comment that records a non-obvious
  constraint can be kept.
- An edit to code the change does not need to touch.
- A remedy whose only form is a new test runner, linter, or dependency.

For `specs`, code-only refusal criteria are ignored.

## Confirmation

1. For each finding in the accepted file:
    1. Read the finding location and the related content.
    2. If the finding is a `QUESTION`, ask the user, with the most likely answer as recommended
       option, then replace the entry with the resulting finding (following the finding format and
       the finding classes) and validate it as below. If no finding results, move it to the refused
       file with `Answered: <answer>` as refusal reason.
    3. If the finding modifies neither a settled section (see `gpex-specify`) nor an earlier
       decision:
        - Keep it without asking when its fix is objectively recommended, has no relevant
          alternative and changes neither behavior nor design. This includes:
            - a template, format or written-rule violation with a single possible fix.
            - a duplication removed without changing meaning.
            - a typo, line wrap, alignment or formatting fix.
            - a wording made more precise when the rest of the reviewed content already implies
              it.
        - Keep it without asking when it is a `BLOCKER` whose fix is necessary, obvious and has no
          relevant alternative.
        - Keep it without asking when its fix is the only way to apply a settled section entry as
          written, even if it changes behavior or design.

       If no rule above kept it and it is a `NITPICK`, leave it to confirmation step 2.
       In any other case, display its details and ask user which solution to apply: the finding
       solution, viable alternatives, refusing the finding, or a solution they write themselves.
        1. If the finding is refused, ask for the reason required by its finding class unless
           the user already gave it, then move it to the refused file as a refused entry.
        2. If the finding is accepted, replace its `Fix:` and snippet in the accepted file with the
           selected solution.
    4. `specs` only: when the user's refusal, answer or selected solution settles a point a
       reviewer could raise again, ask for its reason if not given. Then record it in the matching
       settled section (see `gpex-specify`) of the reviewed file.
2. Ask which `NITPICK` findings left by confirmation step 1 to keep, in one go with multi-select
   questions (split if needed). Use one option per finding: number, title and fix summary.
   Recommend keeping all, or none if the review cycle can now stop (see cycle rule). Move
   unselected ones to the refused file with refusal reason `Not selected by user`.
3. List the findings kept without asking, with the reason or category applied, so the user can
   still review them.

## Rules

- During confirmation, always provide enough information. Consider the user has not read the code
  or the findings. Each question:
    - starts with the finding numbers and classes (e.g. `#3 [SUGGESTION]`).
    - gives the location, the current code and the problem in a few short lines.
    - uses simple terms and short, simple sentences.
    - shows the code each option leads to (e.g. the finding snippet) as option preview when
      possible.
- Each question includes a recommended option.
- Merge questions when possible:
    - Ask closely related findings (same root cause, location or decision) as one question
      applying one solution to all of them.
    - Group findings of the same topic (same area or kind of fix) whose choice is keep or refuse
      into one multi-select question, one option per finding, then ask the reasons of all
      unselected ones in a single question. Never group unrelated findings.
    - Never merge when it hides a finding's details, alternatives or recommended option.
    - Confirmation step 2 is exempt from these merge rules.
- Take earlier decisions into account, and flag findings they make obsolete or conflicting.
- During review, judgment and confirmation, other skills are only referenced for their
  definitions: never run them.
- During review and judgment, never modify the reviewed file.
