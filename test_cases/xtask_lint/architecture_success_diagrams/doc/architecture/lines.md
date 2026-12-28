# Lines

## `src/first`

```mermaid
graph LR

  main --> lint


  lint --> main
  snake_case2 --> kebab-case
  éà --> main
  UpperCase --> _private
  2d --> main
  lone

```

## `src/same-lines-in-other-section`

```mermaid
graph LR
  main --> lint
  lone
```
