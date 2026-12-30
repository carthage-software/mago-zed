# Contributing

Everyone who takes part here follows the [code of conduct](CODE_OF_CONDUCT.md).

## Build and test

Install Rust and its `wasm32-wasip2` target, then run:

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --target wasm32-wasip2
```

To try it in Zed, run `zed: install dev extension` from the command palette and
choose this folder.

## Writing

People open the README to get Mago running in Zed, and they see an error message
when it doesn't run. Write as you'd explain it to one of them.

- Use everyday words, whole sentences and contractions, and say who does what.
- Say each thing once. If an error message explains a problem, the README doesn't
  have to.
- An error says what happened and, if we know it, the command or setting that
  fixes it. The tests in `src/tests.rs` quote these messages, so change both.
- Check each claim against this code, Mago's or Zed's before you write it.
- Write a comment only for a reason the code can't show. Most comments in
  `highlights.scm` come from tree-sitter-php, so leave those as they are.
- Mago is the program, "the server" is `mago language-server`, and "the
  extension" is the code here.
- Leave out praise ("powerful", "seamless") and filler ("simply", "just").

| Not this | But this |
| :--- | :--- |
| Mago is not installed: there is no `vendor/bin/mago` and no `mago` on your PATH. | `vendor/bin/mago` doesn't exist or can't run, and there's no `mago` on your PATH. |
| The server restarts when you save. | When you save a change under `lsp`, Zed restarts the server. |
| PHP analysis, linting, formatting and navigation, powered by Mago. | Mago's language server for PHP: diagnostics, completion, navigation and formatting. |
