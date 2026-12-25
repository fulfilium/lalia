//! The program of one phone: the page that stands, and what it does with what it is told.

use std::collections::BTreeSet;

use prodrome::event::Hash;
use prosopon::{Keeping, Never, Politeness, Reply, Root, Thing, ToastKind};
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::state::ObjectKey;
use viewtree::{Answer, Beside, Handle, Moment, Node, Program, Scroll, Subs, Whose};

use crate::chat::Chat;
use crate::device::{Fact, Held};
use crate::flags::{Device, Flags, Fresh};
use crate::letter::{Delivery, Letter};
use crate::meeting::{Broken, How, Kept, Line, Link, Numbers, Seat, Whom};
use crate::talk::{Place, Taken, Talk, name_of, offered, waiting};
use crate::view;
use prodrome::sign::PublicKey;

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
    /// The person left this page. The device forgets what it holds, and then the page starts again. A device that
    /// refuses to leaves the person on the page that they left.
    Left(Box<Stage>),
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
    /// The person who invited took another phone. The talk holds their word that says so.
    Late {
        seat: Seat,
        talk: Talk,
    },
    Talking(Chat),
    Astray(Astray, Box<Stage>),
}

#[derive(Clone)]
pub struct Model {
    pub address: String,
    pub network: Network,
    pub fold: Option<Fold>,
    pub stage: Stage,
    /// The greatest state of the seat that the device has.
    seat: Option<Kept>,
    /// Whether everything is kept, or why the device refused the last keep.
    pub keeping: Keeping,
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
    /// What came of a keep.
    Kept(Keeping),
    /// What came of forgetting.
    Forgot(Keeping),
    /// The device keeps more than when this page opened.
    Added(Held),
    Typed(String),
    Send(Moment),
    Heard(Delivery),
    /// Show what leaving means.
    WhatNow,
    /// The person knows that a letter could not be opened.
    LeftOut,
    /// Look for the network now.
    TryNow,
    /// The stream of letters is open.
    Opened,
    /// The stream was given up.
    Network(Network),
    /// What the relay answered to a post that carried these messages of mine.
    Posted(BTreeSet<Place>, Answer),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    /// A letter's post, with those of my messages that have not arrived and are in the letter, because an answer comes back
    /// as the ask.
    Post(BTreeSet<Place>),
    Keep,
    Forget,
}

viewtree::kinded!(Ask: Post, Keep, Forget);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stream {
    Letters,
    Device,
}

viewtree::kinded!(Stream: Letters, Device);

/// A letter for the page to seal and to post on its line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Parcel {
    pub line: Line,
    pub letter: String,
}

pub(crate) type Effect = prosopon::Effect<Ask, Parcel, Never>;
type Slot = prosopon::Slot<Never, Ask, Stream>;
type Input<B> = prosopon::Input<Never, Never, Ask, Stream, B>;

/// Those of `going` that `letter` has. A message is named by the bytes of its print.
pub(crate) fn carried(letter: &Letter, going: &BTreeSet<Place>) -> BTreeSet<Place> {
    let prints = letter.prints.iter();
    let names: BTreeSet<Hash> = prints.map(|it| Hash::of_bytes(it.as_bytes())).collect();
    let going = going.iter().filter(|place| names.contains(&place.name));
    going.cloned().collect()
}

