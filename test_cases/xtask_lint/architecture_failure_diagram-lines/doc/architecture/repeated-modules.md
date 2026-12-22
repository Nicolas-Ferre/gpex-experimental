# Repeated modules

## `lone-with-edge`

```mermaid
graph LR
  source
  source --> target
  target
```

## `duplicate-edge`

```mermaid
graph LR
  source --> target

  source --> target
  source --> target
  target --> source
```

## `duplicate-lone`

```mermaid
graph LR
  main
  main
```

## `duplicate-lone-with-edge`

```mermaid
graph LR
  main
  main
  main --> lint
```
