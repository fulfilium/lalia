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
use prodrome::event::{Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::exchange::{self, Peer};
use prodrome::fpl::{Instant, datetime_of, instant_of};
use prodrome::genesis::Genesis;
use prodrome::literal::{Datetime, ProdromeError};
use prodrome::schema::Schema as _;
use prodrome::schema::headed::Constructors;
use prodrome::sign::{Checks, KeyAdded, Proof, PublicKey, Registrar};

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

/// What a change added to a talk, for the device to keep: prints under their names, and names that the other program
/// has reported.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct News {
    pub prints: BTreeMap<Hash, String>,
    pub reached: BTreeSet<Hash>,
}

#[derive(Clone)]
pub struct Talk {
    genesis: Hash,
    me: Key,
    /// The other person's root key, which a meeting gave. No object can change it.
    them: PublicKey,
    /// Every object held. The ones that wait for a parent are in it, and no reading sees them.
    held: Rc<Dag<Event>>,
    /// What the other person has signed that they hold.
    peer: Rc<Peer>,
    /// The last letter to the other person. An answer that is equal to it would tell them nothing.
    sent: Option<Rc<Letter>>,
    /// What each person's root key proves in `held`. One root at a time: with both in one proof, each could speak for the
    /// other.
    mine: Rc<Proof>,
    theirs: Rc<Proof>,
    said: Rc<BTreeMap<Place, Message>>,
    taken: Taken,
}

/// An object under its name.
fn named(object: Envelope<Event>) -> (Hash, Envelope<Event>) {
    (seal_hash(&object), object)
}

/// The name of the talk that `genesis` begins.
#[must_use]
pub fn name_of(genesis: &Genesis) -> Hash {
    seal_hash(&Envelope::<Event>::Genesis(genesis.clone()))
}

/// What a person tells who waits for an answer to their invite. They know nobody who could read their report yet, so it is
/// for their own key, and the other program takes the objects alone.
pub fn waiting(genesis: &Genesis, me: &Key) -> Result<Letter, ProdromeError> {
    let held = Dag::from_iter(first(genesis, me));
    let letter = Peer::new([]).letter(&held, |name| held.print(name), PRINTS)?;
    Ok(me.write_to(me.public(), letter))
}

/// The keys that the writers of letters register: who offers to be the other person of a talk that has none yet.
#[must_use]
pub fn offered(letters: Vec<Letter>) -> BTreeSet<PublicKey> {
    let texts = letters.into_iter().flat_map(|letter| letter.prints);
    registered(read(texts).objects().values()).collect()
}

/// The objects that a stranger's texts are. The library drops a text that is none.
fn read(texts: impl IntoIterator<Item = String>) -> Dag<Event> {
    Dag::from_texts(&Constructors::default(), texts)
}

fn registered<'a>(
    objects: impl Iterator<Item = &'a Envelope<Event>>,
) -> impl Iterator<Item = PublicKey> {
    objects.filter_map(|object| {
        let Envelope::KeyAdded(added) = object else {
            return None;
        };
        Some(added.key.clone())
    })
}

/// The first objects of a person in the talk that `genesis` names: the genesis, and their key registered by itself.
fn first(genesis: &Genesis, me: &Key) -> [(Hash, Envelope<Event>); 3] {
    let (genesis, root) = named(Envelope::Genesis(genesis.clone()));
    let (added, registration) = named(Envelope::KeyAdded(KeyAdded {
        genesis,
        actor: me.actor().clone(),
        key: me.public().clone(),
    }));
    let signature = named(Envelope::Signed(me.sign(&added)));
    [(genesis, root), (added, registration), signature]
}

impl Talk {
    /// The talk that `genesis` names, entered by the person of `me`, who was given the other's root key.
    #[must_use]
    pub fn enter(genesis: &Genesis, me: Key, them: PublicKey) -> Self {
        let first = first(genesis, &me);
        let genesis = first[0].0;
        let held = Dag::from_iter(first);
        let [mine, theirs] = prove(&held, [me.public(), &them]);
        let mut talk = Self {
            genesis,
            me,
            them,
            held: Rc::new(held),
            peer: Rc::new(Peer::new([])),
            sent: None,
            mine,
            theirs,
            said: Rc::default(),
            taken: Taken::Nobody,
        };
        talk.read();
        talk
    }

