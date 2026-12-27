//! The program of one phone: the page that stands, and what it does with what it is told.

use std::collections::BTreeSet;

use prodrome::sign::PublicKey;
use prodrome_json::FromJson;
use prosopon::{Keeping, Line, Never, Politeness, Root, Thing, ToastKind};
use prosopon_store::run::Run;
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::live::{self, Heard, Refusal, Spoken};
use viewtree::page;
use viewtree::state::{Holder, ObjectKey};
use viewtree::{Beside, Handle, Kinded, Moment, Node, Program, Scroll, Subs, Whose};

use crate::device::{Fact, Held, Position};
use crate::flags::{Device, Flags, Fresh};
use crate::meeting::{Broken, How, Kept, Link, Mail, MailId, Numbers, Seat, Whom};
use crate::room::{Room, Stands};
use crate::talk::name_of;
use crate::view;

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
    /// There is a seat, and [`Room::stands`] says what page that is.
    Seated(Box<Room>),
    /// The link of an answer was opened, and only the person knows whether their camera read it.
    Answered {
        room: Box<Room>,
        them: PublicKey,
        how: How,
    },
    Astray(Astray, Box<Stage>),
}

#[derive(Clone)]
pub struct Model {
    pub address: String,
    /// The name of this load of the page, for each talk that it begins.
    run: Run,
    pub fold: Option<Fold>,
    pub stage: Stage,
    /// The greatest state of the seat that the device has.
    pub(crate) kept: Option<Kept>,
    /// How far the mailbox was read, until the device has all that the letters brought.
    read: Option<Position>,
    /// What the device answered to the last keep of a seat.
    pub(crate) keeping: Keeping,
}

/// What the mailbox brought beside the letters, which go to the talk.
#[derive(Clone, FromJson)]
pub struct Delivered {
    /// The last letter of the delivery.
    read: Position,
    /// How many there were that no key opened, or that are no letters.
    unopened: usize,
}

#[derive(Clone)]
pub enum Msg {
    Invite,
    Copy,
    /// Opens or shuts a fold.
    Fold(Fold),
    /// What stands in the box now.
    Typed(String),
    /// The camera read the answer.
    Take,
    /// The person who invited me says that the numbers opened the talk on their phone.
    TheirsOpened,
    /// The camera did not read it: back to the invite.
    Decline,
    GoOn,
    Leave,
    Send(Moment),
    /// Show what leaving means.
    WhatNow,
    /// The person knows that a letter could not be opened.
    LeftOut,
    /// Look for the network now.
    TryNow,
    /// What the device answered to an ask.
    Answered(Ask, Keeping),
    /// The device keeps more than when this page opened.
    Added(Held),
    Delivered(Delivered),
    /// What a holder of the talk said.
    Talk(Spoken<Line>),
}

/// What is asked of the device for this program itself. The talk asks for its own things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    Seat,
    Read,
    Forget,
}

viewtree::kinded!(Ask: Seat, Read, Forget);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stream {
    Device,
}

viewtree::kinded!(Stream: Device);

/// A source of this program, or of a talk.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Own(prosopon::Slot<Never, Ask, Stream>),
    Talk(MailId, live::Slot),
}

impl Slot {
    fn own(self) -> Option<prosopon::Slot<Never, Ask, Stream>> {
        match self {
            Self::Own(slot) => Some(slot),
            Self::Talk(..) => None,
        }
    }

    fn hears(self, heard: Heard<Line, Refusal>) -> Option<Msg> {
        match self {
            Self::Own(_) => None,
            Self::Talk(_, slot) => slot.hears(heard).map(Msg::Talk),
        }
    }
}

