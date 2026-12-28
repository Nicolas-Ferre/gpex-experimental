# Unknown nodes

## `src/edges`

```mermaid
graph LR
  main --> target
  source --> main
  source --> target
  both --> both
```

## `src/lone-lines`

```mermaid
graph LR
  main
  lone
  lone
  lone --> main
```

## `src/ignored-entries`

```mermaid
graph LR
  main
  notes
  without-rust-file
  hidden
  uppercase-extension
```
