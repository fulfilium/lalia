//! What one program tells the other: a report, a request and an answer in one form.

use std::collections::BTreeSet;

use prodrome::event::Hash;
use prodrome_json::FromJson;
use serde::Serialize;

/// `hold` names what covers everything the writer holds, and `prints` are the objects that the reader lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub hold: BTreeSet<Hash>,
    pub prints: Vec<String>,
}

/// A letter as JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, FromJson)]
pub struct Wire {
    hold: Vec<String>,
    prints: Vec<String>,
}

impl From<Letter> for Wire {
    fn from(letter: Letter) -> Self {
        Self {
            hold: letter.hold.into_iter().map(Hash::to_hex).collect(),
            prints: letter.prints,
        }
    }
}

impl Letter {
    /// The letter that `text` is, or nothing: a text that is no letter changes nothing, and nobody is told its words.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let Wire { hold, prints } = prodrome_json::from_str(text).ok()?;
        let hold = hold
            .into_iter()
            .map(|name| Hash::new(name).ok())
            .collect::<Option<_>>()?;
        Some(Self { hold, prints })
    }
}
