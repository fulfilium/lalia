//! What one program tells the other: a report, a request and an answer in one form.

use prodrome::exchange::{self, SignedReport};
use prodrome_json::FromJson;
use serde::Serialize;

/// The report is the word of one key to one reader. The prints carry their own signatures.
pub type Letter = exchange::Letter<SignedReport>;

/// The name that the relay gave the last letter of a delivery. The program keeps it with what the letters brought, and a
/// page that starts later reads on from there. The name of a later letter is greater.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
pub struct Position(String);

/// What the page hands over when letters came.
#[derive(Clone, Debug)]
pub struct Delivery {
    pub letters: Vec<Letter>,
    /// How many there were that nobody who writes here can have meant: no key opened them, or they are no letters.
    pub unopened: usize,
    /// The last of them.
    pub read: Position,
}

#[derive(FromJson)]
struct Wire {
    letters: Vec<String>,
    unopened: usize,
}

impl Delivery {
    /// The delivery that the page hands over, with the name of its last letter.
    #[must_use]
    pub fn read(frame: &str, position: String) -> Option<Self> {
        let Wire {
            letters: texts,
            unopened,
        } = prodrome_json::from_str(frame).ok()?;
        let letters = texts.iter().filter_map(|text| Letter::parse(text).ok());
        let letters: Vec<Letter> = letters.collect();
        let unopened = unopened + texts.len() - letters.len();
        Some(Self {
            letters,
            unopened,
            read: Position(position),
        })
    }
}
