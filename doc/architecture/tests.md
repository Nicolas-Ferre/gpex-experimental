# Tests architecture

## `tests`

```mermaid
graph LR
  xtask --> common
  xtask_lint --> common
```

## `tests/common`

```mermaid
graph LR
  xtask --> mod
```

## `tests/xtask`

```mermaid
graph LR
  main
```

## `tests/xtask_lint`

```mermaid
graph LR
  main --> config
  main --> path_var
  main --> repo
  config --> path_var
  repo --> config
```
