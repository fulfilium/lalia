//! What a person who has a seat is in: the seat, and the talk that it begins.

use std::collections::BTreeSet;

use chrono::DateTime;
use prodrome::exchange::{self, SignedReport};
use prodrome::fpl::datetime_of;
use prodrome::sign::PublicKey;
use prosopon::{Line, Thing};
use prosopon_store::signed::person;
use viewtree::page::{Heard, Model, Msg, Paged, Slot, Source, Syncing, Telling};
use viewtree::state::{Holder, ObjectKey};
use viewtree::{Moment, Program as _};

use crate::meeting::{How, Numbers, Seat, Whom};
use crate::said::{Says, Unfit, Words};
use crate::talk::{Place, Read, Talk, TalkKnown, Write, begin, name_of};

type Letter = exchange::Letter<SignedReport>;

/// What the other person has signed about whom they took. The greatest of all that was signed holds, so the order in
/// which the objects came does not matter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Taken {
    /// Nobody yet, as far as is known here.
    Nobody,
    Another,
    /// Me, by the numbers that they typed. Whoever changed the invite on its way can say this too.
    MeByVoice,
    /// Me, and their camera read my phone, so they are the person who stood before it.
    MeBySight,
}

#[derive(Clone)]
pub struct Room {
    pub seat: Seat,
    /// The library's page of the talk, or why there is none.
    talk: Result<Model<Talk>, String>,
    /// What stands in the box of this page: numbers while nobody was taken, then a message.
    pub typed: String,
    /// How many letters could not be opened since the person last said that they know.
    pub unopened: usize,
}

