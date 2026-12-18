# Xtask architecture

## `xtask/src`

```mermaid
graph LR
  main --> lint
```

## `xtask/src/lint`

```mermaid
graph LR
  mod --> architecture
  mod --> editorconfig_checker
  mod --> git_diff
  mod --> step
  mod --> zizmor
  architecture --> step
  editorconfig_checker --> step
  git_diff --> step
  zizmor --> step
```
