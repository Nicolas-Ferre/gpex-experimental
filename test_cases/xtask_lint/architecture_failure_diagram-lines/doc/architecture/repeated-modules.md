# Repeated modules

## `src/lone-with-edge`

```mermaid
graph LR
  source
  source --> target
  target
```

## `src/duplicate-edge`

```mermaid
graph LR
  source --> target

  source --> target
  source --> target
  target --> source
```

## `src/duplicate-lone`

```mermaid
graph LR
  main
  main
```

## `src/duplicate-lone-with-edge`

```mermaid
graph LR
  main
  main
  main --> lint
```
