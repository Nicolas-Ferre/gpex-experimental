# Rust conventions

- Put a module with submodules in `<module>/mod.rs`, not in `<module>.rs` next to a `<module>/`
  folder.
- Organize modules so that dependencies between them are as acyclic as possible.
- Qualify calls to functions of other modules with their parent module.
- Do not qualify type references with their parent module.
- Do not repeat the parent module or type name in a function/method name.
- Prefer slices (`&[T]`) over fixed-size arrays for `const` and `static` lists, unless their length
  matters.
- Use the most restrictive visibility that compiles (private, then `pub(super)`, then `pub(crate)`,
  then `pub`).
- Keep files under 200 lines of code.
- Keep functions under 25 lines of code.
- Do not both modify a `&mut` parameter and return a value in a function, unless the value is a
  `Result<(), E>`.
- Do not return tuples from functions, even nested (e.g. `Vec<(A, B)>`): return a struct with named
  fields instead.
- Keep fallible items as `Result` until they are reported, instead of splitting successes and
  failures into separate collections.
- Separate functions that load data from functions that check it, so loaded data stays reusable.