    /// Joins what a device kept of this talk, or what another program of the same person wrote.
    pub fn join(&mut self, prints: impl IntoIterator<Item = String>, reached: &BTreeSet<Hash>) {
        // A page is told of what it kept itself too.
        let before = Rc::clone(&self.peer);
        Rc::make_mut(&mut self.peer).extend(reached.iter().copied());
        let (prints, _) = self.add(read(prints).objects());
        if !prints.is_empty() {
            [self.mine, self.theirs] = prove(&self.held, [self.me.public(), &self.them]);
        }
        if !prints.is_empty() || self.peer != before {
            self.read();
        }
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

    /// This talk, with my word that I took the other person. The same person taken the same way is the same object.
    pub(crate) fn taking(mut self, how: How) -> Self {
        let root = self.them.clone();
        let says = match how {
            How::Sight(sight) => Says::TookBySight { root, sight },
            How::Voice => Says::TookByVoice { root },
        };
        let actor = self.me.actor().clone();
        // Nobody asks when it was, and a time of its own would make each program of mine write another object.
        let event = Event::of(format!("{actor}-took"), Datetime::EPOCH, actor, says);
        let taking = self.sign(event);
        self.take(&taking);
        self
    }

    /// `event` as I sign it on top of what is held: its change, and my signature on that.
    fn sign(&self, event: Event) -> BTreeMap<Hash, Envelope<Event>> {
        let (name, change) = named(Envelope::Change(Change {
            genesis: self.genesis,
            deps: self.held.tips().into_iter().collect(),
            event: Arc::new(event),
        }));
        let signature = named(Envelope::Signed(self.me.sign(&name)));
        BTreeMap::from([(name, change), signature])
    }

    /// Whether a phone of neither person has registered itself in the talk.
    #[must_use]
    pub fn has_another(&self) -> bool {
        registered(self.held.objects().values())
            .any(|key| key != *self.me.public() && key != self.them)
    }

    /// Writes `words` at `now`, or a moment after my last message when the clock went back.
    pub fn say(
        &mut self,
        words: &Words,
        now: DateTime<chrono::Utc>,
    ) -> Result<News, ProdromeError> {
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
        let signed = self.sign(event);
        let news = News {
            prints: self.take(&signed),
            reached: BTreeSet::new(),
        };
        self.read();
        Ok(news)
    }

    /// What to tell the other program when the two can reach each other, owed or not.
    pub fn tell(&mut self) -> Result<Letter, ProdromeError> {
        let letter = self.letter(PRINTS)?;
        Ok(self.send(letter))
    }

    /// What to tell it after `say`: the new message alone. Its next report shows whether an earlier one is missing.
    pub fn telling(&mut self, news: &News) -> Result<Letter, ProdromeError> {
        let prints = news.prints.values().cloned().collect();
        let letter = exchange::Letter {
            prints,
            ..self.letter(0)?
        };
        Ok(self.send(letter))
    }

    fn letter(&self, limit: usize) -> Result<exchange::Letter, ProdromeError> {
        let held = &self.held;
        self.peer.letter(held, |name| held.print(name), limit)
    }

    fn send(&mut self, letter: exchange::Letter) -> Letter {
        let letter = self.me.write_to(&self.them, letter);
        self.sent = Some(Rc::new(letter.clone()));
        letter
    }

    /// What `peer` is owed by what is held here.
    fn owed(&self, peer: &Peer) -> Option<exchange::Letter> {
        let held = &self.held;
        let owed = peer.tell(held, |name| held.print(name), PRINTS);
        // A set refuses only for an object that rests on itself, and no text holds its own hash.
        owed.ok().flatten()
    }

    /// Joins letters: all their prints, and what their writers report to me. The other person is answered once. Whoever
    /// else reports to me is answered by that report alone, and nothing is kept of it: it is how another phone learns whom
    /// I took.
    pub fn hear(&mut self, letters: Vec<Letter>) -> (News, Vec<Letter>) {
        let (mut texts, mut reached) = (Vec::new(), BTreeSet::new());
        let mut others = BTreeMap::new();
        for letter in letters {
            texts.extend(letter.prints);
            match letter.report.open(self.me.public()) {
                Ok((writer, report)) if writer == self.them => {
                    let before = self.peer.names().clone();
                    let peer = Rc::make_mut(&mut self.peer);
                    peer.hear(report);
                    reached.extend(peer.names().difference(&before).copied());
                }
                Ok((writer, report)) => {
                    others.insert(writer, report);
                }
                // It is for another reader, or nobody signed it.
                Err(_) => {}
            }
        }
        let prints = self.take(read(texts).objects());
        if !prints.is_empty() || !reached.is_empty() {
            self.read();
        }
        let mut answers = Vec::new();
        for (writer, report) in others {
            let mut other = Peer::new([]);
            other.hear(report);
            let owed = self.owed(&other);
            answers.extend(owed.map(|letter| self.me.write_to(&writer, letter)));
        }
        if let Some(letter) = self.owed(&self.peer) {
            let last = self.sent.clone();
            let letter = self.send(letter);
            if last.is_none_or(|last| *last != letter) {
                answers.push(letter);
            }
        }
        (News { prints, reached }, answers)
    }

    /// Adds objects that arrived or that I signed, and answers the prints of those that were not held.
    fn take(&mut self, objects: &BTreeMap<Hash, Envelope<Event>>) -> BTreeMap<Hash, String> {
        let (prints, joined) = self.add(objects);
        if !joined.is_empty() {
            for proof in [&mut self.mine, &mut self.theirs] {
                Rc::make_mut(proof).grow(&self.held, &joined);
            }
        }
        prints
    }

    /// The prints of the objects that were not held, and the names that the proofs do not cover yet.
    fn add(
        &mut self,
        objects: &BTreeMap<Hash, Envelope<Event>>,
    ) -> (BTreeMap<Hash, String>, Vec<Hash>) {
        let new = objects.iter().filter(|(name, _)| !self.held.holds(name));
        let new: BTreeMap<_, _> = new.map(|(name, it)| (*name, it.clone())).collect();
        if new.is_empty() {
            return (BTreeMap::new(), Vec::new());
        }
        let prints = new.iter();
        let prints = prints.map(|(name, object)| (*name, canonical_envelope(object)));
        let prints = prints.collect();
        (prints, Rc::make_mut(&mut self.held).grow(new))
    }

    /// Reads what is held again.
    fn read(&mut self) {
        let me = self.me.public();
        // A message has arrived when the other program holds it with my signature on it.
        let reached = self.peer.reached(&self.held).into_iter();
        let names = reached.flat_map(|reach| reach.iter().collect::<Vec<_>>());
        let arrived: BTreeSet<Hash> = names
            .filter_map(|name| self.held.get(name))
            .filter_map(|object| {
                let Envelope::Signed(signed) = object else {
                    return None;
                };
                (signed.key == *me).then_some(signed.object)
            })
            .collect();
        let mut said = BTreeMap::new();
        for (name, event) in proven(&self.held, &self.mine) {
            let by = By::Me(if arrived.contains(name) {
                Reached::Them
            } else {
                Reached::Here
            });
            said.extend(message(*name, event, me, by));
        }
        let shown = self.me.shown(&self.genesis);
        let sight_of_me = shown.read_by(&self.them);
        let mut taken = Taken::Nobody;
        for (name, event) in proven(&self.held, &self.theirs) {
            let says = match event.body() {
                Says::Said { .. } => Taken::Nobody,
                Says::TookBySight { root, .. } | Says::TookByVoice { root } if *root != *me => {
                    Taken::Another
                }
                Says::TookBySight { sight, .. } if *sight == sight_of_me => Taken::MeBySight,
                Says::TookBySight { .. } | Says::TookByVoice { .. } => Taken::MeByVoice,
            };
            taken = taken.max(says);
            said.extend(message(*name, event, &self.them, By::Them));
        }
        (self.said, self.taken) = (Rc::new(said), taken);
    }
}

/// What each of `roots` proves in `dag`. Each signature is checked once for both, where [`Proof::grow`] would check it once
/// for each.
fn prove(dag: &Dag<Event>, roots: [&PublicKey; 2]) -> [Rc<Proof>; 2] {
    let checks = Checks::new(dag.objects().len());
    roots.map(|root| {
        let registrar = Registrar::Roots(BTreeSet::from([root.clone()]));
        Rc::new(Proof::through(dag, &registrar, &checks))
    })
}

fn proven<'a>(
    dag: &'a Dag<Event>,
    proof: &'a Proof,
) -> impl Iterator<Item = (&'a Hash, &'a Event)> {
    let objects = dag.objects().iter();
    let events = objects.filter_map(|(name, object)| Some((name, object.event()?)));
    events.filter(|(name, _)| proof.proves(name))
}

/// The message that `event` is, when it is one.
fn message(name: Hash, event: &Event, root: &PublicKey, by: By) -> Option<(Place, Message)> {
    let Says::Said { text } = event.body() else {
        return None;
    };
    let (at, root, words) = (instant_of(event.at()), root.clone(), text.clone());
    Some((Place { at, name, root }, Message { by, words }))
}
