# <question title>

<!-- `gpex-review` only: the title starts with the number and class of each covered finding (e.g.
`#3 [SUGGESTION] #5 [NITPICK] Duplicated parsing`). -->

## Context

What is being decided, where (file:line) and what the code or specifications currently do, in 1–2
short sentences.

<!-- Current content the question is about, only when it helps, never the outcome of an option:

- Content changed by the branch (`gpex-review changes`): the branch diff against the merge base
  (`git diff --merge-base origin/main`). Untracked files: a plain code block.
- Any other content: a plain code block.

Code block fences are longer than any backtick run inside them.

Branch diff example: -->

```diff
  <unchanged context line>
- <line as on the merge base>
+ <line as on the branch>
```

## Impact

- <concrete problem or cost>
- ...

## Example scenario

Short scenario: input, state and steps, then what happens today.

## Diagram

<!-- Only when it helps: -->

```mermaid
graph LR
    A["Component or state A"] -- " action " --> B["Component or state B"]
    B -- " result " --> C["Outcome"]
```

## Options

### <Option 1 label> (recommended)

*Pros*

- <Concrete advantage>
- ...

*Cons*

- <Concrete disadvantage>
- ...

*Impacts*

- <Concrete impact of the change, in terms of size (one-liner, big change, ...)>
- <Concrete impact of the change, in terms of location (single place VS multi-file change, ...)>
- <Concrete impact of the change, in terms of coupling (isolated/safe change, more introduced
  coupling, ...)>

```diff
  <snippet this option leads to, if relevant>
  ```

*Recommendation reasons*

<!-- Only for the recommended option -->

- <List of reasons why this option is recommended>

### <Option X label>

<Same sub-sections as above>

### Refuse

<Same sub-sections as above>
