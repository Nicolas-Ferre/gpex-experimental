# Lines

## `first`

```mermaid
graph LR

  main --> lint


  lint --> main
  snake_case2 --> kebab-case
  éà --> main
  lone

```

## `same-lines-in-other-section`

```mermaid
graph LR
  main --> lint
  lone
```

## `without-module`

```mermaid
graph LR
```
