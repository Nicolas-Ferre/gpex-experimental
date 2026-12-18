# Xtask architecture

## `xtask/src`

```mermaid
graph LR
  main --> lint
```

## `xtask/src/lint`

```mermaid
graph LR
  mod --> editorconfig_checker
  mod --> git_diff
  mod --> step
  mod --> zizmor
  editorconfig_checker --> step
  git_diff --> step
  zizmor --> step
```
