//! The program of one phone: the page that stands, and what it does with what it is told.

use std::collections::BTreeSet;

use chrono::{DateTime, FixedOffset, Utc};
use prodrome_json::{At, FromJson, Refused};
use prosopon::{Keeping, Never, Reply, answered};
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::kit::Reading;
use viewtree::state::ObjectKey;
use viewtree::{Answer, Beside, Frontier, Handle, Node, Program, ReadAt, Scroll, Source, Subs};

use crate::chat::{Chat, END, Reader, refusal};
use crate::device::{Fact, Held};
use crate::flags::{Device, Flags, Fresh};
use crate::letter::{Delivery, Letter};
use crate::meeting::{Broken, How, Kept, Line, Link, Numbers, Seat, Whom};
use crate::said::Words;
use crate::talk::{By, Reached, Taken, Talk, name_of, offered, waiting};
use crate::view;
use prodrome::sign::PublicKey;

const NO_ROOM: &str =
    "This phone could not keep that. Free some space, or it is gone when you close this page.";

const BARRED: &str =
    "This browser does not let the page keep anything. This talk is gone when you close the page.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Here,
    /// The person asked for it, and nothing has answered yet.
    Trying,
    Away,
}

/// What a person seldom wants stands shut, one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Elsewhere,
    Leave,
}

/// Why the link that a person opened led nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Astray {
    /// A part of it is missing.
    Broken,
    /// It invites, and there is a talk here already.
    Busy,
    /// It answers an invite that this program did not send.
    NotMine,
}

/// The page that stands. Each is made from what the device holds and the link that was opened, in [`open`].
#[derive(Clone)]
pub enum Stage {
    /// No talk.
    Nobody(Fresh),
    /// The talk was left. The device forgets it, and then the page starts again.
    Left,
    Inviting {
        seat: Seat,
        /// Who offered to be the other person. Each is only a claim until the person's camera or ear confirms one.
        offers: BTreeSet<PublicKey>,
        typed: String,
    },
    /// The link of an answer was opened, and only the person knows whether their camera read it.
    Answered {
        seat: Seat,
        them: PublicKey,
        how: How,
    },
    Answering {
        seat: Seat,
        them: PublicKey,
        talk: Talk,
    },
    /// Numbers were typed on the phone of whoever sent the invite, and only the person can hear whether that is the one
    /// they are talking to.
    Asked {
        seat: Seat,
        them: PublicKey,
        talk: Talk,
    },
    /// The person who invited took another phone.
    Late(Seat),
    Talking(Chat),
    Astray(Astray, Box<Stage>),
}

#[derive(Clone)]
pub struct Model {
    pub address: String,
    pub zone: FixedOffset,
    pub network: Network,
    pub fold: Option<Fold>,
    pub stage: Stage,
}

#[derive(Clone)]
pub enum Msg {
    Invite,
    Copy,
    /// Opens or shuts a fold.
    Fold(Fold),
    /// The numbers as typed so far.
    Numbers(String),
    /// The camera read the answer.
    Take,
    /// The person who invited me says that the numbers opened the talk on their phone.
    TheirsOpened,
    /// The camera did not read it: back to the invite.
    Decline,
    GoOn,
    Leave,
    NotKept(&'static str),
    /// The device keeps more than when this page opened.
    Added(Held),
    Typed(String),
    Send,
    /// The words that were sent, with the time at which they were.
    Sent(Words, DateTime<Utc>),
    /// The words that were sent while the clock told no time.
    Unsent(Words),
    Heard(Delivery),
    /// Show the messages that are not in view.
    Show,
    /// Show what leaving means.
    WhatNow,
    /// The person knows that a letter could not be opened.
    LeftOut,
    /// Look for the network now.
    TryNow,
    /// The stream of letters is open.
    Opened,
    /// The stream was given up, or a letter was answered or not.
    Network(Network),
    Reader(Reader),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    Time(Words),
    Post,
    Keep,
}

viewtree::kinded!(Ask: Time, Post, Keep);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stream {
    Letters,
    Device,
}

viewtree::kinded!(Stream: Letters, Device);

/// What the page tells of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Local {
    /// Whether the reader sees the end of the page.
    End,
}

viewtree::kinded!(Local: End);

pub(crate) type Effect = prosopon::Effect<Ask, String, Never>;
type Slot = prosopon::Slot<Local, Ask, Stream>;
type Input<B> = prosopon::Input<Never, Local, Ask, Stream, B>;

pub(crate) fn post(line: &Line, letter: &Letter) -> Effect {
    Effect::Post {
        ask: Ask::Post,
        path: line.to_string(),
        body: letter.print(),
    }
}

