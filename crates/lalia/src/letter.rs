//! What one program tells the other: a report, a request and an answer in one form.

use std::collections::BTreeSet;
use std::fmt;

use prodrome::event::Hash;
use prodrome::sign::{PublicKey, Signature, Signed};
use prodrome_json::FromJson;
use serde::Serialize;

use crate::key::Key;

/// `hold` names what covers everything the writer holds, and `prints` are objects that the reader may lack. The writer
/// signs `hold`, so a report is the word of one root. The prints carry their own signatures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub hold: BTreeSet<Hash>,
    pub prints: Vec<String>,
    signature: Signature,
}

/// A letter as JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, FromJson)]
pub struct Wire {
    hold: Vec<String>,
    prints: Vec<String>,
    signature: String,
}

impl From<Letter> for Wire {
    fn from(letter: Letter) -> Self {
        Self {
            hold: letter.hold.into_iter().map(Hash::to_hex).collect(),
            prints: letter.prints,
            signature: letter.signature.as_str().to_owned(),
        }
    }
}

/// The name that the relay gave the last letter of a delivery. The program keeps it with what the letters brought, and a
/// page that starts later reads on from there. The name of a later letter is greater.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
pub struct Position(String);

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The letters that came together.
#[derive(Clone, Debug)]
pub struct Delivery {
    pub letters: Vec<Letter>,
    /// How many there were that nobody who writes here can have meant: no key opened them, or they are no letters.
    pub unopened: usize,
    pub position: Position,
}

#[derive(FromJson)]
struct DeliveryWire {
    letters: Vec<String>,
    unopened: usize,
    position: String,
}

impl Delivery {
    /// The delivery that the page hands over.
    #[must_use]
    pub fn read(frame: &str) -> Option<Self> {
        let wire: DeliveryWire = prodrome_json::from_str(frame).ok()?;
        let texts = wire.letters.len();
        let letters: Vec<Letter> = wire
            .letters
            .iter()
            .filter_map(|text| Letter::read(text))
            .collect();
        Some(Self {
            unopened: wire.unopened + texts - letters.len(),
            letters,
            position: Position(wire.position),
        })
    }
}

/// What a report of `hold` in the talk that `genesis` begins is signed as. No object has a print like this one.
fn report(genesis: &Hash, hold: &BTreeSet<Hash>) -> Hash {
    let hold: Vec<String> = hold.iter().copied().map(Hash::to_hex).collect();
    let (genesis, hold) = (genesis.to_hex(), hold.join(" "));
    Hash::of_bytes(format!("report {genesis} {hold}").as_bytes())
}

impl Letter {
    #[must_use]
    pub fn signed(genesis: &Hash, by: &Key, hold: BTreeSet<Hash>, prints: Vec<String>) -> Self {
        let signature = by.sign(&report(genesis, &hold)).signature;
        Self {
            hold,
            prints,
            signature,
        }
    }

    /// Whether the owner of `root` reports this.
    #[must_use]
    pub fn is_by(&self, genesis: &Hash, root: &PublicKey) -> bool {
        let signed = Signed {
            object: report(genesis, &self.hold),
            key: root.clone(),
            signature: self.signature.clone(),
        };
        signed.verifies()
    }

    /// The letter that `text` is, or nothing: a text that is no letter changes nothing, and nobody is told its words.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let Wire {
            hold,
            prints,
            signature,
        } = prodrome_json::from_str(text).ok()?;
        let hold = hold.into_iter().map(|name| Hash::new(name).ok());
        Some(Self {
            hold: hold.collect::<Option<_>>()?,
            prints,
            signature: Signature::new(signature).ok()?,
        })
    }
}
