//! A talk, as one of its two people holds it.
//!
//! A talk is one set of objects and one reading for each person: the messages that person's root key proves. Two
//! programs that hold the same set read the same talk. An exchange joins the two sets.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use chrono::{DateTime, TimeDelta};
use prodrome::change::mk_change;
use prodrome::dag::Dag;
use prodrome::event::{Actor, Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::fpl::{Instant, datetime_of, instant_of};
use prodrome::genesis::Genesis;
use prodrome::literal::ProdromeError;
use prodrome::schema::Schema as _;
use prodrome::schema::headed::Constructors;
use prodrome::sign::{Checks, KeyAdded, Proof, PublicKey, Registrar, Secret};
use prodrome::store::Sender;

use crate::letter::Letter;
use crate::said::{Event, Says, Words};

/// How many checked signatures a program remembers.
const CHECKS: usize = 1 << 16;

/// Where a message of mine is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reached {
    /// It is here, and the other program has not said that it holds it.
    Here,
    /// The other program holds it.
    Them,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Me(Reached),
    Them,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub by: By,
    pub words: Words,
}

/// A message's place in the talk, the same for both people: the time its writer states, its name, and the root key
/// that it is read under.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

#[derive(Clone)]
pub struct Talk {
    genesis: Hash,
    me: Rc<Secret>,
    /// The other person's root key, which a meeting gave. No object can change it.
    them: PublicKey,
    /// Every print held, under the name computed from its text.
    prints: BTreeMap<Hash, String>,
    /// The names in the other program's last letter, which decide what to send it.
    theirs: BTreeSet<Hash>,
    /// Every object that the other program has ever covered by a name. It only grows, so a mark never goes away.
    reached: BTreeSet<Hash>,
    checks: Rc<Checks>,
    /// The largest set of the prints that is closed under parents.
    held: Rc<Dag<Event>>,
    said: Rc<BTreeMap<Place, Message>>,
}

/// A print under its name.
fn named(object: &Envelope<Event>) -> (Hash, String) {
    (seal_hash(object), canonical_envelope(object))
}

/// The name a person writes under. It tells nothing but the key, and the two people's names differ with no agreement.
fn actor(key: &PublicKey) -> Result<Actor, ProdromeError> {
    Actor::new(format!("k{}", key.as_str()))
}

impl Talk {
    /// The talk that `genesis` names, entered by the person of `me`, who was given the other's root key.
    pub fn enter(genesis: Genesis, me: Secret, them: PublicKey) -> Result<Self, ProdromeError> {
        let (genesis, first) = named(&Envelope::Genesis(genesis));
        let key = me.public();
        let (added, registration) = named(&Envelope::KeyAdded(KeyAdded {
            genesis,
            actor: actor(&key)?,
            key,
        }));
        let mut talk = Self {
            genesis,
            prints: BTreeMap::from([
                (genesis, first),
                (added, registration),
                named(&Envelope::Signed(me.sign(&added))),
            ]),
            me: Rc::new(me),
            them,
            theirs: BTreeSet::new(),
            reached: BTreeSet::new(),
            checks: Rc::new(Checks::new(CHECKS)),
            held: Rc::new(Dag::from_iter([])),
            said: Rc::default(),
        };
        talk.read();
        Ok(talk)
    }

    /// The messages, in the one order that both people see.
    #[must_use]
    pub fn said(&self) -> &BTreeMap<Place, Message> {
        &self.said
    }

