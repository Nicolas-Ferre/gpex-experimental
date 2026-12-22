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
  -a
  a--b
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

## `trailing-spaces`

```mermaid
graph LR
  a --> b 
  c 
  
```

## `duplicate-invalid-lines`

```mermaid
graph LR
  a;
  a;
```
