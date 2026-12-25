//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use std::collections::{BTreeMap, BTreeSet};

use chrono::DateTime;
use prosopon::ToastKind;
use viewtree::{Answer, Moment};

use crate::app::{Effect, carried, posts};
use crate::letter::Delivery;
use crate::meeting::Seat;
use crate::said::{Unfit, Words};
use crate::talk::{Place, Talk};

const NO_CLOCK: &str = "Not sent: the clock of this device is not set. Set it, then send again.";

/// The box that a message is written in.
pub(crate) const DRAFT: &str = "draft";

/// What the relay has answered to the posts of one message. The greatest holds, so the order of the answers does not
/// matter: what it took once is with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Relayed {
    Refused,
    Took,
}

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
    pub draft: String,
    /// How many letters could not be opened since the person last said that they know.
    pub unopened: usize,
    pub seat: Seat,
    relayed: BTreeMap<Place, Relayed>,
}

impl Chat {
    /// The talk with nothing typed.
    #[must_use]
    pub fn open(seat: Seat, talk: Talk) -> Self {
        Self {
            talk,
            draft: String::new(),
            unopened: 0,
            seat,
            relayed: BTreeMap::new(),
        }
    }

    /// Whether the relay has refused my message at `place` and never taken it. One that has arrived was not refused.
    #[must_use]
    pub fn refused(&self, place: &Place) -> bool {
        self.relayed.get(place) == Some(&Relayed::Refused) && self.talk.going().contains(place)
    }

    /// The relay answered a post that carried `places`.
    pub(crate) fn posted(&mut self, places: &BTreeSet<Place>, answer: &Answer) {
        let relayed = match answer {
            Answer::Done { .. } => Relayed::Took,
            Answer::Refused { .. } => Relayed::Refused,
            Answer::Unreached => return,
        };
        for place in places {
            let known = self.relayed.entry(place.clone()).or_insert(relayed);
            *known = relayed.max(*known);
        }
    }

    /// Tells the other program what this one holds. What goes again with that is not refused until the relay says so.
    pub(crate) fn tell(&mut self) -> Vec<Effect> {
        let letters = self.talk.tell();
        for place in letters.iter().flat_map(|it| carried(it, self.talk.going())) {
            if self.relayed.get(&place) == Some(&Relayed::Refused) {
                self.relayed.remove(&place);
            }
        }
        posts(&self.seat.line(), &letters, self.talk.going())
    }

    /// The message in the box, or why there is none to send.
    pub fn words(&self) -> Result<Words, Unfit> {
        Words::try_from(self.draft.clone())
    }

    /// The words leave the box once they are said, and the caret stays in it.
    pub(crate) fn send(&mut self, pressed: Moment) -> Vec<Effect> {
        let Ok(words) = self.words() else {
            return Vec::new();
        };
        let effects = self.say(&words, pressed);
        let focus = Effect::Focus {
            field: DRAFT.to_owned(),
        };
        effects.into_iter().chain([focus]).collect()
    }

    fn say(&mut self, words: &Words, pressed: Moment) -> Vec<Effect> {
        let now = DateTime::from_timestamp_millis(pressed.0);
        let Some(told) = now.and_then(|now| self.talk.say(words, now).ok()) else {
            return vec![Effect::Toast {
                words: NO_CLOCK.to_owned(),
                kind: ToastKind::Error,
            }];
        };
        self.draft.clear();
        posts(&self.seat.line(), &told, self.talk.going())
    }

    pub(crate) fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        self.unopened += delivery.unopened;
        let answers = self.talk.hear(delivery.letters);
        posts(&self.seat.line(), &answers, self.talk.going())
    }
}
