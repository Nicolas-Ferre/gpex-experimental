# Couplings

## `src`

```mermaid
graph LR
  main --> lint
  lint --> other
  lint_other --> lint
```

## `src/lint`

```mermaid
graph LR
  mod --> step
  zizmor --> step
```
