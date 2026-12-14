//! Small and simple round robin tournament implementation.
//!
//! [draw] gives the classic list of rounds, every round a list of unique pairs.
//! [schedule] and [double_schedule] give rounds of [Pairing]s with a home and an away player
//! that alternate as evenly as possible, and an explicit [Pairing::Bye] for an odd number of
//! players.
//! Each player is represented by a usize number.
//! # Example
//! ```
//! use round_robin_tournament::draw;
//!
//! let tournament: Vec<Vec<(usize, usize)>> = draw(10);
//! // First round with 5 matches
//! let first_round = tournament.first().unwrap();
//! // First match with player id 0 against player id 9
//! let first_match = first_round.first().unwrap();
//!
//! ```
//! ```
//! use round_robin_tournament::{schedule, Pairing};
//!
//! let rounds: Vec<Vec<Pairing>> = schedule(5);
//! assert_eq!(rounds.len(), 5);
//! // With 5 players, the last entry of every round is a bye
//! assert_eq!(rounds[0].last(), Some(&Pairing::Bye(0)));
//! assert_eq!(rounds[0][0], Pairing::Match { home: 1, away: 4 });
//! ```
//!
pub use round_robin_tournament::draw;

/// One entry of a round in [schedule] or [double_schedule].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pairing {
    /// `home` plays against `away`. The home player is the one who plays at home in a league,
    /// sits on the left of the score sheet, plays white in chess, and so on.
    Match { home: usize, away: usize },
    /// The player has a break in this round. Only happens for an odd number of players.
    Bye(usize),
}

impl Pairing {
    /// The players of this entry: `(home, Some(away))` for a match, `(player, None)` for a bye.
    pub fn players(&self) -> (usize, Option<usize>) {
        match *self {
            Pairing::Match { home, away } => (home, Some(away)),
            Pairing::Bye(player) => (player, None),
        }
    }
}

/// Round robin schedule where every player plays every other player exactly once, with
/// balanced home and away games.
///
/// Every player alternates between home and away from round to round, with at most one
/// exception per player (two home or two away games in a row). Every player has either
/// `n / 2` or `n / 2 - 1` home games, where `n` is the number of players rounded up to an even
/// number. For an odd number of players every player has exactly one [Pairing::Bye], which is
/// always the last entry of its round. There are `n - 1` rounds. For 0 players the result is
/// empty.
/// # Example
/// ```
/// use round_robin_tournament::{schedule, Pairing};
///
/// let rounds = schedule(4);
/// assert_eq!(rounds.len(), 3);
/// assert_eq!(rounds[0], vec![
///     Pairing::Match { home: 0, away: 3 },
///     Pairing::Match { home: 1, away: 2 },
/// ]);
/// ```
pub fn schedule(number_of_players: usize) -> Vec<Vec<Pairing>> {
    if number_of_players == 0 {
        return Vec::new();
    }
    let n = number_of_players + number_of_players % 2;
    // The last player is fixed (a bye for an odd number of players). The others are paired
    // with the classic modular construction: in round `r` player `i` meets player `j` if
    // `i + j = r (mod m)`, and the fixed player if `2i = r (mod m)`.
    let fixed = n - 1;
    let m = n - 1;
    let has_bye = number_of_players % 2 == 1;
    (0..m)
        .map(|r| {
            let mut round = Vec::with_capacity(n / 2);
            let mut bye = None;
            // `m` is odd, so `2i = r` has exactly one solution.
            let against_fixed = (0..m).find(|i| (2 * i) % m == r).unwrap_or(0);
            if has_bye {
                bye = Some(Pairing::Bye(against_fixed));
            } else if r % 2 == 0 {
                round.push(Pairing::Match {
                    home: against_fixed,
                    away: fixed,
                });
            } else {
                round.push(Pairing::Match {
                    home: fixed,
                    away: against_fixed,
                });
            }
            for i in 0..m {
                let j = (r + m - i) % m;
                if i < j {
                    // For player `i` the distance `(j - i) mod m` grows by one every round, so
                    // its parity alternates. Being odd decides the home player. As `m` is odd,
                    // the distance of `j` to `i` has the other parity, so exactly one of both
                    // is home.
                    if (j - i) % 2 == 1 {
                        round.push(Pairing::Match { home: i, away: j });
                    } else {
                        round.push(Pairing::Match { home: j, away: i });
                    }
                }
            }
            round.extend(bye);
            round
        })
        .collect()
}

