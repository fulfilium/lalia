//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use chrono::DateTime;
use prosopon::ToastKind;
use viewtree::Moment;

use crate::app::{Effect, post};
use crate::letter::Delivery;
use crate::meeting::Seat;
use crate::said::{Unfit, Words};
use crate::talk::Talk;

const NO_CLOCK: &str = "Not sent: the clock of this device is not set. Set it, then send again.";

/// The box that a message is written in.
pub(crate) const DRAFT: &str = "draft";

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
    pub draft: String,
    /// How many letters could not be opened since the person last said that they know.
    pub unopened: usize,
    pub seat: Seat,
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
        }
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
        let told = told.iter().map(|letter| post(&self.seat.line(), letter));
        told.collect()
    }

    pub(crate) fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        self.unopened += delivery.unopened;
        let answers = self.talk.hear(delivery.letters);
        let answers = answers.iter();
        answers
            .map(|letter| post(&self.seat.line(), letter))
            .collect()
    }
}
