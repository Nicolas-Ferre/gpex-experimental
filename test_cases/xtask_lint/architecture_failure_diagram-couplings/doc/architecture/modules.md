# Modules

## `src/modules/nested-files`

```mermaid
graph LR
  main
  source
  target
```

## `src/modules/crate-root-outside-folder/inner`

```mermaid
graph LR
  mod
  source
  target
```

## `src/modules/path-attribute`

```mermaid
graph LR
  main
  source
  target
```

## `src/modules/path-attribute-outside-folder`

```mermaid
graph LR
  source
  target
```

## `src/modules/inline-module-folders`

```mermaid
graph LR
  main
  inline
  renamed
  target
```

## `src/modules/same-module-name`

```mermaid
graph LR
  main
  source
  unix
  windows
```

## `src/modules/several-crate-roots`

```mermaid
graph LR
  first
  second
  shared
  target
```

## `src/modules/re-export`

```mermaid
graph LR
  main
  origin
  re_export
```

## `src/modules/reverse-edge`

```mermaid
graph LR
  target --> main
```

## `src/modules/repeated-coupling`

```mermaid
graph LR
  main
  target
```

## `src/modules/inline-module-folders-in-file`

```mermaid
graph LR
  main
  parent
  renamed
  target
```

## `src/modules/path-attribute-in-file`

```mermaid
graph LR
  main
  parent
  source
  target
```

## `src/modules/several-parents`

```mermaid
graph LR
  main
  first
  second
  shared
```

## `src/modules/other-edges`

```mermaid
graph LR
  main --> other
  other --> target
```
