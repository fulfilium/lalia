//! One person's side of an open talk: what they read, what they write, and what they have not seen.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use prosopon::ToastKind;
use viewtree::Scroll;

use crate::app::{Ask, Effect, keep, post, show_field};
use crate::flags::Store;
use crate::letter::Letter;
use crate::said::Words;
use crate::talk::{Message, Place, Talk};

const NO_CLOCK: &str = "Not sent: the clock of this device is not set. Set it, then send again.";

/// The box that a message is written in.
pub(crate) const DRAFT: &str = "draft";

/// Whether the reader sees the last message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    AtTheEnd,
    FurtherUp,
}

/// Where a message stands that arrived out of view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unseen {
    /// Before one that was shown already. It is not drawn until the person asks, because it would move what they read.
    Above,
    /// After the last one, where a reader further up does not see it.
    Below,
}

#[derive(Clone)]
pub struct Chat {
    pub talk: Talk,
    pub unseen: BTreeMap<Place, Unseen>,
    pub draft: String,
    pub reader: Reader,
}

pub(crate) const END: Effect = Effect::Scroll { to: Scroll::End };

impl Chat {
    /// The talk with its reader at the end.
    #[must_use]
    pub fn open(talk: Talk) -> Self {
        Self {
            talk,
            unseen: BTreeMap::new(),
            draft: String::new(),
            reader: Reader::AtTheEnd,
        }
    }

    /// The messages that stand on the page.
    #[must_use]
    pub fn shown(&self) -> BTreeMap<Place, Message> {
        let said = self.talk.said().iter();
        said.filter(|(place, _)| self.unseen.get(place) != Some(&Unseen::Above))
            .map(|(place, message)| (place.clone(), message.clone()))
            .collect()
    }

    /// The words leave the box, and the caret stays in it. A press carries no time, so the program asks for it.
    pub(crate) fn send(&mut self) -> Vec<Effect> {
        let words = Words::try_from(std::mem::take(&mut self.draft)).ok();
        let time = words.map(|words| Effect::Timer {
            ask: Ask::Time(words),
            after: 0,
        });
        let focus = Effect::Focus {
            field: DRAFT.to_owned(),
        };
        time.into_iter().chain([focus]).collect()
    }

    pub(crate) fn sent(&mut self, words: &Words, now: DateTime<Utc>) -> Vec<Effect> {
        match self.talk.say(words.clone(), now) {
            Ok(news) => {
                self.unseen.clear();
                vec![keep(&news), post(self.talk.tell()), END]
            }
            Err(_) => self.unsent(words),
        }
    }

    /// Gives the words back to the box.
    pub(crate) fn unsent(&mut self, words: &Words) -> Vec<Effect> {
        words.as_str().clone_into(&mut self.draft);
        vec![Effect::Toast {
            words: NO_CLOCK.to_owned(),
            kind: ToastKind::Error,
        }]
    }

    pub(crate) fn hear(&mut self, letter: Letter) -> Vec<Effect> {
        let ((news, answer), follow) = self.reading(|talk| talk.hear(letter));
        let kept = std::iter::once(keep(&news));
        kept.chain(answer.map(post)).chain(follow).collect()
    }

    /// Another page of this person added to the device.
    pub(crate) fn join(&mut self, store: Store) -> Vec<Effect> {
        let ((), follow) = self.reading(|talk| talk.join(store.prints, &store.reached));
        follow.into_iter().collect()
    }

    /// Changes the talk by what arrived, and notes what the reader does not see of it. A reader at the end follows.
    fn reading<T>(&mut self, change: impl FnOnce(&mut Talk) -> T) -> (T, Option<Effect>) {
        let shown: BTreeSet<Place> = self.shown().into_keys().collect();
        let told = change(&mut self.talk);
        let (last, mut follow) = (shown.last(), None);
        for place in self.talk.said().keys() {
            if shown.contains(place) {
                continue;
            }
            if Some(place) < last {
                self.unseen.insert(place.clone(), Unseen::Above);
            } else {
                match self.reader {
                    Reader::AtTheEnd => follow = Some(END),
                    Reader::FurtherUp => {
                        self.unseen.insert(place.clone(), Unseen::Below);
                    }
                }
            }
        }
        (told, follow)
    }

    /// Goes to the first message that was not in view.
    pub(crate) fn show(&mut self) -> Option<Effect> {
        let (first, _) = std::mem::take(&mut self.unseen).pop_first()?;
        Some(show_field(first.row()))
    }

    pub(crate) fn reads(&mut self, reader: Reader) {
        self.reader = reader;
        match reader {
            Reader::AtTheEnd => self.unseen.retain(|_, place| *place == Unseen::Above),
            Reader::FurtherUp => {}
        }
    }
}