/// Double round robin: the rounds of [schedule], followed by the same rounds again with home
/// and away swapped. Every player plays every other player twice, once at home and once away.
/// Within each half the home and away games alternate like in [schedule]; at the turn between
/// both halves most players play two home or two away games in a row.
/// # Example
/// ```
/// use round_robin_tournament::{double_schedule, Pairing};
///
/// let rounds = double_schedule(4);
/// assert_eq!(rounds.len(), 6);
/// assert_eq!(rounds[0][0], Pairing::Match { home: 0, away: 3 });
/// assert_eq!(rounds[3][0], Pairing::Match { home: 3, away: 0 });
/// ```
pub fn double_schedule(number_of_players: usize) -> Vec<Vec<Pairing>> {
    let first_leg = schedule(number_of_players);
    let second_leg: Vec<Vec<Pairing>> = first_leg
        .iter()
        .map(|round| {
            round
                .iter()
                .map(|pairing| match *pairing {
                    Pairing::Match { home, away } => Pairing::Match {
                        home: away,
                        away: home,
                    },
                    bye => bye,
                })
                .collect()
        })
        .collect();
    first_leg.into_iter().chain(second_leg).collect()
}

pub mod round_robin_tournament {
    /// Implementation of the round robin tournament algorithm.
    ///
    /// For a given `number_of_players` it returns the pairs and rounds.
    /// For an odd number of players, the algorithm calculates with `number_of_players` + 1.
    /// So you have to make sure that the player who plays against the highest number has a bye.
    /// For 0 players the result is empty.
    /// # Example
    /// ```
    /// use round_robin_tournament::round_robin_tournament::draw;
    /// let tournament: Vec<Vec<(usize, usize)>> = draw(10);
    /// /*
    /// [(0, 9), (1, 8), (2, 7), (3, 6), (4, 5)]
    /// [(1, 9), (2, 0), (3, 8), (4, 7), (5, 6)]
    /// [(2, 9), (3, 1), (4, 0), (5, 8), (6, 7)]
    /// [(3, 9), (4, 2), (5, 1), (6, 0), (7, 8)]
    /// [(4, 9), (5, 3), (6, 2), (7, 1), (8, 0)]
    /// [(5, 9), (6, 4), (7, 3), (8, 2), (0, 1)]
    /// [(6, 9), (7, 5), (8, 4), (0, 3), (1, 2)]
    /// [(7, 9), (8, 6), (0, 5), (1, 4), (2, 3)]
    /// [(8, 9), (0, 7), (1, 6), (2, 5), (3, 4)]
    /// */
    /// ```
    pub fn draw(number_of_players: usize) -> Vec<Vec<(usize, usize)>> {
        if number_of_players == 0 {
            return Vec::new();
        }
        let nop = number_of_players + number_of_players % 2;
        let mut players: Vec<usize> = (0..nop).collect();

        let mut rounds: Vec<Vec<(usize, usize)>> = Vec::new();
        let fixed_player = players.pop().unwrap();
        let half = (nop - 2) / 2;
        for i in 0..(nop - 1) {
            let mut pairs = Vec::new();
            if i != 0 {
                players.rotate_left(1)
            }

            let mut players_clone = players.clone();
            players_clone.rotate_left(1);

            let first = players_clone.pop().unwrap();
            pairs.push((first, fixed_player));

            let (left, right) = players_clone.split_at_mut(half);
            right.reverse();
            pairs.extend(left.iter().copied().zip(right.iter().copied()));
            rounds.push(pairs)
        }
        rounds
    }
}

