//! A talk, as one of its two people holds it.
//!
//! A talk is one set of objects and one reading for each person: the messages that person's root key proves. Two
//! programs that hold the same set read the same talk. An exchange joins the two sets.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta};
use prodrome::change::Change;
use prodrome::dag::Dag;
use prodrome::event::{Envelope, Hash, seal_hash};
use prodrome::fpl::{Instant, datetime_of, instant_of};
use prodrome::genesis::Genesis;
use prodrome::literal::{Datetime, ProdromeError};
use prodrome::schema::Schema as _;
use prodrome::schema::headed::Constructors;
use prodrome::sign::{KeyAdded, PublicKey};
use prosopon::Thing;
use prosopon_store::signed::{Holder, Letters, Shelf};

use crate::key::Key;
use crate::letter::Letter;
use crate::meeting::How;
use crate::said::{Event, Says, Words};

/// How many bytes of prints one letter carries: under half of what the relay takes, because quoting and padding add to them.
const PRINTS: usize = 100 << 10;

/// Where a message of mine is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reached {
    /// It is here, and the other program has not said that it holds it.
    Here,
    /// The other program holds it.
    Them,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum By {
    Me(Reached),
    Them,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Message {
    pub by: By,
    pub words: Words,
}

/// What the other person has signed about whom they took. A person who was invited reads it. The greatest of all that
/// was signed holds, so the order in which the objects came does not matter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Taken {
    /// Nobody yet, as far as is known here.
    Nobody,
    Another,
    /// Me, by the numbers that they typed. Whoever changed the invite on its way can say this too.
    MeByVoice,
    /// Me, and their camera read my phone, so they are the person who stood before it.
    MeBySight,
}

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

/// One person's side of a talk: the shelf that holds it, and what the shelf's words say.
#[derive(Clone)]
pub struct Talk {
    genesis: Hash,
    me: Key,
    /// The other person's root key, which a meeting gave. No object can change it.
    them: PublicKey,
    shelf: Rc<Shelf<Event>>,
    said: Rc<BTreeMap<Place, Message>>,
    taken: Taken,
}

/// The name of the talk that `genesis` begins.
#[must_use]
pub fn name_of(genesis: &Genesis) -> Hash {
    seal_hash(&Envelope::<Event>::Genesis(genesis.clone()))
}

/// What a person tells who waits for an answer to their invite. They know nobody who could read their report yet, so it is
/// for their own key, and the other program takes the objects alone.
#[must_use]
pub fn waiting(genesis: &Genesis, me: &Key) -> Vec<Letter> {
    Talk::enter(genesis, me.clone(), me.public().clone()).tell()
}

/// The keys that the writers of letters register: who offers to be the other person of a talk that has none yet.
#[must_use]
pub fn offered(letters: Vec<Letter>) -> BTreeSet<PublicKey> {
    let texts = letters.into_iter().flat_map(|letter| letter.prints);
    let objects: Dag<Event> = Dag::from_texts(&Constructors::default(), texts);
    registered(&objects).collect()
}

fn registered(objects: &Dag<Event>) -> impl Iterator<Item = PublicKey> {
    objects.objects().values().filter_map(|object| {
        let Envelope::KeyAdded(added) = object else {
            return None;
        };
        Some(added.key.clone())
    })
}

/// `object`, and the signature of `me` on it.
fn signed(me: &Key, object: Envelope<Event>) -> [Envelope<Event>; 2] {
    let signature = Envelope::Signed(me.sign(&seal_hash(&object)));
    [object, signature]
}

/// What a shelf answers. It refuses only an object that rests on itself, and no text holds its own hash.
fn answered<T: Default>(answer: Result<T, ProdromeError>) -> T {
    answer.unwrap_or_default()
}

impl Talk {
    /// The talk that `genesis` names, entered by the person of `me`, who was given the other's root key.
    #[must_use]
    pub fn enter(genesis: &Genesis, me: Key, them: PublicKey) -> Self {
        Self::begin(genesis, me, them, [])
    }

    /// The talk of a person who took the other one, and says so in it.
    #[must_use]
    pub fn taking(genesis: &Genesis, me: Key, them: PublicKey, how: How) -> Self {
        let root = them.clone();
        let says = match how {
            How::Sight(sight) => Says::TookBySight { root, sight },
            How::Voice => Says::TookByVoice { root },
        };
        let actor = me.actor().clone();
        // Nobody asks when it was, and a time of its own would make each program of mine write another object.
        let event = Event::of(format!("{actor}-took"), Datetime::EPOCH, actor, says);
        let change = Envelope::Change(Change {
            genesis: name_of(genesis),
            deps: Vec::new(),
            event: Arc::new(event),
        });
        Self::begin(genesis, me, them, [change])
    }

    /// The talk with my key registered by itself, and with `words`, which every program of mine writes alike.
    fn begin(
        genesis: &Genesis,
        me: Key,
        them: PublicKey,
        words: impl IntoIterator<Item = Envelope<Event>>,
    ) -> Self {
        let name = name_of(genesis);
        let added = Envelope::KeyAdded(KeyAdded {
            genesis: name,
            actor: me.actor().clone(),
            key: me.public().clone(),
        });
        let first = [added].into_iter().chain(words);
        let first: Vec<_> = first.flat_map(|object| signed(&me, object)).collect();
        let shelf = Shelf::new(
            Constructors::default(),
            genesis.clone(),
            me.secret(),
            first,
            [them.clone()],
        );
        Self {
            genesis: name,
            me,
            them,
            shelf: Rc::new(shelf),
            said: Rc::default(),
            taken: Taken::Nobody,
        }
    }

