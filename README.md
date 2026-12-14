[![crates.io](https://img.shields.io/crates/v/round_robin_tournament.svg)](https://crates.io/crates/round_robin_tournament)
[![Documentation](https://docs.rs/round_robin_tournament/badge.svg)](https://docs.rs/round_robin_tournament)
[![Workflow](https://github.com/Flocksserver/round_robin_tournament/actions/workflows/rust.yml/badge.svg)](https://github.com/Flocksserver/round_robin_tournament/actions/workflows/rust.yml)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)


# Round Robin Tournament

Small library to get a round robin schedule for n players.

## Example

```rust
use round_robin_tournament::draw;

let tournament: Vec<Vec<(usize, usize)>> = draw(10);
// First round with 5 matches
let first_round = tournament.first().unwrap();
// First match with player id 0 against player id 9
let first_match = first_round.first().unwrap();
//Full tournament
/*
[(0, 9), (1, 8), (2, 7), (3, 6), (4, 5)]
[(1, 9), (2, 0), (3, 8), (4, 7), (5, 6)]
[(2, 9), (3, 1), (4, 0), (5, 8), (6, 7)]
[(3, 9), (4, 2), (5, 1), (6, 0), (7, 8)]
[(4, 9), (5, 3), (6, 2), (7, 1), (8, 0)]
[(5, 9), (6, 4), (7, 3), (8, 2), (0, 1)]
[(6, 9), (7, 5), (8, 4), (0, 3), (1, 2)]
[(7, 9), (8, 6), (0, 5), (1, 4), (2, 3)]
[(8, 9), (0, 7), (1, 6), (2, 5), (3, 4)]
*/
```

For an odd number of players the highest player id is a bye: whoever plays against it
has a break in that round.

## Home and away, byes, double round robin

`schedule` returns `Pairing`s with a home and an away player (home team in a league, left side
of the score sheet, white in chess). Every player alternates between home and away from round to
round, with at most one exception, and has the same number of home games, give or take one.
For an odd number of players every round ends with an explicit `Pairing::Bye`.

```rust
use round_robin_tournament::{schedule, Pairing};

let rounds: Vec<Vec<Pairing>> = schedule(6);
assert_eq!(rounds[0][0], Pairing::Match { home: 0, away: 5 });
/*
Round 1: 0 - 5, 1 - 4, 2 - 3
Round 2: 5 - 3, 0 - 1, 4 - 2
Round 3: 1 - 5, 2 - 0, 3 - 4
Round 4: 5 - 4, 0 - 3, 1 - 2
Round 5: 2 - 5, 4 - 0, 3 - 1
*/
```

With 5 players:

```text
Round 1: 1 - 4, 2 - 3, bye 0
Round 2: 0 - 1, 4 - 2, bye 3
Round 3: 2 - 0, 3 - 4, bye 1
Round 4: 0 - 3, 1 - 2, bye 4
Round 5: 4 - 0, 3 - 1, bye 2
```

`double_schedule` plays every pair twice: the rounds of `schedule`, then the same rounds with
home and away swapped.

Run the example with any number of players:

```sh
cargo run --example schedule -- 6
```

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/Flocksserver/round_robin_tournament/blob/master/LICENSE_APACHE) or https://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](https://github.com/Flocksserver/round_robin_tournament/blob/master/LICENSE_MIT) or https://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.