pub(crate) fn keep(fact: Fact) -> Effect {
    Effect::Keep {
        ask: Ask::Keep,
        things: vec![fact.into()],
    }
}

fn sit(seat: &Seat) -> Effect {
    keep(Fact::Seat(seat.into()))
}

pub(crate) fn show_field(field: String) -> Effect {
    Effect::Scroll {
        to: Scroll::Into { field },
    }
}

fn inviting(seat: Seat) -> Stage {
    Stage::Inviting {
        seat,
        offers: BTreeSet::new(),
        typed: String::new(),
    }
}

/// The page for what the device holds.
fn resume(device: Device) -> (Stage, Vec<Effect>) {
    match device {
        Device::Empty(fresh) => (Stage::Nobody(fresh), Vec::new()),
        Device::Talk(seat, store) => {
            let seat = *seat;
            let talk = |them: &PublicKey| {
                let mut talk = seat.talk(them);
                talk.join(store.prints.clone(), &store.reached);
                talk
            };
            match seat.whom.clone() {
                Whom::Awaited => (inviting(seat), Vec::new()),
                Whom::Inviter(them) => {
                    let talk = talk(&them);
                    answering(seat, them, talk)
                }
                Whom::Took(them, _) | Whom::TakenBy(them) => {
                    let chat = {
                        let talk = talk(&them);
                        Chat::open(seat, talk)
                    };
                    (Stage::Talking(chat), vec![END])
                }
            }
        }
    }
}

/// The page that says why a link was not followed, over the page of the device.
fn astray(why: Astray, device: Device) -> (Stage, Vec<Effect>) {
    let (next, effects) = resume(device);
    (Stage::Astray(why, Box::new(next)), effects)
}

/// The person who invited me has taken me, and it is them.
fn meet(seat: Seat, them: PublicKey, talk: Talk) -> (Stage, Vec<Effect>) {
    let seat = seat.with(Whom::TakenBy(them));
    let kept = sit(&seat);
    (Stage::Talking(Chat::open(seat, talk)), vec![kept, END])
}

/// The page of a person who answered, once their program has read `talk`. Only a camera opens the talk by itself. After
/// numbers the page asks, because a person who changed the invite could have typed them too.
fn answering(seat: Seat, them: PublicKey, talk: Talk) -> (Stage, Vec<Effect>) {
    match talk.taken() {
        Taken::Another => (Stage::Late(seat), Vec::new()),
        Taken::MeBySight => meet(seat, them, talk),
        Taken::MeByVoice => (Stage::Asked { seat, them, talk }, Vec::new()),
        Taken::Nobody => (Stage::Answering { seat, them, talk }, Vec::new()),
    }
}

/// The page that a person sees first: what the device holds, and what the link that they opened makes of it. A link
/// never takes the place of a person who was taken.
fn open(device: Device, link: Option<Result<Link, Broken>>) -> (Stage, Vec<Effect>) {
    let link = match link {
        None => return resume(device),
        Some(Err(Broken)) => return astray(Astray::Broken, device),
        Some(Ok(link)) => link,
    };
    match (link, device) {
        (Link::Invite { shared, inviter }, Device::Empty(Fresh { key, .. })) => {
            let whom = Whom::Inviter(inviter.clone());
            let after = None;
            let seat = Seat {
                key,
                shared,
                whom,
                after,
            };
            let talk = seat.talk(&inviter);
            let kept = sit(&seat);
            let (stage, effects) = answering(seat, inviter, talk);
            (stage, [kept].into_iter().chain(effects).collect())
        }
        (Link::Invite { shared, .. }, Device::Talk(seat, store)) => {
            // The invite of the talk that is here, opened again, is no news.
            let here = shared == seat.shared;
            let device = Device::Talk(seat, store);
            if here {
                resume(device)
            } else {
                astray(Astray::Busy, device)
            }
        }
        (
            Link::Answer {
                genesis,
                answerer,
                shown,
            },
            Device::Talk(seat, store),
        ) => {
            let here = genesis == *seat.shared.genesis();
            match &seat.whom {
                Whom::Awaited if here => {
                    let how = How::Sight(shown.read_by(seat.key.public()));
                    let (seat, them) = (*seat, answerer);
                    (Stage::Answered { seat, them, how }, Vec::new())
                }
                Whom::Took(them, _) if here && *them == answerer => {
                    resume(Device::Talk(seat, store))
                }
                Whom::Awaited | Whom::Took(..) | Whom::Inviter(_) | Whom::TakenBy(_) => {
                    astray(Astray::NotMine, Device::Talk(seat, store))
                }
            }
        }
        (Link::Answer { .. }, device @ Device::Empty(_)) => astray(Astray::NotMine, device),
    }
}