impl Kinded for Slot {
    fn kind(&self) -> &'static str {
        match self {
            Self::Own(slot) => slot.kind(),
            Self::Talk(..) => "Talk",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Sub {
    Own(prosopon::Sub<Never, Never>),
    /// What to say to a holder of the talk, and where the letters of the seat go.
    Talk {
        mail: Mail,
        #[serde(flatten)]
        source: live::Source<Vec<Root>>,
    },
}

pub(crate) type Effect = prosopon::Effect<Ask, Never, Never>;

fn show_field(field: &str) -> Effect {
    let field = field.to_owned();
    Effect::Scroll {
        to: Scroll::Into { field },
    }
}

/// Keeps `seat` in the place of the state before it, also when the device has not said yet that it has that one.
fn keep(seat: &Seat) -> Effect {
    let thing = |seat: &Seat| Thing::from(Fact::Seat(Kept::from(seat)));
    Effect::Keep {
        ask: Ask::Seat,
        instead: seat.before().iter().map(|it| thing(it).name()).collect(),
        roots: vec![Root::of(Whose::Person, thing(seat))],
    }
}

fn seated(seat: Seat, things: Vec<Thing>, run: Run) -> Stage {
    Stage::Seated(Box::new(Room::enter(seat, things, run)))
}

/// The page for what the device holds.
fn resume(device: Device, run: Run) -> Stage {
    match device {
        Device::Empty(fresh) => Stage::Nobody(fresh),
        Device::Talk(seat, things) => seated(*seat, things, run),
    }
}

/// The page that a person sees first: what the device holds, and what the link that they opened makes of it. A link
/// never takes the place of a person who was taken.
fn open(device: Device, link: Option<Result<Link, Broken>>, run: Run) -> Stage {
    // The page that says why a link was not followed stands over the page of the device.
    let astray = |why, device| Stage::Astray(why, Box::new(resume(device, run)));
    let link = match link {
        None => return resume(device, run),
        Some(Err(Broken)) => return astray(Astray::Broken, device),
        Some(Ok(link)) => link,
    };
    match (link, device) {
        (Link::Invite { shared, inviter }, Device::Empty(Fresh { key, .. })) => {
            let seat = Seat::new(key, shared, Whom::Inviter(inviter));
            seated(seat, Vec::new(), run)
        }
        // The invite of the talk that is here, opened again, is no news.
        (Link::Invite { shared, .. }, device @ Device::Talk(..)) => match &device {
            Device::Talk(seat, _) if shared == seat.shared => resume(device, run),
            Device::Talk(..) | Device::Empty(_) => astray(Astray::Busy, device),
        },
        (Link::Answer { .. }, device @ Device::Empty(_)) => astray(Astray::NotMine, device),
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
                Whom::Awaited if here => Stage::Answered {
                    how: How::Sight(shown.read_by(seat.key.public())),
                    them: answerer,
                    room: Box::new(Room::enter(*seat, things, run)),
                },
                Whom::Took(them, _) if here && *them == answerer => seated(*seat, things, run),
                Whom::Awaited | Whom::Took(..) | Whom::Inviter(_) | Whom::TakenBy(_) => {
                    astray(Astray::NotMine, Device::Talk(seat, things))
                }
            }
        }
    }
}

impl Stage {
    /// The seat and its talk, on each page that has one. What was left is not taken up again.
    #[must_use]
    pub fn room(&self) -> Option<&Room> {
        match self {
            Self::Nobody(_) | Self::Left(_) => None,
            Self::Seated(room) | Self::Answered { room, .. } => Some(room),
            Self::Astray(_, next) => next.room(),
        }
    }

    fn room_mut(&mut self) -> Option<&mut Room> {
        match self {
            Self::Nobody(_) | Self::Left(_) => None,
            Self::Seated(room) | Self::Answered { room, .. } => Some(room),
            Self::Astray(_, next) => next.room_mut(),
        }
    }

    fn seat(&self) -> Option<Kept> {
        self.room().map(|room| Kept::from(&room.seat))
    }
}

impl Model {
    /// The link that this page shows as a code.
    #[must_use]
    pub fn link(&self) -> Option<String> {
        let Stage::Seated(room) = &self.stage else {
            return None;
        };
        let (shared, key) = (&room.seat.shared, &room.seat.key);
        let link = match room.stands() {
            Stands::Inviting { .. } => Link::Invite {
                shared: shared.clone(),
                inviter: key.public().clone(),
            },
            Stands::Answering(_) => Link::Answer {
                genesis: shared.genesis().clone(),
                answerer: key.public().clone(),
                shown: key.shown(&name_of(shared.genesis())),
            },
            Stands::Asked(_) | Stands::Late | Stands::Talking(_) | Stands::Broke(_) => {
                return None;
            }
        };
        Some(format!("{}#{link}", self.address))
    }

    /// Takes the owner of `them` as the other person of the talk that this page invited to.
    fn take(&mut self, them: PublicKey, how: How) {
        if let Some(room) = self.stage.room() {
            self.stage = Stage::Seated(Box::new(room.take(them, how)));
            self.fold = None;
        }
    }

    /// Takes the one who offered whose numbers were typed, when there is one.
    fn compare(&mut self) {
        if let Stage::Seated(room) = &self.stage
            && let Whom::Awaited = room.seat.whom
            && let Some(them) = room.same()
        {
            self.take(them, How::Voice);
        }
    }

    /// Does `hear`, and says aloud what the device does not keep, when that is news.
    fn told(&mut self, hear: impl FnOnce(&mut Self)) -> Vec<Effect> {
        let was = view::unkept(self);
        hear(self);
        let news = view::unkept(self).filter(|words| was != Some(*words));
        let said = news.map(|words| Effect::Announce {
            words: words.to_owned(),
            politeness: Politeness::Assertive,
        });
        said.into_iter().collect()
    }

