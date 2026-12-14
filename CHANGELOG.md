# Changelog

## 0.3.2

- `draw` is also available as `round_robin_tournament::draw`, the old path still works
- `draw(0)` returns an empty schedule instead of panicking
- Edition 2021, minimum supported Rust version 1.56
- Fixed the README example (player ids are `usize`)
- CI runs rustfmt, clippy, the tests and a build with Rust 1.56