impl Stage {
    fn seat(&self) -> Option<&Seat> {
        match self {
            Stage::Nobody(_) | Stage::Left => None,
            Stage::Inviting { seat, .. }
            | Stage::Answered { seat, .. }
            | Stage::Answering { seat, .. }
            | Stage::Asked { seat, .. }
            | Stage::Late(seat) => Some(seat),
            Stage::Talking(chat) => Some(&chat.seat),
            Stage::Astray(_, next) => next.seat(),
        }
    }
}

impl Model {
    /// Joins what the device keeps now. A seat that this page does not have was taken on another one, and this page
    /// starts again from it.
    fn join(&mut self, held: Held) -> Vec<Effect> {
        if held.seat > self.stage.seat().map(Kept::from) {
            let href = self.address.clone();
            return vec![Effect::Leave { href }];
        }
        self.chat(|chat| chat.join(held.store))
    }

    /// The link that this page shows as a code.
    #[must_use]
    pub fn link(&self) -> Option<String> {
        let link = match &self.stage {
            Stage::Inviting { seat, .. } => Link::Invite {
                shared: seat.shared.clone(),
                inviter: seat.key.public().clone(),
            },
            Stage::Answering { seat, .. } => Link::Answer {
                genesis: seat.shared.genesis().clone(),
                answerer: seat.key.public().clone(),
                shown: seat.key.shown(&name_of(seat.shared.genesis())),
            },
            Stage::Nobody(_)
            | Stage::Left
            | Stage::Answered { .. }
            | Stage::Asked { .. }
            | Stage::Late(_)
            | Stage::Talking(_)
            | Stage::Astray(..) => return None,
        };
        Some(format!("{}#{link}", self.address))
    }

    fn chat(&mut self, act: impl FnOnce(&mut Chat) -> Vec<Effect>) -> Vec<Effect> {
        if let Stage::Talking(chat) = &mut self.stage {
            act(chat)
        } else {
            Vec::new()
        }
    }

    /// Takes the owner of `them` as the other person of the talk that `seat` invited to.
    fn take(&mut self, seat: Seat, them: &PublicKey, how: How) -> Vec<Effect> {
        let seat = seat.with(Whom::Took(them.clone(), how));
        let mut talk = seat.talk(them);
        let told = talk.tell().into_iter();
        let told = told.map(|letter| post(&seat.line(), &letter));
        let effects = [sit(&seat), END].into_iter().chain(told).collect();
        (self.stage, self.fold) = (Stage::Talking(Chat::open(seat, talk)), None);
        effects
    }

    fn type_numbers(&mut self, words: String) -> Vec<Effect> {
        if let Stage::Inviting { typed, .. } = &mut self.stage {
            *typed = words;
        }
        let mut effects = self.compare();
        if let Stage::Inviting { typed, .. } = &self.stage
            && Numbers::read(typed).is_some()
        {
            // What is said about these numbers stands under the box, and the fold for stopping under that.
            effects.push(show_field(view::LEAVE.to_owned()));
        }
        effects
    }

    /// Takes the one who offered whose numbers were typed, when there is one.
    fn compare(&mut self) -> Vec<Effect> {
        let Stage::Inviting {
            seat,
            offers,
            typed,
        } = &self.stage
        else {
            return Vec::new();
        };
        let typed = Numbers::read(typed);
        let same = |them: &&PublicKey| {
            typed == Some(Numbers::of(seat.shared.genesis(), seat.key.public(), them))
        };
        match offers.iter().find(same).cloned() {
            Some(them) => self.take(seat.clone(), &them, How::Voice),
            None => Vec::new(),
        }
    }
}

pub struct Lalia;

impl Program for Lalia {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Flags;
    type Slot = Slot;
    type Sub = prosopon::Sub<Local, Never>;