    /// A seat that this page does not have was taken on another one, and this page starts again from it.
    fn added(&mut self, held: Held) -> Vec<Effect> {
        if let Stage::Left(_) = self.stage {
            return Vec::new();
        }
        if held.seat > self.stage.seat() {
            let href = self.address.clone();
            return vec![Effect::Leave { href }];
        }
        self.kept = self.kept.take().max(held.seat);
        Vec::new()
    }

    /// The words leave the box once they are said, and the caret stays in it.
    fn send(&mut self, pressed: Moment) -> Vec<Effect> {
        let Some(room) = self.stage.room_mut() else {
            return Vec::new();
        };
        let (Stands::Talking(_), Ok(words)) = (room.stands(), room.words()) else {
            return Vec::new();
        };
        let focus = Effect::Focus {
            field: view::DRAFT.to_owned(),
        };
        if room.say(words, pressed) {
            return vec![focus];
        }
        let no_clock = Effect::Toast {
            words: view::NO_CLOCK.to_owned(),
            kind: ToastKind::Error,
        };
        vec![no_clock, focus]
    }

    fn step(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Invite => {
                if let Stage::Nobody(Fresh { key, shared }) = self.stage.clone() {
                    let seat = Seat::new(key, shared, Whom::Awaited);
                    self.stage = seated(seat, Vec::new(), self.run);
                }
            }
            Msg::Copy => {
                let link = self.link();
                return link.map(|text| Effect::Copy { text }).into_iter().collect();
            }
            Msg::Fold(fold) => self.fold = (self.fold != Some(fold)).then_some(fold),
            Msg::Typed(words) => {
                if let Some(room) = self.stage.room_mut() {
                    room.typed = words;
                }
                self.compare();
                if let Some(room) = self.stage.room()
                    && let Whom::Awaited = room.seat.whom
                    && Numbers::read(&room.typed).is_some()
                {
                    // What is said about these numbers stands under the box, and the fold for stopping under that.
                    return vec![show_field(view::LEAVE)];
                }
            }
            Msg::Take => {
                if let Stage::Answered { them, how, .. } = &self.stage {
                    self.take(them.clone(), *how);
                }
            }
            Msg::TheirsOpened => {
                if let Some(room) = self.stage.room_mut() {
                    room.believe();
                    self.fold = None;
                }
            }
            Msg::Decline => {
                if let Stage::Answered { room, .. } = &self.stage {
                    self.stage = Stage::Seated(room.clone());
                    self.fold = Some(Fold::Elsewhere);
                }
            }
            Msg::GoOn => {
                if let Stage::Astray(_, next) = self.stage.clone() {
                    self.stage = *next;
                }
            }
            Msg::Leave => {
                self.stage = Stage::Left(Box::new(self.stage.clone()));
                self.fold = None;
                return vec![Effect::Forget { ask: Ask::Forget }];
            }
            Msg::Send(pressed) => return self.send(pressed),
            Msg::WhatNow => {
                self.fold = Some(Fold::Leave);
                return vec![show_field(view::LEAVE)];
            }
            Msg::LeftOut => {
                if let Some(room) = self.stage.room_mut() {
                    room.unopened = 0;
                }
            }
            Msg::TryNow => {
                if let Some(room) = self.stage.room_mut() {
                    room.look();
                }
            }
            Msg::Answered(Ask::Seat, keeping) => return self.told(|model| model.keeping = keeping),
            // A device that has forgotten starts the page again itself, so only a refusal is left to show.
            Msg::Answered(Ask::Forget, Keeping::Unkept(_)) => {
                if let Stage::Left(left) = &self.stage {
                    self.stage = (**left).clone();
                    let words = view::NOT_REMOVED.to_owned();
                    let kind = ToastKind::Error;
                    return vec![Effect::Toast { words, kind }];
                }
            }
            // A letter whose place was not kept is read again.
            Msg::Answered(Ask::Forget, Keeping::Kept) | Msg::Answered(Ask::Read, _) => {}
            Msg::Added(held) => return self.added(held),
            Msg::Delivered(Delivered { read, unopened }) => {
                if let Some(room) = self.stage.room_mut() {
                    room.missed(unopened);
                    self.read = Some(read);
                }
            }
            Msg::Talk(spoken) => {
                return self.told(|model| {
                    if let Some(room) = model.stage.room_mut() {
                        room.hear(spoken);
                    }
                    model.compare();
                });
            }
        }
        Vec::new()
    }

    /// Whether the device has the seat that stands. Until then the talk is not kept, so no device has a talk with no seat.
    pub(crate) fn sits(&self) -> bool {
        self.kept == self.stage.seat()
    }

    /// Keeps what this program keeps itself: the seat, when `asks` says that it goes now, and how far the mailbox was read,
    /// once the device has all that the letters brought.
    fn keeps(&mut self, asks: bool) -> Vec<Effect> {
        let Some(room) = self.stage.room() else {
            return Vec::new();
        };
        if !self.sits() {
            return asks.then(|| keep(&room.seat)).into_iter().collect();
        }
        if !room.is_kept() {
            return Vec::new();
        }
        let read = self.read.take().map(|read| Effect::Keep {
            ask: Ask::Read,
            instead: Vec::new(),
            roots: vec![Root::of(Whose::Outside, Fact::Read(read).into())],
        });
        read.into_iter().collect()
    }
}

