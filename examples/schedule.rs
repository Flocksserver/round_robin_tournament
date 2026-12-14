//! Prints a balanced schedule and a double round robin.
//!
//! `cargo run --example schedule -- 6`
use round_robin_tournament::{double_schedule, schedule, Pairing};

fn print(rounds: &[Vec<Pairing>]) {
    for (number, round) in rounds.iter().enumerate() {
        let entries: Vec<String> = round
            .iter()
            .map(|pairing| match *pairing {
                Pairing::Match { home, away } => format!("{} - {}", home, away),
                Pairing::Bye(player) => format!("bye {}", player),
            })
            .collect();
        println!("Round {:>2}: {}", number + 1, entries.join(", "));
    }
}

fn main() {
    let number_of_players = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .unwrap_or(6);
    println!(
        "Single round robin, {} players (home - away):",
        number_of_players
    );
    print(&schedule(number_of_players));
    println!();
    println!("Double round robin:");
    print(&double_schedule(number_of_players));
}
