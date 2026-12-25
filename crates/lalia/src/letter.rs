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

/// What the page hands over when letters came. It hands them over twice: first what they report, and then all of them. So
/// "arrived" is said at once, also when the letter that says it brings a message that has to wait for the reader.
#[derive(Clone, Debug)]
pub enum Delivery {
    /// The letters without what they bring.
    Reports(Vec<Letter>),
    Whole {
        letters: Vec<Letter>,
        /// How many there were that nobody who writes here can have meant: no key opened them, or they are no letters.
        unopened: usize,
        /// The last of them.
        read: Position,
    },
}

#[derive(FromJson)]
#[serde(tag = "type")]
enum Wire {
    Reports {
        letters: Vec<String>,
    },
    Whole {
        letters: Vec<String>,
        unopened: usize,
    },
}

/// The texts that are letters, and how many are none.
fn parse(texts: &[String]) -> (Vec<Letter>, usize) {
    let letters = texts.iter().filter_map(|text| Letter::parse(text).ok());
    let letters: Vec<Letter> = letters.collect();
    let none = texts.len() - letters.len();
    (letters, none)
}

impl Delivery {
    /// The delivery that the page hands over, with the name of its last letter.
    #[must_use]
    pub fn read(frame: &str, position: String) -> Option<Self> {
        Some(match prodrome_json::from_str(frame).ok()? {
            Wire::Reports { letters } => {
                Self::Reports(parse(&letters).0.into_iter().map(report).collect())
            }
            Wire::Whole { letters, unopened } => {
                let (letters, none) = parse(&letters);
                Self::Whole {
                    letters,
                    unopened: unopened + none,
                    read: Position(position),
                }
            }
        })
    }

    #[must_use]
    pub fn letters(self) -> Vec<Letter> {
        match self {
            Self::Reports(letters) | Self::Whole { letters, .. } => letters,
        }
    }
}

/// `letter` without what it brings.
fn report(letter: Letter) -> Letter {
    Letter {
        prints: Vec::new(),
        ..letter
    }
}
