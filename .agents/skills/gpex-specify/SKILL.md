---
name: gpex-specify
description: Define the significant choices needed to specify a change.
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
   with the question file and merge questions, both following `## Rules` of `gpex-review` with
   choices in place of findings. Skip the template parts specific to findings (finding numbers and
   classes, `## Impact`, `## Example scenario`, `Refuse` option). Prefer defining functional
   specifications before technical ones. Before asking technical questions, explore the codebase.
   Each technical question proposes options, including a recommended one consistent with the
   existing organization.
4. Save specifications in `./tmp/specs.md` following the template defined below. When refining,
   first remove with the user the settled section rows made obsolete by the answers.
5. Fix `./tmp/specs.md` until every point of the self-check below holds. Ask the user when a fix
   needs their decision (e.g. waiving a test, adding, changing or removing a settled section row).
6. Let user know that they can refine the specifications if needed.
7. Stop and don't implement anything.

## Self-check

- Every template rule below holds.
- Functional design contains no implementation detail.
- Every edge case found during the interview whose handling is a significant choice is stated in
  the design.
- `### Diagnostics` trigger conditions are concrete (e.g. named variable or file, not "fails").
- Each concept has a single name across the specifications.
- Sections do not contradict each other.
- Every choice in the specifications is significant.
- No step can be split further (a change without `## Steps` counts as one step).
- Every behavior that cannot be covered by automated tests has a `## Decisions` row waiving the
  test rule of `doc/conventions/changes.md`.

## Significant choices

A choice is significant only if its options differ in at least one of:

- User-observable behavior or public interfaces (CLI, language syntax, file formats,
  diagnostics, developer tooling commands, flags and config files, ...).
- Breaking changes or platform support.
- Security, safety or resource limits.
- Performance (targets, or significant complexity or resource-usage differences).
- Libraries.
- Step split (see `## Steps`).
- Hard-to-revert architecture (e.g. new module boundary, shared data structure).
- Scope.
- Waivers of `doc/conventions/` rules (e.g. an untested behavior).

## Questions

Other choices are neither asked nor written in the specifications: `gpex-implement` takes them.
A significant choice with a single reasonable option (e.g. dictated by existing code) is written
without asking, except libraries, scope limits, accepted limitations and convention waivers.
The step split is always written without asking.

Scan the following topics for significant choices, skipping the ones not relevant to the change.

- Scope.
- Expected behavior.
- All edge cases.
- Error handling.
- Each section of the specification template below.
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

Significant technical choices of this aspect.

### Libraries

Added, upgraded or removed libraries (`Version` is the target one):

| Library | Action | Version | Purpose        | Reason                         |
|---------|--------|---------|----------------|--------------------------------|
| wgpu    | Add    | 27.0    | GPU access     | Cross-platform, MIT/Apache-2.0 |
| anyhow  | Remove | -       | Error handling | Replaced by thiserror          |

### Architecture

Code modules affected by a significant architecture choice (added, removed or whose
responsibility changes), with their parent folders:

```text
src/
├── lexer.rs        # also resolves identifiers (changed)
├── parser          # builds AST from tokens (new)
├── codegen.rs      # also optimizes AST (changed)
└── optimizer.rs    # merged into codegen (removed)
```

Existing modules, here and in `### Module interactions`, keep their real name (e.g. `lexer.rs`).
New modules have no trailing `/` or extension, as this is decided at implementation.

### Module interactions

Only when module interactions or shared data structures are added, changed or removed. Data flow
between the modules of `### Architecture` and the modules they interact with (arrow from producer
to consumer). One edge per direction between two modules, labeled with a high-level summary of the
passed data or operation. New or changed links use thick arrows (`==>`). Removed links use dotted
arrows (`-.->`):

```mermaid
graph LR
  lexer[lexer.rs] == tokens ==> parser
  parser == AST ==> codegen[codegen.rs]
  optimizer[optimizer.rs] -. optimized AST .-> codegen
```

Then each new or changed data structure shared between modules, in its own bullet point, without
fields:

- AST: tree of parsed source items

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

| Decision                                                                | Reason                           |
|-------------------------------------------------------------------------|----------------------------------|
| Hand-written parser instead of a parser generator                       | Full control over diagnostics    |
| Debug script not tested (waives `doc/conventions/changes.md` test rule) | Developer tooling, never shipped |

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

Ordered steps implementing the change, only when there are at least two:

1. **Support `@` on scalars**: `@` on scalar variables
    - Interim: `@` on arrays is rejected until step 2
2. **Support `@` on arrays**: `@` on array variables
````

Design sections are written in an easy-to-read and visual way (short bullet points, Mermaid
diagrams, GPEx code snippets, ...). Both can start with free subsections for each major aspect of
the change, placed before the predefined ones.

Functional design describes only what the user of the change observes. Anything describing how it
is implemented (e.g. algorithms, internal strategy, ...) goes in technical design.

Remove every section and subsection that is not relevant (e.g. `## Functional design` for a
refactoring, `## Technical design` for a documentation-only change). Rejected alternatives appear
only in `## Decisions`.

`## Decisions`, `## Accepted limitations`, `## Out of scope` and the library choices of
`### Libraries` are the settled sections. The `Reason` of their rows is the one given by the
user. Without it, use the main advantage of the recommended option they picked. Otherwise, ask
the user for it.

No point is stated twice across the specifications. Design sections state the behavior. Settled
section rows name their point without restating design details. Avoid
unnecessary verbosity without losing information.

`## Steps` rules:

- Format: `<N>. **<step title>**: <scope>`, plus an optional nested `Interim:` bullet.
- `<scope>` is one short sentence identifying what the step delivers. It does not list design
  points or restate design details.
- `Interim:` goes on the step introducing a behavior that differs from the design. It names the
  later step that removes the difference.
- Each step adds value (to the final user, or to the codebase for technical changes) and is
  testable end to end.
- Split a step as long as each part respects the previous rule. When in doubt, split.
- A scope listing several deliverables (e.g. joined by "and" or commas) is a sign that the step can
  be split.
- No step depends on a later step.
- Together, steps cover the whole design.
