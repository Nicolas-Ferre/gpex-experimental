# Syntax

## `links`

```mermaid
graph LR
  a -.-> b
  a ==> b
  a --- b
  a---b
  a-->b
  a  --> b
  a -->  b
  a --> b --> c
  a -->|label| b
  a & b --> c
  a -->
  --> b
```

## `nodes`

```mermaid
graph LR
  a["label"]
  a b
  a;
  a-
  a.b
```

## `other-statements`

```mermaid
graph LR
  %% note
  subgraph a
graph LR
```

## `indentation`

```mermaid
graph LR
a --> b
 a --> b
   a --> b
	a --> b
```
