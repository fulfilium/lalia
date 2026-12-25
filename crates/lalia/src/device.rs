//! What this device keeps: a set of things that grows until the person leaves, but that a new state of the seat takes the
//! place of the old one. Neither their order nor a repeat says anything, so what two pages of one person kept is joined. Most things are the talk's own, which its shelf reads and
//! writes. The rest are a [`Fact`] each.

use prodrome_json::FromJson;
use prosopon::Thing;
use serde::Serialize;

use crate::letter::Position;
use crate::meeting::Kept;

#[derive(Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
    /// A state of the seat. Of those that the device holds, the greatest is the seat.
    Seat(Kept),
    /// The last of some letters, whose objects were kept with it. The greatest holds.
    Read(Position),
}

impl From<Fact> for Thing {
    fn from(fact: Fact) -> Self {
        serde_json::json!(fact).to_string().into()
    }
}

/// What some things say together.
#[derive(Clone, Default)]
pub struct Held {
    pub seat: Option<Kept>,
    /// The last letter that was read.
    pub read: Option<Position>,
    /// The things of the talk. Its shelf drops what it cannot read.
    pub talk: Vec<Thing>,
}

impl Held {
    #[must_use]
    pub fn read(things: &[Thing]) -> Self {
        let mut held = Self::default();
        for thing in things {
            let fact = thing.text().ok().map(prodrome_json::from_str);
            match fact {
                Some(Ok(Fact::Seat(seat))) => held.seat = held.seat.max(Some(seat)),
                Some(Ok(Fact::Read(read))) => held.read = held.read.max(Some(read)),
                Some(Err(_)) | None => held.talk.push(thing.clone()),
            }
        }
        held
    }
}
