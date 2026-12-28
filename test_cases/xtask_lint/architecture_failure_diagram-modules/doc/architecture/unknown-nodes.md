# Unknown nodes

## `edges`

```mermaid
graph LR
  main --> target
  source --> main
  source --> target
  both --> both
```

## `lone-lines`

```mermaid
graph LR
  main
  lone
  lone
  lone --> main
```

## `ignored-entries`

```mermaid
graph LR
  main
  notes
  without-rust-file
  hidden
  uppercase-extension
```
