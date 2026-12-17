# Contributing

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
