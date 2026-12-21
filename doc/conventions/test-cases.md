# Test case conventions

- Follow `doc/testing.md`.
- Separate case folder name levels with `_`, and words inside a level with `-`.
- Give every variant of a case folder name a suffix (e.g. `architecture_failure_not-folder`, no
  `architecture_failure`).
- Name input files after their role in the test (e.g. `wrong-extension.txt`), not with placeholders
  (e.g. `foo.md`).
- Name hidden input entries `dot_<name>`.
- Do not add `action.y[a]ml` or `dependabot.y[a]ml` input files: this repository's own zizmor run
  would collect them.