/// What a person who has a seat sees: a reading of the seat and of the talk together.
pub enum Stands<'a> {
    /// Nobody was taken. `offered` says whether a phone has answered.
    Inviting {
        offered: bool,
    },
    /// The person who invited took nobody, as far as is known here.
    Answering(&'a PublicKey),
    /// Numbers were typed on the phone of whoever sent the invite, and only the person can hear whether that is the one
    /// they are talking to.
    Asked(&'a PublicKey),
    /// The person who invited took another phone.
    Late,
    Talking(&'a Read),
    /// The library's page has stopped, and says why.
    Broke(&'a str),
}

impl Room {
    /// The talk of `seat`, with what the device holds of it and nothing typed.
    #[must_use]
    pub fn enter(seat: Seat, things: Vec<Thing>) -> Self {
        let talk = begin(&seat, things).map(|shelf| Paged::<Talk>::init(shelf).0);
        let mut room = Self {
            seat,
            talk,
            typed: String::new(),
            unopened: 0,
        };
        room.sit();
        room
    }

    /// The library's page of this talk, for the program that hands on what it listens to.
    pub(crate) fn talk(&self) -> Option<&Model<Talk>> {
        self.talk.as_ref().ok()
    }

    fn known(&self) -> Result<&TalkKnown, &str> {
        self.talk.as_ref().map_err(String::as_str)?.known()
    }

    #[must_use]
    pub fn stands(&self) -> Stands<'_> {
        let read = match self.known() {
            Ok(known) => &known.said.value,
            Err(words) => return Stands::Broke(words),
        };
        match &self.seat.whom {
            Whom::Awaited => Stands::Inviting {
                offered: self.offers(read).next().is_some(),
            },
            Whom::Took(..) | Whom::TakenBy(_) => Stands::Talking(read),
            Whom::Inviter(them) => match self.taken(read) {
                Taken::Nobody => Stands::Answering(them),
                Taken::Another => Stands::Late,
                // `sit` has taken a camera's word already.
                Taken::MeByVoice | Taken::MeBySight => Stands::Asked(them),
            },
        }
    }

    /// Who offers to be the other person.
    fn offers<'a>(&'a self, read: &'a Read) -> impl Iterator<Item = &'a PublicKey> {
        let me = self.seat.key.public();
        read.keys.iter().filter(move |key| *key != me)
    }

    fn taken(&self, read: &Read) -> Taken {
        let me = self.seat.key.public();
        let shown = self.seat.key.shown(&name_of(self.seat.shared.genesis()));
        let sight_of_me = shown.read_by(self.seat.reader());
        let taken = read.took.iter().map(|says| match says {
            Says::Said { .. } => Taken::Nobody,
            Says::TookBySight { root, .. } | Says::TookByVoice { root } if root != me => {
                Taken::Another
            }
            Says::TookBySight { sight, .. } if *sight == sight_of_me => Taken::MeBySight,
            Says::TookBySight { .. } | Says::TookByVoice { .. } => Taken::MeByVoice,
        });
        taken.max().unwrap_or(Taken::Nobody)
    }

    /// The person who invited me has taken me, and it is them.
    pub fn believe(&mut self) {
        if let Whom::Inviter(them) = &self.seat.whom {
            self.seat.whom = Whom::TakenBy(them.clone());
        }
    }

    /// Only a camera opens the talk by itself. After numbers the page asks, because a person who changed the invite could
    /// have typed them too.
    fn sit(&mut self) {
        let known = self.known().ok();
        if known.is_some_and(|known| self.taken(&known.said.value) == Taken::MeBySight) {
            self.believe();
        }
    }

    /// Who offered and has the numbers that were typed, when there is one.
    #[must_use]
    pub fn same(&self) -> Option<PublicKey> {
        let (typed, read) = (Numbers::read(&self.typed)?, &self.known().ok()?.said.value);
        let (genesis, me) = (self.seat.shared.genesis(), self.seat.key.public());
        let same = |them: &&PublicKey| typed == Numbers::of(genesis, me, them);
        self.offers(read).find(same).cloned()
    }

    /// The talk of this seat once `them` was taken.
    #[must_use]
    pub fn take(&self, them: PublicKey, how: How) -> Self {
        Self::enter(self.seat.clone().with(Whom::Took(them, how)), Vec::new())
    }

    /// What `holder` said. A thing in the mailbox that is no letter was opened, and says nothing.
    pub fn hear(&mut self, holder: Holder, heard: Heard<Line>) {
        if let (Holder::Other(_), Heard::Took(Line::Heard { things })) = (&holder, &heard) {
            let reads = |thing: &Thing| thing.text().is_ok_and(|it| Letter::parse(it).is_ok());
            self.missed(things.iter().filter(|thing| !reads(thing)).count());
        }
        self.step(Msg::Store(holder, heard));
        self.sit();
    }

    /// So many letters could not be opened. Before the talk there is no message to miss.
    pub fn missed(&mut self, letters: usize) {
        if let Stands::Talking(_) = self.stands() {
            self.unopened += letters;
        }
    }

    /// Whether the device has said that it has all of the talk.
    #[must_use]
    pub fn is_kept(&self) -> bool {
        let lines = self.talk().map(Paged::<Talk>::subscriptions);
        let device = lines
            .as_ref()
            .and_then(|lines| lines.get(&Slot::Store(Holder::Device)));
        matches!(device, Some(Source::Store(Telling { syncing: Syncing::Send { letter, .. }, .. })) if letter.is_empty())
    }

    /// Looks for the network now.
    pub fn look(&mut self) {
        self.step(Msg::Store(person(self.seat.reader()), Heard::Online));
    }

    fn step(&mut self, msg: Msg<Talk>) {
        if let Ok(talk) = &mut self.talk {
            Paged::<Talk>::update(talk, msg);
        }
    }

    /// The message in the box, or why there is none to send.
    pub fn words(&self) -> Result<Words, Unfit> {
        Words::try_from(self.typed.clone())
    }

    /// Says `text`. It answers whether `pressed` is a time that a message can have.
    pub fn say(&mut self, text: Words, pressed: Moment) -> bool {
        let at = DateTime::from_timestamp_millis(pressed.0);
        let fits = at.is_some_and(|at| datetime_of(at.naive_utc()).is_ok());
        let Some(at) = u64::try_from(pressed.0).ok().filter(|_| fits) else {
            return false;
        };
        self.step(Msg::Act(Write(Says::Said { text }, at)));
        self.typed.clear();
        true
    }

    /// Each write of mine that the other person's program has not said that it has.
    #[must_use]
    pub fn going(&self) -> BTreeSet<ObjectKey> {
        let own = self.known().ok().map(|known| known.said.own.values());
        let own = own.into_iter().flatten().flatten();
        let going = own.filter(|(_, write)| !write.standing.arrived());
        going.map(|(name, _)| name.clone()).collect()
    }

    /// Whether a phone of neither person has registered itself in the talk.
    #[must_use]
    pub fn has_another(&self, read: &Read) -> bool {
        self.offers(read).any(|key| key != self.seat.reader())
    }
}

/// The name that the store has for the message at `place`.
#[must_use]
pub fn key_of(place: &Place) -> ObjectKey {
    ObjectKey(place.name.to_hex())
}
