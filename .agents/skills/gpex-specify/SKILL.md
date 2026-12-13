---
name: gpex-specify
description: Define all necessary open points to specify a change.
---

## Task

Create functional and technical specifications for a given change.

## Workflow

1. Delete the question file (`./tmp/specify-question.md`) if existing. If `./tmp/specs.md` exists
   (don't read it), ask user if they want to refine the existing specifications or start over.
    1. If user wants to start over, then delete the file without reading its content to avoid being
       biased.
    2. Else, read the file.
2. If `./tmp/specs.md` does not exist, delete `./tmp/review-specs-findings-*.md` if existing,
   without reading them, as they no longer apply.
3. Ask all open questions one by one on topics defined below. Show each question of steps 3 to 5
   with the question file, following the question file rule of `## Rules` in `gpex-review`. Skip
   the template parts specific to findings (finding numbers and classes, `## Impact`,
   `## Example scenario`, `Refuse` option). Prefer defining functional specifications before
   technical ones. Before asking technical questions, explore the codebase. Ask only significant
   choices (see `## Significant choices`). Each technical question proposes options, including a
   recommended one consistent with the existing organization. Merge questions following the merge
   rule of `## Rules` in `gpex-review`.
4. Save specifications in `./tmp/specs.md` following the template defined below. When refining,
   first remove with the user the settled section rows made obsolete by the answers.
5. Fix `./tmp/specs.md` until every point of the self-check below holds. Ask the user when a fix
   needs their decision (e.g. waiving a test, adding, changing or removing a settled section row).
6. Let user know that they can refine the specifications if needed.
7. Stop and don't implement anything.

## Self-check

- Every template rule below holds.
- No point is stated twice (`### Testing` cases excepted), including across settled sections.
- Functional design contains no implementation detail.
- Every functional behavior, `### Diagnostics` row and edge case found during the interview has a
  `### Testing` row, or a `## Decisions` row waiving its test.
- `### Diagnostics` trigger conditions are concrete (e.g. named variable or file, not "fails").
- `### Architecture` lists every changed leaf, including tests, fixtures, configuration and
  documentation.
- Each concept has a single name across the specifications.
- Sections do not contradict each other.
- Specifications contain no non-significant choice.

## Significant choices

A choice is significant only if its options differ in at least one of:

- User-observable behavior (CLI, language syntax, file formats, diagnostics, ...).
- Breaking changes or platform support.
- Security, safety or resource limits.
- Performance targets.
- Libraries.
- PR split (see `## Steps`).
- Hard-to-revert architecture (e.g. new module boundary, shared data structure).

Other choices are neither asked nor written in the specifications: `gpex-implement` takes them.
A significant choice with a single reasonable option (e.g. dictated by existing code) is written
without asking.

## Questions

Scan the following topics, skipping the ones not relevant to the change. Ask only about the
significant choices they reveal. Ask about an edge case only when several behaviors are plausible:
obvious ones go straight to `### Testing`.

- Scope.
- Expected behavior.
- All edge cases.
- Error handling.
- Each section of the specification template below.
- Whether the change needs several PRs (see `## Steps`).
- Libraries, checked on their package registry (existence, latest stable version) against:
    - License compatibility with the project license (ask the user if the project has none).
    - Maintenance and popularity.
    - Security.
- ISO/IEC 25010:2023 standard categories:
    - Functional suitability.
    - Performance efficiency.
    - Compatibility.
    - Interaction capability.
    - Reliability.
    - Security.
    - Maintainability.
    - Flexibility.
    - Safety.

## Specification template

````markdown
## Description

Short description of the change to perform, without entering into details.

## Functional design

### <Major functional aspect of the change>

Expected behavior of this aspect.

### Breaking changes

Each break of existing behavior (CLI, language syntax, file formats) with its migration path:

- `gpex run --file x` replaced by `gpex run x`
  Migration: remove `--file`

### Diagnostics

One row per error case introduced by the change:

| Trigger condition                   | Result on user side             |
|-------------------------------------|---------------------------------|
| `gpex run` without a file argument  | Error `E001`, compilation stops |

Multi-line code or diagnostic snippets go below the table, referencing their trigger condition.

### Platform support

Platforms users gain or lose, with a migration path for lost ones:

- DX12 no longer supported
  Migration: use the Vulkan backend

### Safety and resources

User-observable limits and guarantees:

- Programs cannot access memory outside their declared buffers

### Performance

User-observable targets, only for performance-sensitive changes:

- Compiling 10k-line program: < 1s on CI runner

## Technical design

### <Major technical aspect of the change>

Expected technical details of this aspect.

### Libraries

Added, upgraded or removed libraries (`Version` is the target one):

| Library | Action | Version | Purpose        | Reason                         |
|---------|--------|---------|----------------|--------------------------------|
| wgpu    | Add    | 27.0    | GPU access     | Cross-platform, MIT/Apache-2.0 |
| anyhow  | Remove | -       | Error handling | Replaced by thiserror          |

### Architecture

Folders, files and their scope, only as deep as needed by the change:

```text
src/
├── lexer.rs        # adds `@` token (changed)
├── parser          # builds AST from tokens (new)
├── codegen.rs      # generates WGSL from AST (changed)
└── optimizer.rs    # merged into codegen (removed)
```

Only changed leaves, unchanged leaves interacting with them (marked `(unchanged)`), and their parent
folders are listed. Existing leaves keep their real name (e.g. `lexer.rs`). New leaves that are
modules (e.g. Rust module) have no trailing `/` or extension, as this is decided at implementation.

### Module interactions

Data flow representing the interactions between architecture modules (code leaves of
`### Architecture`, configuration and documentation excluded; arrow from producer to consumer),
one edge per direction between two modules, labeled with a high-level summary of the passed data
or operation, new or changed links using thick arrows (`==>`), removed links using dotted arrows
(`-.->`):

```mermaid
graph LR
  lexer == tokens ==> parser
  parser == AST ==> codegen
  optimizer -. optimized AST .-> codegen
```

Then each main data structure described in its own bullet point, without fields:

- AST: tree of parsed source items

### Testing

Automated test cases, as exhaustive as possible, derived from the functional design (or the existing
behavior to preserve) and the edge cases found during the interview:

| Type     | Location           | Case                                      |
|----------|--------------------|-------------------------------------------|
| Snapshot | tests/diagnostics/ | Diagnostic message for a missing argument |
| Snapshot | tests/diagnostics/ | Diagnostic message for an extra argument  |

### Platform support

Only technical requirements of platform changes, such as toolchain versions or GPU features:

- Bumps minimum Rust toolchain to 1.85: required by wgpu 27.0

### Safety and resources

Only when the change allocates GPU resources, runs user code, parses input or needs `unsafe` code:

- Storage buffers released as soon as the dispatch completes
- No `unsafe` code

### Performance

Required algorithmic constraints, only for performance-sensitive changes:

- Symbol lookup algorithm: O(log n)

## Decisions

Each choice explicitly made by the user that a reviewer could challenge (rejected alternative, rule
waiver, rejected library, ...), except reasons of chosen libraries given in `### Libraries`:

| Decision                                                    | Reason                           |
|-------------------------------------------------------------|----------------------------------|
| Hand-written parser instead of a parser generator           | Full control over diagnostics    |
| Debug script not tested (waives `gpex-implement` test rule) | Developer tooling, never shipped |

## Accepted limitations

Known limitations and risks accepted by the user:

| Limitation                              | Reason                        |
|-----------------------------------------|-------------------------------|
| Compilation is single-threaded          | Programs are small for now    |
| Only the first syntax error is reported | Error recovery not needed yet |

## Out of scope

Related points left out of the change scope, not mentioned in the rest of the specifications:

| Point                    | Reason                          |
|--------------------------|---------------------------------|
| Multi-file compilation   | Single-file programs are enough |
| Diagnostics localization | No non-English user yet         |

## Steps

Ordered PRs implementing the change, only when it needs several PRs:

1. **Support `@` on scalars**: `@` on scalar variables
    - Interim: `@` on arrays is rejected until step 2
2. **Support `@` on arrays**: `@` on array variables
````

Design sections are written in an easy-to-read and visual way (short bullet points, Mermaid
diagrams, GPEx code snippets, ...). Both can start with free subsections for each major aspect of
the change, placed before the predefined ones.

Functional design describes only what the user of the change observes. Anything describing how it
is implemented (e.g. algorithms, internal strategy, ...) goes in technical design. Technical design
is derived from codebase exploration and states only significant choices.

Remove every section and subsection that is not relevant (e.g. `## Functional design` for a
refactoring, `## Technical design` for a documentation-only change). Rejected alternatives appear
only in `## Decisions`.

`## Decisions`, `## Accepted limitations`, `## Out of scope` and the library choices of
`### Libraries` are the settled sections. The `Reason` of their rows is the one given by the
user. When the user picks the recommended option without a reason, it is the option's main
advantage. Otherwise, ask for it when missing.

No point is stated twice across the specifications (test cases in `### Testing` excepted).
Design sections state the behavior. Settled section rows name their point and give the user's
reason, without restating design details. Avoid unnecessary verbosity without losing information.

`## Steps` rules:

- Format: `<N>. **<PR title>**: <scope>`, plus an optional nested `Interim:` bullet.
- `<scope>` is one short sentence identifying what the step delivers. It does not list design
  points or restate design details.
- `Interim:` goes on the step introducing a behavior that differs from the design. It names the
  later step that removes the difference.
- Each step is a PR as granular as possible that adds value (to the final user, or to the codebase
  for technical changes) and is testable end to end.
- A step may exceed the PR size limit of `.github/workflows/ci-pr-size.yml` when it cannot be
  split further into steps that each add value and are testable end to end.
- No step depends on a later step.
- Together, steps cover the whole design.
