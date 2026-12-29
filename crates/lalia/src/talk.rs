//! The talk of one seat, as shared parts of the library.
//!
//! A talk is one set of signed objects, and each device and each program holds a part of it. The library's [`Live`] keeps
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
use prosopon_store::Alongside;
use prosopon_store::objects::History;
use prosopon_store::people::People;
use prosopon_store::proof::{Keys, Signed, Writer, added};
use prosopon_store::run::Run;
use prosopon_store::shelf::{Folded, Recorded, Shelf};
use viewtree::Parts;
use viewtree::live::{Heard, Live, Msg, Spoken};
use viewtree::replica::Computes;
use viewtree::state::{Part, Writers};

use crate::device::Held;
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

impl Folded<Said, Signed> for Said {
    fn read(history: &History<'_, Event, Signed>) -> Result<Read, String> {
        let mut read = Read::default();
        for object in history.dag().held().map(|(_, object)| object) {
            if let Envelope::KeyAdded(added) = object {
                read.keys.insert(added.key.clone());
            }
        }
        for root in history.roots() {
            for write in history.by(root).map_err(|refused| refused.to_string())? {
                match write.event.body() {
                    Says::Said { text } => {
                        let (at, name) = (instant_of(write.event.at()), write.name);
                        let root = root.clone();
                        read.said.insert(Place { at, name, root }, text.clone());
                    }
                    took if root != history.root() => read.took.push(took.clone()),
                    Says::TookBySight { .. } | Says::TookByVoice { .. } => {}
                }
            }
        }
        Ok(read)
    }
}

/// What the two people share.
#[derive(Parts)]
#[store(Alongside<Shelf<Said, Signed, People>, Held>)]
#[expect(dead_code, reason = "a struct of parts is never a value")]
pub struct Talk {
    #[place(shared = "talk")]
    said: Said,
}

/// The name of the talk that `genesis` begins.
#[must_use]
pub fn name_of(genesis: &Genesis) -> Hash {
    seal_hash(&Envelope::<Event>::Genesis(genesis.clone()))
}

/// The talk that `seat` begins in the load of the page that `run` names, with what the device holds of it. The page knew
/// the facts `held` before, and the seat takes the place of the one among them. A person who took the other one says so in
/// it, at no time of its own, so each program of theirs writes the same object.
#[must_use]
pub fn begin(seat: &Seat, held: Held, things: Vec<Thing>, run: Run) -> Live<Talk> {
    let (genesis, me, them) = (seat.shared.genesis(), &seat.key, seat.reader());
    // The talk that begins when somebody is taken holds only what the device brings, which can be less than the talk
    // before it held. So each talk of a page is a run of its own, and each has another reader.
    let run = format!("{} {}", String::from(run), them.as_str());
    let run = Run::from(Hash::of_bytes(run.as_bytes()).to_digest());
    let writer = Writer {
        run,
        actor: me.actor().clone(),
        key: Keys {
            key: me.public().clone(),
            root: me.public().clone(),
            roots: [them.clone()].into(),
        },
        epoch: 0,
    };
    let mine = [(me.actor().clone(), me.public().clone())];
    let shelf = Shelf::among(
        &Constructors::default(),
        writer,
        genesis.clone(),
        added(genesis, &mine),
        [them.clone()],
        PRINTS,
    );
    let mut talk = Live::start(TalkReplica {
        store: Alongside::new(shelf, held),
        said: Computes::tab(),
    });
    if let Whom::Took(root, how) = &seat.whom {
        let root = root.clone();
        let took = match *how {
            How::Sight(sight) => Says::TookBySight { root, sight },
            How::Voice => Says::TookByVoice { root },
        };
        talk.step(Msg::Write(Talk::said(took), 0));
    }
    let opened = Heard::Took(Line::Opened { things });
    talk.step(Msg::Heard(Spoken::Device(opened)));
    talk.learn(seat.into());
    talk
}