    /// Writes `words` at `now`, or a moment after my last message when the clock went back.
    pub fn say(&mut self, words: Words, now: DateTime<chrono::Utc>) -> Result<(), ProdromeError> {
        let me = self.me.public();
        let last = self
            .said
            .keys()
            .rev()
            .find(|place| place.root == me)
            .map(|place| place.at + TimeDelta::milliseconds(1));
        let at = datetime_of(last.map_or(now.naive_utc(), |last| last.max(now.naive_utc())))?;
        let actor = actor(&me)?;
        // One key writes one message at one instant, so the two name it.
        let message = format!("{actor}-{}", instant_of(at).and_utc().timestamp_micros());
        let event = Event::of(message, at, actor, Says::Said { text: words });
        let (name, print) = named(&Envelope::Change(mk_change(
            self.genesis,
            Vec::new(),
            event,
        )?));
        self.prints
            .extend([(name, print), named(&Envelope::Signed(self.me.sign(&name)))]);
        self.read();
        Ok(())
    }

    /// What to tell the other program now.
    #[must_use]
    pub fn tell(&self) -> Letter {
        Letter {
            hold: self.held.tips(),
            prints: self
                .lacking()
                .map(|name| self.prints[name].clone())
                .collect(),
        }
    }

    /// Joins a letter, and answers it when it brought news: a print that was not held, or a report that shows that its
    /// writer lacks something.
    pub fn hear(&mut self, letter: Letter) -> Option<Letter> {
        let before = self.prints.len();
        // Prosopon pins a Prodrome that takes a stranger's prints under stated names. The revision with stage 1 of
        // `design-two-owners.md` takes the texts, and deletes this line.
        self.prints.extend(
            letter
                .prints
                .into_iter()
                .map(|text| (Hash::of_bytes(text.as_bytes()), text)),
        );
        self.theirs = letter.hold;
        self.read();
        (self.prints.len() > before || self.lacking().next().is_some()).then(|| self.tell())
    }

    /// The objects held that no name in `theirs` covers.
    fn lacking(&self) -> impl Iterator<Item = &Hash> {
        let theirs = self.held.closure(self.theirs.iter().copied());
        self.held
            .objects()
            .keys()
            .filter(move |name| !theirs.contains(name))
    }

    /// Reads what is held again.
    fn read(&mut self) {
        let prints = self
            .prints
            .iter()
            .map(|(name, print)| (*name, Ok(print.clone().into_bytes())));
        let held = Dag::from_prints(&Constructors::default(), prints, Sender::Stranger).interior();
        self.reached
            .extend(held.closure(self.theirs.iter().copied()));
        let me = self.me.public();
        let read = |dag: &Dag<Event>, root: &PublicKey| said(dag, root, &self.checks);
        // What has arrived is what the other program reads as mine from the objects that it holds.
        let objects = held
            .objects()
            .iter()
            .filter(|(name, _)| self.reached.contains(*name));
        let arrived = read(
            &objects
                .map(|(name, object)| (*name, object.clone()))
                .collect(),
            &me,
        );
        let by_me = |place: &Place| {
            By::Me(if arrived.contains_key(place) {
                Reached::Them
            } else {
                Reached::Here
            })
        };
        let mine = read(&held, &me).into_iter().map(|(place, words)| {
            (
                place.clone(),
                Message {
                    by: by_me(&place),
                    words,
                },
            )
        });
        let theirs = read(&held, &self.them).into_iter().map(|(place, words)| {
            (
                place,
                Message {
                    by: By::Them,
                    words,
                },
            )
        });
        self.said = Rc::new(mine.chain(theirs).collect());
        self.held = Rc::new(held);
    }
}

/// The messages that `root` proves in `dag`. One root at a time: with both in one list, each could speak for the other.
fn said(dag: &Dag<Event>, root: &PublicKey, checks: &Checks) -> BTreeMap<Place, Words> {
    let proof = Proof::through(
        dag,
        &Registrar::Roots(BTreeSet::from([root.clone()])),
        checks,
    );
    let proven = dag.objects().iter().filter(|(name, _)| proof.proves(name));
    proven
        .filter_map(|(name, object)| {
            let event = object.event()?;
            let Says::Said { text } = event.body();
            Some((
                Place {
                    at: instant_of(event.at()),
                    name: *name,
                    root: root.clone(),
                },
                text.clone(),
            ))
        })
        .collect()
}