#[cfg(test)]
mod tests {
    use crate::round_robin_tournament::draw;

    fn tournament_test_data() -> Vec<Vec<(usize, usize)>> {
        vec![
            vec![(0, 9), (1, 8), (2, 7), (3, 6), (4, 5)],
            vec![(1, 9), (2, 0), (3, 8), (4, 7), (5, 6)],
            vec![(2, 9), (3, 1), (4, 0), (5, 8), (6, 7)],
            vec![(3, 9), (4, 2), (5, 1), (6, 0), (7, 8)],
            vec![(4, 9), (5, 3), (6, 2), (7, 1), (8, 0)],
            vec![(5, 9), (6, 4), (7, 3), (8, 2), (0, 1)],
            vec![(6, 9), (7, 5), (8, 4), (0, 3), (1, 2)],
            vec![(7, 9), (8, 6), (0, 5), (1, 4), (2, 3)],
            vec![(8, 9), (0, 7), (1, 6), (2, 5), (3, 4)],
        ]
    }

    #[test]
    fn round_robin_10_player() {
        let result = draw(10);
        assert_eq!(result, tournament_test_data());
    }

    #[test]
    fn round_robin_9_player() {
        let result = draw(9);
        assert_eq!(result, tournament_test_data());
    }

    #[test]
    fn no_players() {
        assert!(draw(0).is_empty());
    }

    #[test]
    fn one_player_has_a_bye() {
        assert_eq!(draw(1), vec![vec![(0, 1)]]);
    }

    #[test]
    fn every_pair_meets_exactly_once() {
        for number_of_players in 1..=40 {
            let rounds = draw(number_of_players);
            let n = number_of_players + number_of_players % 2;
            assert_eq!(rounds.len(), n - 1);
            let mut met = vec![vec![0; n]; n];
            for round in &rounds {
                assert_eq!(round.len(), n / 2);
                let mut playing = vec![false; n];
                for &(a, b) in round {
                    assert!(!playing[a] && !playing[b], "player twice in one round");
                    playing[a] = true;
                    playing[b] = true;
                    met[a][b] += 1;
                    met[b][a] += 1;
                }
            }
            for (a, row) in met.iter().enumerate() {
                for (b, &count) in row.iter().enumerate() {
                    assert_eq!(
                        count,
                        usize::from(a != b),
                        "{} players: {} vs {}",
                        number_of_players,
                        a,
                        b
                    );
                }
            }
        }
    }

    mod balanced {
        use crate::{double_schedule, schedule, Pairing};

        /// Home (`Some(true)`), away (`Some(false)`) or bye (`None`) per round for every player.
        fn sides(number_of_players: usize, rounds: &[Vec<Pairing>]) -> Vec<Vec<Option<bool>>> {
            let mut sides = vec![vec![None; rounds.len()]; number_of_players];
            for (r, round) in rounds.iter().enumerate() {
                for pairing in round {
                    if let Pairing::Match { home, away } = *pairing {
                        sides[home][r] = Some(true);
                        sides[away][r] = Some(false);
                    }
                }
            }
            sides
        }

        #[test]
        fn small_inputs() {
            assert!(schedule(0).is_empty());
            assert!(double_schedule(0).is_empty());
            assert_eq!(schedule(1), vec![vec![Pairing::Bye(0)]]);
            assert_eq!(schedule(2), vec![vec![Pairing::Match { home: 0, away: 1 }]]);
            assert_eq!(
                schedule(3),
                vec![
                    vec![Pairing::Match { home: 1, away: 2 }, Pairing::Bye(0)],
                    vec![Pairing::Match { home: 0, away: 1 }, Pairing::Bye(2)],
                    vec![Pairing::Match { home: 2, away: 0 }, Pairing::Bye(1)],
                ]
            );
        }

