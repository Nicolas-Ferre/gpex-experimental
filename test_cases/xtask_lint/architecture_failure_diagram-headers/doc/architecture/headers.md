# Headers

## `src/empty-diagram`

```mermaid
```

## `src/blank-first-line`

```mermaid

graph LR
  main
```

## `src/missing-header`

```mermaid
  main --> lint
```

## `src/indented`

```mermaid
  graph LR
  main
```

## `src/missing-direction`

```mermaid
graph
  main
```

## `src/unknown-direction`

```mermaid
graph XY
  main
```

## `src/lowercase-direction`

```mermaid
graph lr
  main
```

## `src/uppercase-type`

```mermaid
Graph LR
  main
```

## `src/unknown-type`

```mermaid
sequenceDiagram LR
  main
```

## `src/two-spaces`

```mermaid
graph  LR
  main
```

## `src/extra-text`

```mermaid
graph LR;
  main
```

## `src/invalid-next-line`

```mermaid
graph
main
```

## `src/trailing-space`

```mermaid
graph LR 
  main
```

## `src/missing-header-repeated-modules`

```mermaid
  source --> target
  source --> target
  source
```

## `src/missing-header-lone-module`

```mermaid
  main
  main
```

## `src/missing-header-invalid-line`

```mermaid
  main -> lint
  lint
```

## `src/missing-header-unindented-edge`

```mermaid
main --> lint
  main
```

## `src/indented-by-four-spaces`

```mermaid
    graph LR
  main
```
