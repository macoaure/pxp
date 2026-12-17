# Contributing

## Project organization

Keep each file focused on one responsibility. Organize Rust code into named
modules that reflect PXP concepts, and split unrelated behavior into separate
files instead of growing catch-all files. Module entry points should expose or
connect their focused child modules, not become places for unrelated logic.

Apply the same rule to language definitions: keep syntax, operators, types,
built-ins, and module rules in separate declarative files. Each language fact
must have one authoritative definition; Rust code should implement the general
engine that reads and applies those definitions.

## Module boundaries

- Give each project capability its own namespace, such as `command_line`,
  `diagnostics`, and `language`.
- Treat grouping modules such as `language` as namespaces only. Put behavior in
  focused child modules such as `syntax`, `modules`, `names`, `types`, and
  `execution`; do not place all language behavior in one module.
- Keep module entry points (`lib.rs` and `mod.rs`) for declaring child modules
  and exposing their public API. Put implementation in responsibility-named
  files.
- Keep Rust items private by default. Expose only the API other modules need,
  and access a module through that API instead of reaching into its internals.
- Keep dependencies one-way: source handling may be used by syntax and
  diagnostics; syntax may be used by semantic analysis; semantic results may
  be used by execution. Lower-level modules must not depend on the CLI, and
  sibling modules must not form circular dependencies.
- Put shared behavior in the module that owns the concept. Avoid catch-all
  `common`, `shared`, or `utils` modules.

## Commit messages

Use a Gitmoji shortcode with the Conventional Commits format:

```text
:gitmoji: type(scope): subject
```

- Write the Gitmoji as a shortcode, such as `:sparkles:`; do not use the emoji character.
- Use a Conventional Commit type such as `feat`, `fix`, `docs`, `refactor`, `test`, `build`, or `chore`.
- Add a scope when it clarifies the affected area; omit it when it adds no useful context.
- Write the subject in lowercase, in the imperative mood, without a trailing period.
- Add a body when useful to explain why the change was made or context not clear from the diff.
- For breaking changes, use `:boom:` and include a `BREAKING CHANGE:` footer describing the impact.

Examples:

```text
:sparkles: feat(parser): support module declarations

Module declarations are needed to express the language's modular structure.
```

```text
:memo: docs: add contribution guidelines
```
