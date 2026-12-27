//! What this device keeps: a set of things that grows until the person leaves, but that a fact which says more takes the
//! place of what it covers. Neither their order nor a repeat says anything, so what two pages of one person kept is joined.
//! Most things are the talk's own, which the library keeps and reads. The rest are a [`Fact`] each, and the library keeps
//! them in one write with the talk's.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use prodrome_json::FromJson;
use prosopon::{Facts, Root, Thing};
use serde::Serialize;
use viewtree::Whose;

use crate::meeting::{Kept, MailId, Seat};

/// The name that the relay gave the last letter of a delivery. A page that starts later reads on from there. The name of a
/// later letter is greater.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, FromJson)]
pub struct Position(String);

#[derive(Serialize, FromJson)]
#[serde(rename_all = "snake_case")]
enum Fact {
    /// A state of the seat. Of those that the device holds, the greatest is the seat.
    Seat(Kept),
    /// The last letter of a delivery to this talk. The greatest holds.
    Heard { talk: MailId, last: Position },
    /// A place as it was kept before it named its talk. It says nothing, so the next write takes it off the device.
    Read(Position),
}

/// What this program keeps beside the talk: the facts of one person alone.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Held {
    pub seat: Option<Kept>,
    /// The last letter that each talk has heard. A talk that begins has heard none, and reads its mailbox from the start.
    pub heard: BTreeMap<MailId, Position>,
}

impl From<&Seat> for Held {
    fn from(seat: &Seat) -> Self {
        Self {
            seat: Some(seat.into()),
            heard: BTreeMap::new(),
        }
    }
}

impl Facts for Held {
    fn read(thing: &Thing) -> Option<Self> {
        let fact = prodrome_json::from_str(thing.text().ok()?).ok()?;
        let (seat, heard) = match fact {
            Fact::Seat(seat) => (Some(seat), BTreeMap::new()),
            Fact::Heard { talk, last } => (None, [(talk, last)].into()),
            Fact::Read(_) => (None, BTreeMap::new()),
        };
        Some(Self { seat, heard })
    }

    fn join(mut self, other: Self) -> Self {
        for (talk, last) in other.heard {
            match self.heard.entry(talk) {
                Entry::Vacant(none) => _ = none.insert(last),
                Entry::Occupied(mut heard) if *heard.get() < last => _ = heard.insert(last),
                Entry::Occupied(_) => {}
            }
        }
        Self {
            seat: self.seat.max(other.seat),
            heard: self.heard,
        }
    }

    fn roots(&self) -> Vec<Root> {
        let root = |whose, fact: Fact| {
            let thing: Thing = serde_json::json!(fact).to_string().into();
            Root::of(whose, thing)
        };
        let seat = self.seat.iter().cloned().map(Fact::Seat);
        let heard = self.heard.iter().map(|(talk, last)| Fact::Heard {
            talk: talk.clone(),
            last: last.clone(),
        });
        let seat = seat.map(|fact| root(Whose::Person, fact));
        seat.chain(heard.map(|fact| root(Whose::Outside, fact)))
            .collect()
    }
}
