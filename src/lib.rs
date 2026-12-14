//! Small and simple round robin tournament implementation.
//!
//! Provides an interface for passing the number of players to participate in the tournament
//! and gives a list of of possible rounds. In each round there is a list of individual unique pairs.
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
//!
pub use round_robin_tournament::draw;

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
}
