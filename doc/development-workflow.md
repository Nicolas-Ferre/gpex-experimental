# Development workflow

This file describes the workflow performed by a human developer for each new change to perform.

## Specification

This part is done for all changes (functional or purely technical), except simple changes
implemented directly (see "Implementation").

1. Run `gpex-specify` AI skill (generally `/gpex-specify <change description>`).
    - Developer is interviewed by AI to obtain full functional and technical specifications.
    - If the change needs several PRs, the specifications end with a `## Steps` section.
2. Run `/gpex-review specs` until the skill reports that the review cycle can stop. Each run
   reviews `./tmp/specs.md`, confirms findings with the developer and can apply them.
    - When the cycle can stop, the skill publishes `./tmp/specs.md` to the issue matching the
      branch number prefix, or to an issue chosen by the developer. It then deletes the file.
    - If the skill does not publish, the developer updates or creates the issue with the
      reviewed file content as body.
3. Create new GitHub issues from "Out of scope" section when relevant.

## Implementation

Without `## Steps`, the change is one PR. Otherwise, each step is implemented in its own PR. Step
PRs reference the issue without a closing keyword (e.g. `Part of #<id>`). The developer closes
the issue after the last step.

When the specifications to implement or review have a `## Steps` section and no steps are given
as argument or in the conversation, `gpex-implement` and `gpex-review changes` ask which steps the
branch covers.

For the moment, the implementation workflow is flexible, but always uses the following skills:

- `gpex-implement` skill. Invocation depends on the context:
    - To implement the issue matching the branch number prefix: `/gpex-implement`
    - To implement another issue: `/gpex-implement <issue URL>`
    - To implement from specification file: `/gpex-implement specifications from <file path>`
    - To implement simple change: `/gpex-implement <description of the changes>`
    - To implement given steps of the issue: `/gpex-implement step 2`
- `gpex-review` skill, invoked as `/gpex-review changes` (covered steps can be given, e.g.
  `/gpex-review changes step 2`). To be run after any change until the skill reports that the
  review cycle can stop (same cycle as for specifications).

In addition to generated code, the following files must be manually reviewed after each skill run
if they still exist. They help improve development workflow, skills and quality checks:

| File                                           | Description                                                                                                  | Producer skill                             |
|------------------------------------------------|--------------------------------------------------------------------------------------------------------------|--------------------------------------------|
| `./tmp/implement-decisions.md`                 | Decisions taken by AI during an implementation                                                               | `gpex-implement` and `gpex-review changes` |
| `./tmp/review-specs-findings-refused.md`       | Any specification review finding rejected for the specs file in its header (deleted on publish)              | `gpex-review specs`                        |
| `./tmp/review-specs-findings-accepted.md`      | Any specification review finding accepted by the AI, then by the developer if confirmed (deleted on publish) | `gpex-review specs`                        |
| `./tmp/review-changes-improvements-delayed.md` | Any deterministic check that could be enforced in the CI workflow                                            | `gpex-review changes`                      |
| `./tmp/review-changes-findings-refused.md`     | Any review finding rejected on the branch named in its header                                                | `gpex-review changes`                      |
| `./tmp/review-changes-findings-accepted.md`    | Any review finding accepted by the AI, then by the developer if confirmed                                    | `gpex-review changes`                      |
