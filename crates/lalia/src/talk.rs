//! A talk, as one of its two people holds it.
//!
//! A talk is one set of objects and one reading for each person: the messages that person's root key proves. Two
//! programs that hold the same set read the same talk. An exchange joins the two sets.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta};
use prodrome::change::Change;
use prodrome::dag::Dag;
use prodrome::event::{Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::fpl::{Instant, datetime_of, instant_of};
use prodrome::genesis::Genesis;
use prodrome::literal::{Datetime, ProdromeError};
use prodrome::schema::Schema as _;
use prodrome::schema::headed::Constructors;
use prodrome::sign::{Checks, KeyAdded, Proof, PublicKey, Registrar};
use prodrome::store::Sender;

use crate::key::Key;
use crate::letter::Letter;
use crate::meeting::How;
use crate::said::{Event, Root, Says, Words};

/// How many bytes of prints one letter carries: under half of what the relay takes, because JSON and padding add to them.
const PRINTS: usize = 100 << 10;

/// How many checked signatures a program remembers.
const CHECKS: usize = 1 << 16;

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
    /// The names in the last report that the other person signed, which decide what to send.
    theirs: Rc<BTreeSet<Hash>>,
    /// Every object that the other person has ever signed that they hold. It only grows, so a mark never goes away.
    reached: Rc<BTreeSet<Hash>>,
    checks: Rc<Checks>,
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

/// The objects that `texts` are. A text that is no object is dropped, and so is an object that is not written in its one
/// form: this program would print it again under another name.
fn objects(texts: impl IntoIterator<Item = String>) -> BTreeMap<Hash, Envelope<Event>> {
    // `Dag::from_prints` takes each text under a stated name, also at the Prodrome's 74031eb, where a page takes texts
    // alone. A revision whose `Dag` takes them alone deletes this line (entry 22 of `docs/what-was-missing.md`).
    let named = texts
        .into_iter()
        .map(|text| (Hash::of_bytes(text.as_bytes()), Ok(text.into_bytes())));
    let read = Dag::<Event>::from_prints(&Constructors::default(), named, Sender::Stranger);
    let read = read.objects().iter();
    read.filter(|(name, object)| seal_hash(object) == **name)
        .map(|(name, object)| (*name, object.clone()))
        .collect()
}

/// What a person tells who waits for an answer to their invite: that they hold nothing of anybody else's.
#[must_use]
pub fn waiting(genesis: &Genesis, me: &Key) -> Letter {
    let first = first(genesis, me);
    let hold = Dag::from_iter(first.clone()).tips();
    let prints = first.iter().map(|(_, object)| canonical_envelope(object));
    Letter::signed(&first[0].0, me, hold, prints.collect())
}

/// The keys that the writers of letters register: who offers to be the other person of a talk that has none yet.
#[must_use]
pub fn offered(letters: Vec<Letter>) -> BTreeSet<PublicKey> {
    let prints = letters.into_iter().flat_map(|letter| letter.prints);
    registered(objects(prints).values()).collect()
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
        let mut held = Dag::from_iter([]);
        held.grow(BTreeMap::from(first));
        let mut talk = Self {
            genesis,
            me,
            them,
            held: Rc::new(held),
            theirs: Rc::default(),
            reached: Rc::default(),
            checks: Rc::new(Checks::new(CHECKS)),
            said: Rc::default(),
            taken: Taken::Nobody,
        };
        talk.read();
        talk
    }

    /// Joins what a device kept of this talk, or what another program of the same person wrote.
    pub fn join(&mut self, prints: impl IntoIterator<Item = String>, reached: &BTreeSet<Hash>) {
        // A page is told of what it kept itself too.
        if self.take(objects(prints)).is_empty() && reached.is_subset(&self.reached) {
            return;
        }
        self.reached = Rc::new(&*self.reached | reached);
        self.theirs = Rc::clone(&self.reached);
        self.read();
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
        let root = Root(self.them.clone());
        let says = match how {
            How::Sight(sight) => Says::TookBySight { root, sight },
            How::Voice => Says::TookByVoice { root },
        };
        let actor = self.me.actor().clone();
        // Nobody asks when it was, and a time of its own would make each program of mine write another object.
        let at = Datetime::new(1970, 1, 1, 0, 0, 0, 0).expect("a day of the calendar");
        let event = Event::of(format!("{actor}-took"), at, actor, says);
        let (_, taking) = self.sign(event);
        self.take(taking);
        self
    }

    /// `event` as I sign it on top of what is held: the name of its change, and the change with its signature.
    fn sign(&self, event: Event) -> (Hash, BTreeMap<Hash, Envelope<Event>>) {
        let (name, change) = named(Envelope::Change(Change {
            genesis: self.genesis,
            deps: self.held.tips().into_iter().collect(),
            event: Arc::new(event),
        }));
        let signature = named(Envelope::Signed(self.me.sign(&name)));
        (name, BTreeMap::from([(name, change), signature]))
    }

    /// Whether a phone of neither person has registered itself in the talk.
    #[must_use]
    pub fn has_another(&self) -> bool {
        registered(self.held.objects().values())
            .any(|key| key != *self.me.public() && key != self.them)
    }

    /// Writes `words` at `now`, or a moment after my last message when the clock went back.
    pub fn say(&mut self, words: Words, now: DateTime<chrono::Utc>) -> Result<News, ProdromeError> {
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
        let (name, signed) = self.sign(event);
        let news = News {
            prints: self.take(signed),
            reached: BTreeSet::new(),
        };
        // What I sign adds itself to the talk and changes nothing else, so the whole is not read again.
        let (at, root) = (instant_of(at), self.me.public().clone());
        let by = By::Me(Reached::Here);
        Rc::make_mut(&mut self.said).insert(Place { at, name, root }, Message { by, words });
        Ok(news)
    }

    /// What to tell the other program now.
    #[must_use]
    pub fn tell(&self) -> Letter {
        self.letter(&self.lacking())
    }

    /// What to tell it after `say`: the new message alone. Its next report shows whether an earlier one is missing.
    #[must_use]
    pub fn telling(&self, news: &News) -> Letter {
        self.letter(&news.prints.keys().copied().collect())
    }

    /// My report, with as many of `wanted` as fit. An object goes after what it rests on, so what arrives can be read, the
    /// next report covers it, and the next letter carries the rest.
    fn letter(&self, wanted: &BTreeSet<Hash>) -> Letter {
        let order = self.held.linearise().into_iter().flatten();
        let objects = order.filter(|name| wanted.contains(name));
        let prints = objects.filter_map(|name| self.held.get(name).map(canonical_envelope));
        let mut bytes = 0;
        let fit = prints.take_while(|print| {
            let fits = bytes == 0 || bytes + print.len() <= PRINTS;
            bytes += print.len();
            fits
        });
        let hold = self.held.tips();
        Letter::signed(&self.genesis, &self.me, hold, fit.collect())
    }

    /// Joins letters: all their prints, and what the other person reports in them. They are answered once, when they
    /// brought an object that was not held, or when a report shows that its writer lacks something. A report that the
    /// other person did not sign is answered and not believed: it is how another phone learns whom I took.
    pub fn hear(&mut self, mut letters: Vec<Letter>) -> (News, Option<Letter>) {
        let prints = letters.iter_mut();
        let prints = prints.flat_map(|letter| std::mem::take(&mut letter.prints));
        let prints = self.take(objects(prints));
        let (mut reached, mut lacking) = (BTreeSet::new(), BTreeSet::new());
        for letter in letters {
            let known = letter.hold.iter().copied();
            let known = known.filter(|name| self.held.objects().contains_key(name));
            let covered = self.held.closure(known);
            if letter.is_by(&self.genesis, &self.them) {
                self.theirs = Rc::new(letter.hold);
                reached.extend(covered.difference(&self.reached).copied());
            } else {
                let held = self.held.objects().keys();
                lacking.extend(held.filter(|name| !covered.contains(name)).copied());
            }
        }
        if !reached.is_empty() {
            self.reached = Rc::new(&*self.reached | &reached);
        }
        if !prints.is_empty() || !reached.is_empty() {
            self.read();
        }
        lacking.extend(self.lacking());
        let answered = !prints.is_empty() || !lacking.is_empty();
        let news = News { prints, reached };
        (news, answered.then(|| self.letter(&lacking)))
    }

    /// Adds objects, and answers the prints of those that were not held.
    fn take(&mut self, mut objects: BTreeMap<Hash, Envelope<Event>>) -> BTreeMap<Hash, String> {
        objects.retain(|name, _| !self.held.holds(name));
        let prints = objects.iter();
        let prints = prints.map(|(name, object)| (*name, canonical_envelope(object)));
        let prints: BTreeMap<_, _> = prints.collect();
        if !objects.is_empty() {
            Rc::make_mut(&mut self.held).grow(objects);
        }
        prints
    }

    /// The objects that the other program seems to lack. The last report that the other person signed decides it. A report
    /// with a name that is not held here cannot be read to its end, and then all that they ever reported counts.
    fn lacking(&self) -> BTreeSet<Hash> {
        let held = self.held.objects();
        let covered = if self.theirs.iter().all(|name| held.contains_key(name)) {
            Cow::Owned(self.held.closure(self.theirs.iter().copied()))
        } else {
            Cow::Borrowed(&*self.reached)
        };
        let names = held.keys().filter(|name| !covered.contains(name));
        names.copied().collect()
    }

    /// Reads what is held again.
    fn read(&mut self) {
        let me = self.me.public();
        // A message has arrived when the other program holds it with my signature on it.
        let reached = self.reached.iter().filter_map(|name| self.held.get(name));
        let arrived: BTreeSet<Hash> = reached
            .filter_map(|object| {
                let Envelope::Signed(signed) = object else {
                    return None;
                };
                (signed.key == *me).then_some(signed.object)
            })
            .collect();
        let mut said = BTreeMap::new();
        for (name, event) in proven(&self.held, me, &self.checks) {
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
        for (name, event) in proven(&self.held, &self.them, &self.checks) {
            let says = match event.body() {
                Says::Said { .. } => Taken::Nobody,
                Says::TookBySight { root, .. } | Says::TookByVoice { root } if root.0 != *me => {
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

/// The events that `root` proves in `dag`. One root at a time: with both in one list, each could speak for the other.
fn proven<'a>(
    dag: &'a Dag<Event>,
    root: &PublicKey,
    checks: &Checks,
) -> impl Iterator<Item = (&'a Hash, &'a Event)> + use<'a> {
    let registrar = Registrar::Roots(BTreeSet::from([root.clone()]));
    let proof = Proof::through(dag, &registrar, checks);
    let objects = dag.objects().iter();
    let events = objects.filter_map(|(name, object)| Some((name, object.event()?)));
    events.filter(move |(name, _)| proof.proves(name))
}

/// The message that `event` is, when it is one.
fn message(name: Hash, event: &Event, root: &PublicKey, by: By) -> Option<(Place, Message)> {
    let Says::Said { text } = event.body() else {
        return None;
    };
    let (at, root, words) = (instant_of(event.at()), root.clone(), text.clone());
    Some((Place { at, name, root }, Message { by, words }))
}
