//! The talk of one seat, as a page of shared state.
//!
//! A talk is one set of signed objects, and each device and each program holds a part of it. The library's page keeps
//! what the device lacks, sends what the other program lacks, and says of each write who has it. What is here is what
//! the objects mean, read under one key at a time: with two in one list each could speak for the other.

use std::collections::{BTreeMap, BTreeSet};

use prodrome::event::{Actor, Envelope, Hash, canonical, seal_hash};
use prodrome::fpl::{Instant, instant_of};
use prodrome::genesis::Genesis;
use prodrome::literal::Datetime;
use prodrome::schema::Schema as _;
use prodrome::schema::headed::Constructors;
use prodrome::sign::PublicKey;
use prosopon::{Line, Thing};
use prosopon_store::shelf::Recorded;
use prosopon_store::signed::{Shelf, Writer, added};
use viewtree::page::{Expresses, Writing};
use viewtree::replica::{Computes, Folds, Store as _};
use viewtree::state::{Holder, Part, Set, Writers};
use viewtree::{Parts, view};

use crate::meeting::{How, Seat, Whom};
use crate::said::{Event, Says, Words};

/// How many bytes of prints one letter carries: under half of what the relay takes, because quoting and padding add to them.
const PRINTS: usize = 100 << 10;

/// A message's place in the talk, the same for both people: the time its writer states, its name, and the root key
/// that it is read under.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub at: Instant,
    pub name: Hash,
    pub root: PublicKey,
}

impl Place {
    /// What the message's row is called on a page.
    #[must_use]
    pub fn row(&self) -> String {
        format!("{}-{}", self.name.to_hex(), self.root.as_str())
    }
}

/// What the objects of a talk say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    /// The messages, in the one order that both people see.
    pub said: BTreeMap<Place, Words>,
    /// Whom the other person has said that they took.
    pub took: Vec<Says>,
    /// Every key that registered itself. Each is only a claim to be the other person.
    pub keys: BTreeSet<PublicKey>,
}

/// The shared part: what the two people write.
pub struct Said;

impl Part for Said {
    type Value = Read;
    type Event = Says;
    type Key = ();
    const WRITERS: Writers = Writers::Commute;
    /// The shelf is read whole, with the names and the keys that an event alone does not have.
    fn apply(_: &mut Read, _: &Says) {}
    fn key(_: &Says) {}
}

impl Recorded for Said {
    type Kind = Event;

    fn vocabulary() -> Result<Constructors<Says>, String> {
        Ok(Constructors::default())
    }

    /// One key writes one message at one instant, so the two name it. Whom it took it says once.
    fn print(says: &Says, at: Datetime, actor: &str) -> Result<String, String> {
        let message = match says {
            Says::Said { .. } => instant_of(at).and_utc().timestamp_micros().to_string(),
            Says::TookBySight { .. } | Says::TookByVoice { .. } => "took".to_owned(),
        };
        let writer = Actor::new(actor).map_err(|refused| refused.to_string())?;
        let event = Event::of(format!("{actor}-{message}"), at, writer, says.clone());
        Ok(canonical(&event))
    }

    fn event(recorded: &Event) -> Option<Says> {
        Some(recorded.body().clone())
    }
}

impl Folds<Said> for Shelf<Said> {
    fn fold(&self) -> Result<Read, String> {
        let mut read = Read::default();
        for object in self.held().objects().values() {
            if let Envelope::KeyAdded(added) = object {
                read.keys.insert(added.key.clone());
            }
        }
        for root in self.roots() {
            for write in self.by(root).map_err(|refused| refused.to_string())? {
                match write.event.body() {
                    Says::Said { text } => {
                        let (at, name) = (instant_of(write.event.at()), write.name);
                        let root = root.clone();
                        read.said.insert(Place { at, name, root }, text.clone());
                    }
                    took if root != self.root() => read.took.push(took.clone()),
                    Says::TookBySight { .. } | Says::TookByVoice { .. } => {}
                }
            }
        }
        Ok(read)
    }
}

/// The page's state: what both write, and the instant of the last press.
#[derive(Parts)]
#[store(Shelf<Said>)]
#[expect(dead_code, reason = "a struct of parts is never a value")]
pub struct Talk {
    #[place(shared = "talk")]
    said: Said,
    #[place(view)]
    now: Set<u64>,
}

/// What a person writes, at the instant of their press, in ms since 1970.
#[derive(Clone)]
pub struct Write(pub Says, pub u64);

impl Expresses for Talk {
    type State = Talk;
    type Act = Write;
    type Effect = ();
    type Flags = Shelf<Said>;

    fn page() -> Writing<Talk, Write, (), Shelf<Said>> {
        Writing {
            init: |_| (Vec::new(), Vec::new()),
            act: |_, Write(says, at)| (Talk::now(at).then(Talk::said(says)), Vec::new()),
            // The program that holds this page draws it, with what it knows of the seat.
            view: |_| view! { Div [] },
            replica: |shelf| TalkReplica {
                store: shelf.clone(),
                said: Computes::tab(),
            },
            now: |known| known.now.value,
        }
    }
}

/// The name of the talk that `genesis` begins.
#[must_use]
pub fn name_of(genesis: &Genesis) -> Hash {
    seal_hash(&Envelope::<Event>::Genesis(genesis.clone()))
}

/// The talk that `seat` begins, with what the device holds of it. A person who took the other one says so in it, at no
/// time of its own, so each program of theirs writes the same object.
///
/// # Errors
/// Those of the library's shelf.
pub fn begin(seat: &Seat, things: Vec<Thing>) -> Result<Shelf<Said>, String> {
    let (genesis, me) = (seat.shared.genesis(), &seat.key);
    let them = seat.reader();
    let writer = Writer {
        actor: me.actor().clone(),
        secret: me.secret(),
        root: me.public().clone(),
        epoch: 0,
        letter: PRINTS,
    };
    let mine = [(me.actor().clone(), me.public().clone())];
    let first = added(genesis, &me.secret(), &mine);
    let mut shelf = Shelf::new(
        writer,
        genesis.clone(),
        first,
        [them.clone()],
        [them.clone()],
    )?;
    if let Whom::Took(root, how) = &seat.whom {
        let root = root.clone();
        let took = match *how {
            How::Sight(sight) => Says::TookBySight { root, sight },
            How::Voice => Says::TookByVoice { root },
        };
        shelf.seal(&took, 0)?;
    }
    shelf.join(&Holder::Device, &Line::Opened { things })?;
    Ok(shelf)
}