        #[test]
        fn every_pair_meets_exactly_once() {
            for number_of_players in 1..=40 {
                let rounds = schedule(number_of_players);
                let n = number_of_players + number_of_players % 2;
                assert_eq!(rounds.len(), n - 1);
                let mut met = vec![vec![0; number_of_players]; number_of_players];
                for round in &rounds {
                    assert_eq!(round.len(), n / 2);
                    let mut seen = vec![false; number_of_players];
                    for pairing in round {
                        let (a, b) = pairing.players();
                        for player in std::iter::once(a).chain(b) {
                            assert!(player < number_of_players);
                            assert!(!seen[player], "player twice in one round");
                            seen[player] = true;
                        }
                        if let Some(b) = b {
                            met[a][b] += 1;
                            met[b][a] += 1;
                        }
                    }
                    assert!(seen.iter().all(|&s| s), "player missing in a round");
                }
                for (a, row) in met.iter().enumerate() {
                    for (b, &count) in row.iter().enumerate() {
                        assert_eq!(
                            count,
                            usize::from(a != b),
                            "{} players: {} vs {}",
                            number_of_players,
                            a,
                            b
                        );
                    }
                }
            }
        }

        #[test]
        fn byes_are_last_and_fair() {
            for number_of_players in (1..=41).step_by(2) {
                let mut byes = vec![0; number_of_players];
                for round in schedule(number_of_players) {
                    match round.last() {
                        Some(Pairing::Bye(player)) => byes[*player] += 1,
                        other => panic!(
                            "{} players: last entry {:?} is no bye",
                            number_of_players, other
                        ),
                    }
                    let count = round
                        .iter()
                        .filter(|p| matches!(p, Pairing::Bye(_)))
                        .count();
                    assert_eq!(count, 1);
                }
                assert!(
                    byes.iter().all(|&b| b == 1),
                    "{} players: {:?}",
                    number_of_players,
                    byes
                );
            }
            for number_of_players in (2..=40).step_by(2) {
                assert!(schedule(number_of_players)
                    .iter()
                    .flatten()
                    .all(|p| matches!(p, Pairing::Match { .. })));
            }
        }

        #[test]
        fn home_and_away_are_balanced() {
            for number_of_players in 1..=41 {
                let n = number_of_players + number_of_players % 2;
                let rounds = schedule(number_of_players);
                for (player, sides) in sides(number_of_players, &rounds).iter().enumerate() {
                    let home = sides.iter().filter(|&&s| s == Some(true)).count();
                    assert!(
                        home == n / 2 || home + 1 == n / 2,
                        "{} players: player {} has {} home games",
                        number_of_players,
                        player,
                        home
                    );
                    let games: Vec<bool> = sides.iter().flatten().copied().collect();
                    let breaks = games.windows(2).filter(|w| w[0] == w[1]).count();
                    assert!(
                        breaks <= 1,
                        "{} players: player {} has {} breaks",
                        number_of_players,
                        player,
                        breaks
                    );
                }
            }
        }

        #[test]
        fn double_schedule_plays_home_and_away_once() {
            for number_of_players in 1..=40 {
                let rounds = double_schedule(number_of_players);
                let n = number_of_players + number_of_players % 2;
                assert_eq!(rounds.len(), 2 * (n - 1));
                let mut home_games = vec![vec![0; number_of_players]; number_of_players];
                let mut byes = vec![0; number_of_players];
                for pairing in rounds.iter().flatten() {
                    match *pairing {
                        Pairing::Match { home, away } => home_games[home][away] += 1,
                        Pairing::Bye(player) => byes[player] += 1,
                    }
                }
                for (a, row) in home_games.iter().enumerate() {
                    for (b, &count) in row.iter().enumerate() {
                        assert_eq!(count, usize::from(a != b));
                    }
                }
                let expected_byes = 2 * (number_of_players % 2);
                assert!(byes.iter().all(|&b| b == expected_byes));
            }
        }
    }
}
