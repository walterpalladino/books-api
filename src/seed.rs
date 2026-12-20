use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::model::NewBook;
use crate::sqlite_store::BookRepo;

const ADJECTIVES: [&str; 14] = [
    "Silent", "Hidden", "Broken", "Golden", "Forgotten", "Distant", "Burning",
    "Endless", "Crimson", "Hollow", "Last", "Wandering", "Frozen", "Secret",
];
const NOUNS: [&str; 14] = [
    "River", "Kingdom", "Garden", "Signal", "Empire", "Harbor", "Library",
    "Mountain", "Algorithm", "Lighthouse", "Machine", "Orchard", "Compass", "Archive",
];
const FIRST_NAMES: [&str; 16] = [
    "Ana", "Bruno", "Clara", "Diego", "Elena", "Felipe", "Grace", "Hugo",
    "Isabel", "Javier", "Laura", "Martín", "Nora", "Oscar", "Paula", "Ricardo",
];
const LAST_NAMES: [&str; 14] = [
    "García", "Morgan", "Rossi", "Fischer", "Silva", "Novak", "Duarte",
    "Bennett", "Castro", "Lindqvist", "Moreau", "Tanaka", "Ortega", "Walsh",
];
const GENRES: [&str; 6] = ["Fiction", "Sci-Fi", "Mystery", "Fantasy", "History", "Biography"];

/// Inserts `count` generated books and returns how many were inserted.
/// Rows rejected by a UNIQUE rule (same title and author) are skipped.
pub async fn seed(repo: &BookRepo, count: usize) -> usize {
    let mut rng = StdRng::seed_from_u64(42); // fixed seed -> same data every run
    let mut inserted = 0;

    for i in 1..=count {
        let mut title = format!("The {} {}", pick(&mut rng, &ADJECTIVES), pick(&mut rng, &NOUNS));
        if rng.random_range(0..4) == 0 {
            title += &format!(", Vol. {}", rng.random_range(1..=3));
        }
        let author = format!("{} {}", pick(&mut rng, &FIRST_NAMES), pick(&mut rng, &LAST_NAMES));

        let result = repo
            .insert(NewBook {
                title,
                author,
                genre: pick(&mut rng, &GENRES).to_string(),
                year: rng.random_range(1950..=2025),
                pages: rng.random_range(80..=900),
                isbn: isbn13(i as u64),
                // 5.00 to 59.99, already multiplied by 100
                price_cents: rng.random_range(500..6000),
            })
            .await;

        if result.is_ok() {
            inserted += 1;
        }
    }

    inserted
}

fn pick<'a>(rng: &mut StdRng, values: &[&'a str]) -> &'a str {
    values[rng.random_range(0..values.len())]
}

/// Builds a valid ISBN-13: 978 + 9-digit sequence + checksum digit.
fn isbn13(sequence: u64) -> String {
    let base = format!("978{sequence:09}");
    let sum: u32 = base
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let digit = c.to_digit(10).unwrap();
            if i % 2 == 0 { digit } else { digit * 3 }
        })
        .sum();
    let check = (10 - sum % 10) % 10;
    format!("{base}{check}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isbn13_matches_a_real_isbn() {
        // Dune: ISBN 978-0-441-01359-3
        assert_eq!(isbn13(44101359), "9780441013593");
    }

    #[test]
    fn isbn13_pads_the_sequence_to_13_digits() {
        let isbn = isbn13(1);
        assert_eq!(isbn.len(), 13);
        assert!(isbn.starts_with("978000000001"));
    }
}
