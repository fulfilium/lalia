//! What a person who has a seat is in: the seat, and the talk that it begins.

use chrono::DateTime;
use prodrome::exchange::{self, SignedReport};
use prodrome::fpl::datetime_of;
use prodrome::sign::PublicKey;
use prosopon::{Line, Thing};
use prosopon_store::run::Run;
use viewtree::Moment;
use viewtree::live::{Heard, Live, Msg, Reach, Spoken};
use viewtree::state::ObjectKey;

use crate::device::{Held, Position};
use crate::key::Shown;
use crate::meeting::{How, Kept, Mail, Numbers, Seat, Whom};
use crate::said::{Says, Unfit, Words};
use crate::talk::{Place, Read, Talk, begin};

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
    talk: Live<Talk>,
    run: Run,
    /// Where the letters go, and which of them this talk had heard when it began. The page counts on from there by itself.
    pub mail: Mail,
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
    Answering(&'a PublicKey, &'a Shown),
    /// Numbers were typed on the phone of whoever sent the invite, and only the person can hear whether that is the one
    /// they are talking to.
    Asked(&'a PublicKey),
    /// The person who invited took another phone.
    Late,
    Talking(&'a Read),
    /// The talk has stopped at a write that it could not make, and says why.
    Broke(&'a str),
}

impl Room {
    /// The talk of `seat`, with what the page knew before, what the device holds, and nothing typed.
    #[must_use]
    pub fn enter(seat: Seat, held: Held, things: Vec<Thing>, run: Run) -> Self {
        let talk = begin(&seat, held, things, run);
        let facts = talk.facts().ok();
        let after = facts.and_then(|held| held.heard.get(&seat.id())).cloned();
        Self {
            mail: seat.mail(after),
            talk,
            seat,
            run,
            typed: String::new(),
            unopened: 0,
        }
    }

    #[must_use]
    pub fn talk(&self) -> &Live<Talk> {
        &self.talk
    }

    fn read(&self) -> Result<&Read, &str> {
        self.talk.known().map(|known| &known.said.value)
    }

    /// Where the relay is.
    ///
    /// # Errors
    /// The talk has stopped, in these words.
    pub fn relay(&self) -> Result<Reach<String>, &str> {
        self.talk.other(self.seat.reader().as_str())
    }

    #[must_use]
    pub fn stands(&self) -> Stands<'_> {
        let read = match self.read() {
            Ok(read) => read,
            Err(words) => return Stands::Broke(words),
        };
        match &self.seat.whom {
            Whom::Awaited => Stands::Inviting {
                offered: self.offers(read).next().is_some(),
            },
            Whom::Took(..) | Whom::TakenBy(_) => Stands::Talking(read),
            Whom::Inviter { them, shown } => match self.taken(read, shown) {
                Taken::Nobody => Stands::Answering(them, shown),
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

    /// Whom the other person has signed that they took. `shown` is what this phone's answer shows.
    fn taken(&self, read: &Read, shown: &Shown) -> Taken {
        let me = self.seat.key.public();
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
        if let Whom::Inviter { them, .. } = &self.seat.whom {
            self.seat.whom = Whom::TakenBy(them.clone());
            self.talk.learn(Held::from(&self.seat));
        }
    }

    /// Only a camera opens the talk by itself. After numbers the page asks, because a person who changed the invite could
    /// have typed them too.
    fn sit(&mut self) {
        let Whom::Inviter { shown, .. } = &self.seat.whom else {
            return;
        };
        if self.read().map(|read| self.taken(read, shown)) == Ok(Taken::MeBySight) {
            self.believe();
        }
    }

    /// Who offered and has the numbers that were typed, when there is one.
    #[must_use]
    pub fn same(&self) -> Option<PublicKey> {
        let (typed, read) = (Numbers::read(&self.typed)?, self.read().ok()?);
        let (genesis, me) = (self.seat.shared.genesis(), self.seat.key.public());
        let same = |them: &&PublicKey| typed == Numbers::of(genesis, me, them);
        self.offers(read).find(same).cloned()
    }

    /// The talk of this seat once `them` was taken. It is on the same phone, which is as full as it was.
    #[must_use]
    pub fn take(&self, them: PublicKey, how: How) -> Self {
        let seat = self.seat.clone().with(Whom::Took(them, how));
        // The new seat takes the place of this one, also before the device has said that it has this one.
        let mut room = Self::enter(seat, Held::from(&self.seat), Vec::new(), self.run);
        room.talk = room.talk.on_the_device_of(&self.talk);
        room
    }

    /// Whether another page of this person has a later seat, which this one then has to start again from.
    #[must_use]
    pub fn is_past(&self) -> bool {
        let mine = Some(Kept::from(&self.seat));
        self.talk.facts().is_ok_and(|held| held.seat > mine)
    }

    /// What a holder said. A thing in the mailbox that is no letter was opened, and says nothing.
    pub fn hear(&mut self, spoken: Spoken<Line>) {
        if let Spoken::Other(_, Heard::Took(Line::Heard { things })) = &spoken {
            let reads = |thing: &Thing| thing.text().is_ok_and(|it| Letter::parse(it).is_ok());
            self.missed(things.iter().filter(|thing| !reads(thing)).count());
        }
        self.talk.step(Msg::Heard(spoken));
        self.sit();
    }

    /// The talk has heard the letters up to `last`, and so many of a delivery could not be opened.
    pub fn delivered(&mut self, last: Position, unopened: usize) {
        self.missed(unopened);
        self.talk.learn(Held {
            seat: None,
            heard: [(self.seat.id(), last)].into(),
        });
    }

    /// So many letters could not be opened. Before the talk there is no message to miss.
    fn missed(&mut self, letters: usize) {
        if let Stands::Talking(_) = self.stands() {
            self.unopened += letters;
        }
    }

    /// The person asks for the relay now.
    pub fn look(&mut self) {
        self.talk.step(Msg::Try);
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
        self.talk
            .step(Msg::Write(Talk::said(Says::Said { text }), at));
        self.typed.clear();
        true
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