pub struct Lalia;

impl Program for Lalia {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Flags;
    type Slot = Slot;
    type Sub = Sub;

    fn init(flags: Flags) -> (Model, Vec<Effect>) {
        let kept = match &flags.device {
            Device::Empty(_) => None,
            Device::Talk(seat, _) => Some(Kept::from(&**seat)),
        };
        let mut model = Model {
            address: flags.address,
            fold: None,
            run: flags.run,
            stage: open(flags.device, flags.link, flags.run),
            kept,
            read: None,
            keeping: Keeping::Kept,
        };
        let effects = model.keeps(true);
        (model, effects)
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        // A seat goes when it is new, and one that was refused goes again with the next message.
        let (was, sends) = (model.stage.seat(), matches!(msg, Msg::Send(_)));
        let effects = model.step(msg);
        let kept = model.keeps(sends || was != model.stage.seat());
        kept.into_iter().chain(effects).collect()
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }

    /// What I wrote that has not arrived. A letter that says that something has arrived answers me, so it is not held back as
    /// news that would move the page.
    fn unanswered(model: &Model) -> BTreeSet<ObjectKey> {
        let room = model.stage.room();
        room.map(|room| room.talk().unanswered())
            .unwrap_or_default()
    }

    fn subscriptions(model: &Model) -> Subs<Slot, Sub> {
        // What is still being kept belongs to the talk that was left.
        if let Stage::Left(_) = model.stage {
            return Subs::default();
        }
        let (slot, device) = prosopon::device(Stream::Device);
        let mut subs = Subs::new().with(Slot::Own(slot), Sub::Own(device));
        if let Some(room) = model.stage.room() {
            let (id, mail) = (room.seat.id(), room.seat.mail());
            let talk = room.talk().sources().map(
                |slot| Slot::Talk(id.clone(), slot),
                |source| Sub::Talk {
                    mail: mail.clone(),
                    source,
                },
            );
            let device = Slot::Talk(id.clone(), live::Slot::Store(Holder::Device));
            let lines = talk
                .iter()
                .filter(|(slot, _)| model.sits() || **slot != device);
            for (slot, sub) in lines {
                subs = subs.with(slot.clone(), sub.clone());
            }
        }
        subs
    }
}

type Input<A, S> = prosopon::Input<Delivered, Never, A, S, Beside>;

/// What the page says, read once. What this program did not ask for is not heard.
fn own(input: Input<Ask, Stream>) -> Option<Msg> {
    match input {
        prosopon::Input::Context(delivered) => Some(Msg::Delivered(delivered)),
        prosopon::Input::Changed { things, .. } => Some(Msg::Added(Held::read(&things))),
        prosopon::Input::Kept { ask, keeping } => Some(Msg::Answered(ask, keeping)),
        _ => None,
    }
}

impl Hosted for Lalia {
    type Told = prosopon::Effect<Handle, Never, Never>;
    fn told(effect: Effect, mut ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, |slot| ask(Slot::Own(slot)))
    }

    type Input = page::Input<prosopon::Input<Delivered, Handle, Handle, Handle, Beside>>;
    fn input(input: Self::Input, ask: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        match input.heard() {
            Ok((handle, heard)) => ask(handle)?.hears(heard),
            Err(input) => own(input.resolve(|handle| ask(handle)?.own())?),
        }
    }

    type Reply = page::Reply<viewtree::node::Never>;
    fn reply(
        reply: Self::Reply,
        text: Vec<u8>,
        ask: impl FnOnce(Handle) -> Option<Slot>,
    ) -> Option<Msg> {
        match reply.stored() {
            Ok((handle, _)) => ask(handle)?.hears(Heard::read(&text)),
            Err(never) => match never {},
        }
    }
}