    fn init(flags: Flags) -> (Model, Vec<Effect>) {
        let (stage, effects) = open(flags.device, flags.link);
        let model = Model {
            address: flags.address,
            zone: flags.zone,
            network: Network::Here,
            fold: None,
            stage,
        };
        (model, effects)
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Invite => {
                let Stage::Nobody(Fresh { key, shared }) = model.stage.clone() else {
                    return Vec::new();
                };
                let whom = Whom::Awaited;
                let after = None;
                let seat = Seat {
                    key,
                    shared,
                    whom,
                    after,
                };
                let effects = vec![sit(&seat)];
                model.stage = inviting(seat);
                effects
            }
            Msg::Copy => {
                let link = model.link();
                link.map(|text| Effect::Copy { text }).into_iter().collect()
            }
            Msg::Fold(fold) => {
                model.fold = (model.fold != Some(fold)).then_some(fold);
                Vec::new()
            }
            Msg::Numbers(words) => model.type_numbers(words),
            Msg::Take => {
                let Stage::Answered { seat, them, how } = model.stage.clone() else {
                    return Vec::new();
                };
                model.take(seat, &them, how)
            }
            Msg::TheirsOpened => {
                let Stage::Asked { seat, them, talk } = model.stage.clone() else {
                    return Vec::new();
                };
                let (stage, effects) = meet(seat, them, talk);
                (model.stage, model.fold) = (stage, None);
                effects
            }
            Msg::Decline => {
                if let Stage::Answered { seat, .. } = &model.stage {
                    model.stage = inviting(seat.clone());
                    model.fold = Some(Fold::Elsewhere);
                }
                Vec::new()
            }
            Msg::GoOn => {
                let Stage::Astray(_, next) = model.stage.clone() else {
                    return Vec::new();
                };
                model.stage = *next;
                vec![END]
            }
            Msg::Leave => {
                (model.stage, model.fold) = (Stage::Left, None);
                vec![Effect::Forget]
            }
            Msg::NotKept(why) => vec![refusal(why)],
            Msg::Added(held) => model.join(held),
            Msg::Typed(draft) => model.chat(|chat| {
                chat.draft = draft;
                Vec::new()
            }),
            Msg::Send => model.chat(Chat::send),
            Msg::Sent(words, now) => model.chat(|chat| chat.sent(&words, now)),
            Msg::Unsent(words) => model.chat(|chat| chat.unsent(&words)),
            Msg::Show => model.chat(|chat| chat.show().into_iter().collect()),
            Msg::WhatNow => {
                model.fold = Some(Fold::Leave);
                vec![show_field(view::LEAVE.to_owned())]
            }
            Msg::Reader(reader) => model.chat(|chat| {
                chat.reads(reader);
                Vec::new()
            }),
            Msg::LeftOut => model.chat(|chat| {
                chat.unopened = 0;
                Vec::new()
            }),
            Msg::Heard(delivery) => model.hear(delivery),
            Msg::Opened => {
                model.network = Network::Here;
                model.tell()
            }
            Msg::TryNow => {
                model.network = Network::Trying;
                model.tell()
            }
            Msg::Network(network) => {
                model.network = network;
                Vec::new()
            }
        }
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }

    fn holds(msg: &Msg) -> Option<Source<Slot>> {
        matches!(msg, Msg::Reader(_)).then_some(Source::Slot(Slot::Held(Local::End)))
    }

    /// My messages that have not arrived. A letter that says that one has arrived answers me, so it is not held back as
    /// news that would move the page.
    fn unanswered(model: &Model) -> BTreeSet<ObjectKey> {
        let Stage::Talking(chat) = &model.stage else {
            return BTreeSet::new();
        };
        let said = chat.talk.said().iter();
        said.filter(|(_, message)| message.by == By::Me(Reached::Here))
            .map(|(place, _)| ObjectKey(place.name.to_hex()))
            .collect()
    }

    fn subscriptions(model: &Model) -> Subs<Slot, Self::Sub> {
        let letters = |line: &Line| prosopon::stream(Stream::Letters, line.to_string());
        let sources = match &model.stage {
            // What is still being kept belongs to the talk that was left.
            Stage::Left => return Subs::default(),
            Stage::Nobody(_) | Stage::Answered { .. } | Stage::Late(_) | Stage::Astray(..) => {
                Vec::new()
            }
            Stage::Inviting { seat, .. }
            | Stage::Answering { seat, .. }
            | Stage::Asked { seat, .. } => vec![letters(&seat.line())],
            Stage::Talking(chat) => {
                vec![
                    letters(&chat.seat.line()),
                    prosopon::watch(Local::End, Local::End),
                ]
            }
        };
        let device = prosopon::device(Stream::Device);
        sources.into_iter().chain([device]).collect()
    }
}

impl Model {
    /// Tells the other program what this one holds and what it seems to lack.
    fn tell(&mut self) -> Vec<Effect> {
        let (line, letter) = match &mut self.stage {
            Stage::Inviting { seat, .. } => {
                (seat.line(), waiting(seat.shared.genesis(), &seat.key))
            }
            Stage::Answering { seat, talk, .. } | Stage::Asked { seat, talk, .. } => {
                (seat.line(), talk.tell())
            }
            Stage::Talking(chat) => (chat.seat.line(), chat.talk.tell()),
            Stage::Nobody(_)
            | Stage::Left
            | Stage::Answered { .. }
            | Stage::Late(_)
            | Stage::Astray(..) => return Vec::new(),
        };
        let letter = letter.into_iter();
        letter.map(|letter| post(&line, &letter)).collect()
    }

    fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        match &mut self.stage {
            Stage::Inviting { seat, offers, .. } => {
                offers.extend(offered(delivery.letters));
                offers.remove(seat.key.public());
                self.compare()
            }
            Stage::Answering { seat, them, talk } | Stage::Asked { seat, them, talk } => {
                let (news, answers) = talk.hear(delivery.letters);
                let kept = keep(Fact::brought(&news, delivery.position));
                let answers = answers.iter().map(|letter| post(&seat.line(), letter));
                let first: Vec<_> = [kept].into_iter().chain(answers).collect();
                let (stage, effects) = answering(seat.clone(), them.clone(), talk.clone());
                self.stage = stage;
                first.into_iter().chain(effects).collect()
            }
            Stage::Talking(chat) => chat.hear(delivery),
            Stage::Nobody(_)
            | Stage::Left
            | Stage::Answered { .. }
            | Stage::Late(_)
            | Stage::Astray(..) => Vec::new(),
        }
    }
}

/// What the page says, read once. What cannot be read is not heard.
fn heard(input: Input<viewtree::Text>) -> Option<Msg> {
    match input {
        Input::Heard {
            ask: Stream::Letters,
            frame,
            ..
        } => Delivery::read(&frame).map(Msg::Heard),
        Input::Added { things, .. } => Held::read(&things).map(Msg::Added),
        Input::Kept { keeping, .. } => match keeping {
            Keeping::Kept => None,
            Keeping::NoRoom => Some(Msg::NotKept(NO_ROOM)),
            Keeping::Barred => Some(Msg::NotKept(BARRED)),
        },
        Input::Opened {
            ask: Stream::Letters,
        } => Some(Msg::Opened),
        Input::Lost {
            ask: Stream::Letters,
        } => Some(Msg::Network(Network::Away)),
        Input::Answered {
            ask: Ask::Time(words),
            answer,
        } => {
            let now = answered::<i64>(answer)
                .ok()
                .and_then(DateTime::from_timestamp_millis);
            Some(match now {
                Some(now) => Msg::Sent(words, now),
                None => Msg::Unsent(words),
            })
        }
        Input::Answered {
            ask: Ask::Post,
            answer,
        } => Some(Msg::Network(match answer {
            Answer::Done { .. } | Answer::Refused { .. } => Network::Here,
            Answer::Unreached => Network::Away,
        })),
        Input::Held {
            ask: Local::End,
            reading: Reading::Val { v },
            ..
        } => {
            let seen = answered::<bool>(v).ok()?;
            Some(Msg::Reader(if seen {
                Reader::AtTheEnd
            } else {
                Reader::FurtherUp
            }))
        }
        Input::Held {
            ask: Local::End,
            reading: Reading::Loading | Reading::Error { .. },
            ..
        }
        | Input::Answered { ask: Ask::Keep, .. }
        | Input::Heard {
            ask: Stream::Device,
            ..
        }
        | Input::Opened {
            ask: Stream::Device,
        }
        | Input::Lost {
            ask: Stream::Device,
        } => None,
        Input::Context(never) => match never {},
    }
}

/// An input as the host prints it. The device keeps what the other person wrote too, and the library takes all that is kept
/// for this person's own, which is shown at once (entry 44 of `docs/what-was-missing.md`).
pub struct Outside(prosopon::Input<Never, Handle, Handle, Handle, Beside>);

impl FromJson for Outside {
    fn read(at: At<'_>) -> Result<Self, Refused> {
        at.read().map(Self)
    }
}

impl Frontier for Outside {
    fn at(&self) -> ReadAt {
        match &self.0 {
            prosopon::Input::Added { things, .. }
                if !things
                    .iter()
                    .filter_map(Fact::read)
                    .any(|fact| fact.is_mine()) =>
            {
                ReadAt::Unsaid
            }
            input => input.at(),
        }
    }
}

impl Hosted for Lalia {
    type Told = prosopon::Effect<Handle, String, Never>;
    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = Outside;
    fn input(Outside(input): Outside, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        input.resolve(ask).and_then(|input| heard(input.bare()))
    }

    type Reply = Reply<Handle, Handle>;
    fn reply(
        reply: Self::Reply,
        text: Vec<u8>,
        ask: impl FnOnce(Handle) -> Option<Slot>,
    ) -> Option<Msg> {
        reply.resolve(ask).and_then(|reply| heard(reply.with(text)))
    }
}
