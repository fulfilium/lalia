//! What this device keeps: a set of things that grows until the person leaves, but that a new state of the seat takes the
//! place of the old one. Neither their order nor a repeat says anything, so what two pages of one person kept is joined.
//! Most things are the talk's own, which the library's page keeps and reads. The rest are a [`Fact`] each.

use prodrome_json::FromJson;
use prosopon::Thing;
use serde::Serialize;

use crate::meeting::Kept;

/// The name that the relay gave the last letter of a delivery. A page that starts later reads on from there. The name of a
/// later letter is greater.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
pub struct Position(String);

#[derive(Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
    /// A state of the seat. Of those that the device holds, the greatest is the seat.
    Seat(Kept),
    /// The last letter of a delivery. The greatest holds.
    Read(Position),
}

impl From<Fact> for Thing {
    fn from(fact: Fact) -> Self {
        serde_json::json!(fact).to_string().into()
    }
}

/// What some things say together. The things of the talk say nothing here.
#[derive(Clone, Default)]
pub struct Held {
    pub seat: Option<Kept>,
    /// The last letter that was read.
    pub read: Option<Position>,
}

impl Held {
    #[must_use]
    pub fn read(things: &[Thing]) -> Self {
        let mut held = Self::default();
        let facts = things.iter().filter_map(|thing| thing.text().ok());
        for fact in facts.filter_map(|text| prodrome_json::from_str(text).ok()) {
            match fact {
                Fact::Seat(seat) => held.seat = held.seat.max(Some(seat)),
                Fact::Read(read) => held.read = held.read.max(Some(read)),
            }
        }
        held
    }
}
