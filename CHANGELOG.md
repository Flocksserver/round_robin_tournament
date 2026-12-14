# Changelog

## 0.4.0

- New `schedule`: every round is a list of `Pairing`s with a home and an away player. Home and
  away alternate from round to round (at most one exception per player) and every player has
  the same number of home games, give or take one
- New `double_schedule`: both halves of a double round robin, the second one with home and away
  swapped
- An odd number of players gets an explicit `Pairing::Bye` instead of a dummy player id
- Example `cargo run --example schedule -- 6`
- `draw` is unchanged

## 0.3.2

- `draw` is also available as `round_robin_tournament::draw`, the old path still works
- `draw(0)` returns an empty schedule instead of panicking
- Edition 2021, minimum supported Rust version 1.56
- Fixed the README example (player ids are `usize`)
- CI runs rustfmt, clippy, the tests and a build with Rust 1.56