pub(crate) fn posts(line: &Line, letters: &[Letter], going: &BTreeSet<Place>) -> Vec<Effect> {
    let post = |letter: &Letter| Effect::Post {
        ask: Ask::Post(carried(letter, going)),
        path: "letters".to_owned(),
        body: Parcel {
            line: line.clone(),
            letter: letter.print(),
        },
    };
    letters.iter().map(post).collect()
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
        Device::Talk(seat, things) => {
            let seat = *seat;
            let talk = |them: &PublicKey| {
                let mut talk = seat.talk(them);
                talk.join(&things);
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
                    (Stage::Talking(chat), Vec::new())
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
    (Stage::Talking(Chat::open(seat, talk)), Vec::new())
}

/// The page of a person who answered, once their program has read `talk`. Only a camera opens the talk by itself. After
/// numbers the page asks, because a person who changed the invite could have typed them too.
fn answering(seat: Seat, them: PublicKey, talk: Talk) -> (Stage, Vec<Effect>) {
    match talk.taken() {
        Taken::Another => (Stage::Late { seat, talk }, Vec::new()),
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
            answering(seat, inviter, talk)
        }
        (Link::Invite { shared, .. }, Device::Talk(seat, things)) => {
            // The invite of the talk that is here, opened again, is no news.
            let here = shared == seat.shared;
            let device = Device::Talk(seat, things);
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
            Device::Talk(seat, things),
        ) => {
            let here = genesis == *seat.shared.genesis();
            match &seat.whom {
                Whom::Awaited if here => {
                    let how = How::Sight(shown.read_by(seat.key.public()));
                    let (seat, them) = (*seat, answerer);
                    (Stage::Answered { seat, them, how }, Vec::new())
                }
                Whom::Took(them, _) if here && *them == answerer => {
                    resume(Device::Talk(seat, things))
                }
                Whom::Awaited | Whom::Took(..) | Whom::Inviter(_) | Whom::TakenBy(_) => {
                    astray(Astray::NotMine, Device::Talk(seat, things))
                }
            }
        }
        (Link::Answer { .. }, device @ Device::Empty(_)) => astray(Astray::NotMine, device),
    }
}

impl Stage {
    fn seat(&self) -> Option<&Seat> {
        match self {
            Stage::Nobody(_) | Stage::Left(_) => None,
            Stage::Inviting { seat, .. }
            | Stage::Answered { seat, .. }
            | Stage::Answering { seat, .. }
            | Stage::Asked { seat, .. }
            | Stage::Late { seat, .. } => Some(seat),
            Stage::Talking(chat) => Some(&chat.seat),
            Stage::Astray(_, next) => next.seat(),
        }
    }

    fn talk(&self) -> Option<&Talk> {
        match self {
            Stage::Nobody(_) | Stage::Left(_) | Stage::Inviting { .. } | Stage::Answered { .. } => {
                None
            }
            Stage::Answering { talk, .. }
            | Stage::Asked { talk, .. }
            | Stage::Late { talk, .. } => Some(talk),
            Stage::Talking(chat) => Some(&chat.talk),
            Stage::Astray(_, next) => next.talk(),
        }
    }
}

impl Model {
    /// What the device has not said that it keeps.
    fn unkept(&self) -> Vec<Thing> {
        let seat = self.stage.seat().map(Kept::from);
        let seat = seat.filter(|seat| Some(seat) > self.seat.as_ref());
        let seat = seat.map(|seat| Fact::Seat(seat).into());
        let talk = self.stage.talk().map(Talk::unkept);
        seat.into_iter().chain(talk.unwrap_or_default()).collect()
    }

    /// The write of `things`, all of it or nothing. A seat among them takes the place of the older states of it: the one
    /// that the device has, and `was`, the one that the page had a step ago.
    fn keep(&self, whose: Whose, was: Option<Kept>, things: Vec<Thing>) -> Option<Effect> {
        let now = self.stage.seat().map(Kept::from);
        let older = [was, self.seat.clone()].into_iter().flatten();
        let older = older.filter(|old| Some(old) < now.as_ref());
        let instead = older.map(|old| Thing::from(Fact::Seat(old)).name());
        (!things.is_empty()).then(|| Effect::Keep {
            ask: Ask::Keep,
            whose,
            instead: instead.collect(),
            roots: things.into_iter().map(Root::from).collect(),
        })
    }

    /// What `answer` of the device means now: nothing, when it has everything already.
    fn settled(&self, answer: Keeping) -> Keeping {
        if self.unkept().is_empty() {
            Keeping::Kept
        } else {
            answer
        }
    }

    /// Joins what the device keeps now. A seat that this page does not have was taken on another one, and this page
    /// starts again from it.
    fn join(&mut self, held: Held) -> Vec<Effect> {
        // What this page has left is not taken up again.
        if let Stage::Left(_) = self.stage {
            return Vec::new();
        }
        if held.seat > self.stage.seat().map(Kept::from) {
            let href = self.address.clone();
            return vec![Effect::Leave { href }];
        }
        self.seat = self.seat.take().max(held.seat);
        let effects = match &mut self.stage {
            Stage::Talking(chat) => {
                chat.talk.join(&held.talk);
                Vec::new()
            }
            Stage::Answering { seat, them, talk } | Stage::Asked { seat, them, talk } => {
                talk.join(&held.talk);
                let (stage, effects) = answering(seat.clone(), them.clone(), talk.clone());
                self.stage = stage;
                effects
            }
            Stage::Nobody(_)
            | Stage::Left(_)
            | Stage::Inviting { .. }
            | Stage::Answered { .. }
            | Stage::Late { .. }
            | Stage::Astray(..) => Vec::new(),
        };
        self.keeping = self.settled(self.keeping);
        effects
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
            | Stage::Left(_)
            | Stage::Answered { .. }
            | Stage::Asked { .. }
            | Stage::Late { .. }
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
        let told = talk.tell();
        let effects = posts(&seat.line(), &told, talk.going());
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
    type Sub = prosopon::Sub<Never, Never, Line>;

    fn init(flags: Flags) -> (Model, Vec<Effect>) {
        let seat = match &flags.device {
            Device::Empty(_) => None,
            Device::Talk(seat, _) => Some(Kept::from(&**seat)),
        };
        let (stage, effects) = open(flags.device, flags.link);
        let model = Model {
            address: flags.address,
            network: Network::Here,
            fold: None,
            stage,
            seat,
            keeping: Keeping::Kept,
        };
        let kept = model.keep(Whose::Person, None, model.unkept());
        (model, kept.into_iter().chain(effects).collect())
    }

    /// Steps the page, and keeps what the device lacks when the step made more of it.
    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        let whose = if matches!(msg, Msg::Heard(_) | Msg::Added(_)) {
            Whose::Outside
        } else {
            Whose::Person
        };
        // Where no talk is open, a letter is not kept, so it is read again.
        let read = if let Msg::Heard(delivery) = &msg {
            model.stage.talk().map(|_| delivery.read.clone())
        } else {
            None
        };
        let was = model.stage.seat().map(Kept::from);
        let before: BTreeSet<Thing> = model.unkept().into_iter().collect();
        let effects = model.step(msg);
        let mut things = model.unkept();
        if things.iter().all(|thing| before.contains(thing)) && read.is_none() {
            return effects;
        }
        things.extend(read.map(|read| Fact::Read(read).into()));
        let kept = model.keep(whose, was, things);
        kept.into_iter().chain(effects).collect()
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }

    /// My messages that have not arrived and were not refused. A letter that says that one has arrived answers me, and so
    /// does the relay that refuses one, so neither is held back as news that would move the page.
    fn unanswered(model: &Model) -> BTreeSet<ObjectKey> {
        let Stage::Talking(chat) = &model.stage else {
            return BTreeSet::new();
        };
        let going = chat.talk.going().iter();
        let going = going.filter(|place| !chat.refused(place));
        going.map(|place| ObjectKey(place.name.to_hex())).collect()
    }

    fn subscriptions(model: &Model) -> Subs<Slot, Self::Sub> {
        let letters = |line: &Line| prosopon::stream(Stream::Letters, line.clone());
        let sources = match &model.stage {
            // What is still being kept belongs to the talk that was left.
            Stage::Left(_) => return Subs::default(),
            Stage::Nobody(_) | Stage::Answered { .. } | Stage::Late { .. } | Stage::Astray(..) => {
                Vec::new()
            }
            Stage::Inviting { seat, .. }
            | Stage::Answering { seat, .. }
            | Stage::Asked { seat, .. } => vec![letters(&seat.line())],
            Stage::Talking(chat) => vec![letters(&chat.seat.line())],
        };
        let device = prosopon::device(Stream::Device);
        sources.into_iter().chain([device]).collect()
    }
}

impl Model {
    fn step(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Invite => {
                let Stage::Nobody(Fresh { key, shared }) = self.stage.clone() else {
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
                self.stage = inviting(seat);
                Vec::new()
            }
            Msg::Copy => {
                let link = self.link();
                link.map(|text| Effect::Copy { text }).into_iter().collect()
            }
            Msg::Fold(fold) => {
                self.fold = (self.fold != Some(fold)).then_some(fold);
                Vec::new()
            }
            Msg::Numbers(words) => self.type_numbers(words),
            Msg::Take => {
                let Stage::Answered { seat, them, how } = self.stage.clone() else {
                    return Vec::new();
                };
                self.take(seat, &them, how)
            }
            Msg::TheirsOpened => {
                let Stage::Asked { seat, them, talk } = self.stage.clone() else {
                    return Vec::new();
                };
                let (stage, effects) = meet(seat, them, talk);
                (self.stage, self.fold) = (stage, None);
                effects
            }
            Msg::Decline => {
                if let Stage::Answered { seat, .. } = &self.stage {
                    self.stage = inviting(seat.clone());
                    self.fold = Some(Fold::Elsewhere);
                }
                Vec::new()
            }
            Msg::GoOn => {
                let Stage::Astray(_, next) = self.stage.clone() else {
                    return Vec::new();
                };
                self.stage = *next;
                Vec::new()
            }
            Msg::Leave => {
                let left = Box::new(self.stage.clone());
                (self.stage, self.fold) = (Stage::Left(left), None);
                vec![Effect::Forget { ask: Ask::Forget }]
            }
            Msg::Forgot(answer) => self.forgot(answer),
            Msg::Kept(answer) => {
                self.keeping = self.settled(answer);
                let said = view::unkept(self.keeping).map(|words| Effect::Announce {
                    words: words.to_owned(),
                    politeness: Politeness::Assertive,
                });
                said.into_iter().collect()
            }
            Msg::Added(held) => self.join(held),
            Msg::Typed(draft) => self.chat(|chat| {
                chat.draft = draft;
                Vec::new()
            }),
            Msg::Send(pressed) => self.chat(|chat| chat.send(pressed)),
            Msg::WhatNow => {
                self.fold = Some(Fold::Leave);
                vec![show_field(view::LEAVE.to_owned())]
            }
            Msg::LeftOut => self.chat(|chat| {
                chat.unopened = 0;
                Vec::new()
            }),
            Msg::Heard(delivery) => self.hear(delivery),
            Msg::Opened => {
                self.network = Network::Here;
                self.tell()
            }
            Msg::TryNow => {
                self.network = Network::Trying;
                self.tell()
            }
            Msg::Network(network) => {
                self.network = network;
                Vec::new()
            }
            Msg::Posted(carried, answer) => self.posted(&carried, &answer),
        }
    }

    /// Any answer of the relay, a refusal too, says that it is reached.
    fn posted(&mut self, carried: &BTreeSet<Place>, answer: &Answer) -> Vec<Effect> {
        self.network = match answer {
            Answer::Done { .. } | Answer::Refused { .. } => Network::Here,
            Answer::Unreached => Network::Away,
        };
        self.chat(|chat| {
            chat.posted(carried, answer);
            Vec::new()
        })
    }

    /// A device that has forgotten starts the page again itself, so only a refusal is left to show.
    fn forgot(&mut self, answer: Keeping) -> Vec<Effect> {
        if let Stage::Left(left) = &self.stage
            && answer != Keeping::Kept
        {
            self.stage = (**left).clone();
            return vec![Effect::Toast {
                words: view::NOT_REMOVED.to_owned(),
                kind: ToastKind::Error,
            }];
        }
        Vec::new()
    }

    /// Tells the other program what this one holds and what it seems to lack.
    fn tell(&mut self) -> Vec<Effect> {
        match &mut self.stage {
            Stage::Inviting { seat, .. } => {
                let letters = waiting(seat.shared.genesis(), &seat.key);
                posts(&seat.line(), &letters, &BTreeSet::new())
            }
            Stage::Answering { seat, talk, .. } | Stage::Asked { seat, talk, .. } => {
                let letters = talk.tell();
                posts(&seat.line(), &letters, talk.going())
            }
            Stage::Talking(chat) => chat.tell(),
            Stage::Nobody(_)
            | Stage::Left(_)
            | Stage::Answered { .. }
            | Stage::Late { .. }
            | Stage::Astray(..) => Vec::new(),
        }
    }

    fn hear(&mut self, delivery: Delivery) -> Vec<Effect> {
        match &mut self.stage {
            Stage::Inviting { seat, offers, .. } => {
                offers.extend(offered(delivery.letters));
                offers.remove(seat.key.public());
                self.compare()
            }
            Stage::Answering { seat, them, talk } | Stage::Asked { seat, them, talk } => {
                let answers = talk.hear(delivery.letters);
                let answers = posts(&seat.line(), &answers, talk.going());
                let (stage, effects) = answering(seat.clone(), them.clone(), talk.clone());
                self.stage = stage;
                answers.into_iter().chain(effects).collect()
            }
            Stage::Talking(chat) => chat.hear(delivery),
            Stage::Nobody(_)
            | Stage::Left(_)
            | Stage::Answered { .. }
            | Stage::Late { .. }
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
            id,
            ..
        } => Delivery::read(&frame, id).map(Msg::Heard),
        Input::Changed { things, .. } => Some(Msg::Added(Held::read(&things))),
        Input::Kept {
            ask: Ask::Keep,
            keeping,
        } => Some(Msg::Kept(keeping)),
        Input::Kept {
            ask: Ask::Forget,
            keeping,
        } => Some(Msg::Forgot(keeping)),
        Input::Opened {
            ask: Stream::Letters,
        } => Some(Msg::Opened),
        Input::Lost {
            ask: Stream::Letters,
        } => Some(Msg::Network(Network::Away)),
        Input::Answered {
            ask: Ask::Post(carried),
            answer,
        } => Some(Msg::Posted(carried, answer)),
        Input::Answered {
            ask: Ask::Keep | Ask::Forget,
            ..
        }
        | Input::Kept {
            ask: Ask::Post(_), ..
        }
        | Input::Heard {
            ask: Stream::Device,
            ..
        }
        | Input::Opened {
            ask: Stream::Device,
        }
        | Input::Lost {
            ask: Stream::Device,
        }
        | Input::Moved { .. } => None,
        Input::Context(never) => match never {},
    }
}

impl Hosted for Lalia {
    type Told = prosopon::Effect<Handle, Parcel, Never>;
    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = prosopon::Input<Never, Handle, Handle, Handle, Beside>;
    fn input(input: Self::Input, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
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
