//! What this device keeps of a talk: a set of facts that only grows until the person leaves. Neither their order nor a
//! repeat says anything, so what two pages of one person kept is joined.

use std::collections::BTreeSet;

use prodrome::event::Hash;
use prodrome_json::FromJson;
use prosopon::Thing;
use serde::Serialize;
use viewtree::Whose;

use crate::letter::Position;
use crate::meeting::Kept;
use crate::talk::News;

#[derive(Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
    /// Each state that the seat had. The greatest holds.
    Seat(Kept),
    /// The prints of what this person wrote.
    Wrote(Vec<String>),
    /// What letters brought: prints, the names that the other program reported, and the last of these letters.
    Brought {
        prints: Vec<String>,
        reached: Vec<String>,
        read: Position,
    },
}

impl Fact {
    #[must_use]
    pub fn wrote(news: &News) -> Self {
        Self::Wrote(news.prints.values().cloned().collect())
    }

    #[must_use]
    pub fn brought(news: &News, read: Position) -> Self {
        Self::Brought {
            prints: news.prints.values().cloned().collect(),
            reached: news.reached.iter().copied().map(Hash::to_hex).collect(),
            read,
        }
    }

    #[must_use]
    pub fn read(thing: &Thing) -> Option<Self> {
        prodrome_json::from_str(thing.text().ok()?).ok()
    }

    /// Who made it: this person, on this page or another, or the other one.
    #[must_use]
    pub fn whose(&self) -> Whose {
        match self {
            Self::Seat(_) | Self::Wrote(_) => Whose::Person,
            Self::Brought { .. } => Whose::Outside,
        }
    }
}

impl From<Fact> for Thing {
    fn from(fact: Fact) -> Self {
        serde_json::json!(fact).to_string().into()
    }
}

/// The part of a talk that a device holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Store {
    pub prints: Vec<String>,
    pub reached: BTreeSet<Hash>,
}

/// What some facts say together.
#[derive(Clone, Default)]
pub struct Held {
    pub seat: Option<Kept>,
    pub store: Store,
    /// The last letter that was read.
    pub read: Option<Position>,
}

impl Held {
    /// What `things` say, or nothing when one of them is no fact of ours. Nobody is told its words.
    #[must_use]
    pub fn read(things: &[Thing]) -> Option<Self> {
        things.iter().try_fold(Self::default(), |mut held, thing| {
            match Fact::read(thing)? {
                Fact::Seat(seat) => held.seat = held.seat.max(Some(seat)),
                Fact::Wrote(prints) => held.store.prints.extend(prints),
                Fact::Brought {
                    prints,
                    reached,
                    read,
                } => {
                    let reached = reached.into_iter().map(|name| Hash::new(name).ok());
                    held.store
                        .reached
                        .extend(reached.collect::<Option<Vec<_>>>()?);
                    held.store.prints.extend(prints);
                    held.read = held.read.max(Some(read));
                }
            }
            Some(held)
        })
    }
}
