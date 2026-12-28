# Headers

## `empty-diagram`

```mermaid
```

## `blank-first-line`

```mermaid

graph LR
  main
```

## `missing-header`

```mermaid
  main --> lint
```

## `indented`

```mermaid
  graph LR
  main
```

## `missing-direction`

```mermaid
graph
  main
```

## `unknown-direction`

```mermaid
graph XY
  main
```

## `lowercase-direction`

```mermaid
graph lr
  main
```

## `uppercase-type`

```mermaid
Graph LR
  main
```

## `unknown-type`

```mermaid
sequenceDiagram LR
  main
```

## `two-spaces`

```mermaid
graph  LR
  main
```

## `extra-text`

```mermaid
graph LR;
  main
```

## `invalid-next-line`

```mermaid
graph
main
```

## `trailing-space`

```mermaid
graph LR 
  main
```

## `missing-header-repeated-modules`

```mermaid
  source --> target
  source --> target
  source
```

## `missing-header-lone-module`

```mermaid
  main
  main
```

## `missing-header-invalid-line`

```mermaid
  main -> lint
  lint
```

## `missing-header-unindented-edge`

```mermaid
main --> lint
  main
```

## `indented-by-four-spaces`

```mermaid
    graph LR
  main
```