    /// Joins what the device has of this talk, which this page or another one kept.
    pub fn join(&mut self, things: &[Thing]) {
        let asked = self.shelf.unkept();
        Rc::make_mut(&mut self.shelf).join(things);
        // What this page asked the device to keep is read already.
        if things.iter().any(|thing| !asked.contains(thing)) {
            self.read();
        }
    }

    /// What the device has not said that it keeps.
    #[must_use]
    pub fn unkept(&self) -> Vec<Thing> {
        self.shelf.unkept()
    }

    /// The messages, in the one order that both people see.
    #[must_use]
    pub fn said(&self) -> &BTreeMap<Place, Message> {
        &self.said
    }

    /// Whom the other person has said that they took. Who else has registered in the talk does not matter.
    #[must_use]
    pub fn taken(&self) -> Taken {
        self.taken
    }

    /// Whether a phone of neither person has registered itself in the talk.
    #[must_use]
    pub fn has_another(&self) -> bool {
        registered(self.shelf.held()).any(|key| key != *self.me.public() && key != self.them)
    }

    /// Writes `words` at `now`, or a moment after my last message when the clock went back, and tells the other program the
    /// new message alone. Its next report shows whether an earlier one is missing.
    pub fn say(
        &mut self,
        words: &Words,
        now: DateTime<chrono::Utc>,
    ) -> Result<Vec<Letter>, ProdromeError> {
        let me = self.me.public();
        let last = self
            .said
            .keys()
            .rev()
            .find(|place| place.root == *me)
            .map(|place| place.at + TimeDelta::milliseconds(1));
        let at = datetime_of(last.map_or(now.naive_utc(), |last| last.max(now.naive_utc())))?;
        let actor = self.me.actor().clone();
        // One key writes one message at one instant, so the two name it.
        let message = format!("{actor}-{}", instant_of(at).and_utc().timestamp_micros());
        let text = words.clone();
        let event = Event::of(message, at, actor, Says::Said { text });
        let held = Rc::make_mut(&mut self.shelf);
        let written = held.seal(event)?;
        let letters = held.tell(&written)?;
        // What `read` would add. Reading a long talk again takes longer than a press may.
        let place = Place {
            at: instant_of(at),
            name: written[0],
            root: self.me.public().clone(),
        };
        let (by, words) = (By::Me(Reached::Here), words.clone());
        Rc::make_mut(&mut self.said).insert(place, Message { by, words });
        Ok(letters.into_values().collect())
    }

    /// What to tell the other program when the two can reach each other, owed or not.
    pub fn tell(&mut self) -> Vec<Letter> {
        self.exchange(|shelf| shelf.greet(PRINTS))
    }

    /// Joins letters, and answers those who wrote them. Whoever is not the other person is answered by their own report
    /// alone, and nothing is kept of it: it is how another phone learns whom I took.
    pub fn hear(&mut self, letters: Vec<Letter>) -> Vec<Letter> {
        let before = self.shelf.unkept();
        let answers = self.exchange(|shelf| shelf.exchange(letters, PRINTS));
        if self.shelf.unkept() != before {
            self.read();
        }
        answers
    }

    fn exchange(
        &mut self,
        letters: impl FnOnce(&mut Shelf<Event>) -> Result<Letters, ProdromeError>,
    ) -> Vec<Letter> {
        let letters = letters(Rc::make_mut(&mut self.shelf));
        answered(letters).into_values().collect()
    }

    /// Reads the shelf again: one root key at a time, because with both in one list each could speak for the other.
    fn read(&mut self) {
        let (me, them) = (self.me.public(), &self.them);
        let mut said = BTreeMap::new();
        for write in answered(self.shelf.by(me)) {
            let by = By::Me(if write.with.contains(&Holder::Key(them.clone())) {
                Reached::Them
            } else {
                Reached::Here
            });
            said.extend(message(write.name, write.event, me, by));
        }
        let sight_of_me = self.me.shown(&self.genesis).read_by(them);
        let mut taken = Taken::Nobody;
        for write in answered(self.shelf.by(them)) {
            let says = match write.event.body() {
                Says::Said { .. } => Taken::Nobody,
                Says::TookBySight { root, .. } | Says::TookByVoice { root } if *root != *me => {
                    Taken::Another
                }
                Says::TookBySight { sight, .. } if *sight == sight_of_me => Taken::MeBySight,
                Says::TookBySight { .. } | Says::TookByVoice { .. } => Taken::MeByVoice,
            };
            taken = taken.max(says);
            said.extend(message(write.name, write.event, them, By::Them));
        }
        (self.said, self.taken) = (Rc::new(said), taken);
    }
}

/// The message that `event` is, when it is one.
fn message(name: Hash, event: &Event, root: &PublicKey, by: By) -> Option<(Place, Message)> {
    let Says::Said { text } = event.body() else {
        return None;
    };
    let (at, root, words) = (instant_of(event.at()), root.clone(), text.clone());
    Some((Place { at, name, root }, Message { by, words }))
}
