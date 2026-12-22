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
