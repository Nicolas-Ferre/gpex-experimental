# Syntax

## `src/links`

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

## `src/nodes`

```mermaid
graph LR
  a["label"]
  a b
  a;
  a-
  -a
  a--b
  a.b
```

## `src/other-statements`

```mermaid
graph LR
  %% note
  subgraph a
graph LR
```

## `src/indentation`

```mermaid
graph LR
a --> b
 a --> b
   a --> b
	a --> b
```

## `src/trailing-spaces`

```mermaid
graph LR
  a --> b 
  c 
  
```

## `src/duplicate-invalid-lines`

```mermaid
graph LR
  a;
  a;
```
