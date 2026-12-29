//! The program of one phone: the page that stands, and what it does with what it is told.

use prodrome::sign::PublicKey;
use prodrome_json::FromJson;
use prosopon::{Facts as _, Given, Keeping, Line, Never, Politeness, Thing, ToastKind};
use prosopon_store::run::Run;
use serde::Serialize;
use viewtree::host::Hosted;
use viewtree::live::{self, Heard, Refusal, Spoken};
use viewtree::page;
use viewtree::{Beside, Handle, Kinded, Moment, Node, Program, Scroll, Sealed, Subs};

use crate::device::{Held, Position};
use crate::flags::{Device, Flags, Fresh};
use crate::meeting::{Broken, How, Link, Mail, MailId, Numbers, Seat, Whom};
use crate::room::{Room, Stands};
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
}

/// What the mailbox brought beside the letters, which go to the talk.
#[derive(Clone, FromJson)]
pub struct Delivered {
    /// The talk that it was for.
    talk: MailId,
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
    /// What the device answered when it was asked to forget.
    Forgot(Keeping),
    /// Another page kept a seat while this one had none.
    Sat,
    Delivered(Delivered),
    /// What a holder of the talk said.
    Talk(Spoken<Line>),
}

/// What is asked of the device for this program itself. The talk asks for all that is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    Forget,
}

viewtree::kinded!(Ask: Forget);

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

#[expect(
    clippy::large_enum_variant,
    reason = "a page has a few of these at a time, and a box would be read by nothing"
)]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Sub {
    Own(prosopon::Sub<Never, Never>),
    /// What to say to a holder of the talk, and where the letters of the seat go.
    Talk {
        mail: Mail,
        #[serde(flatten)]
        source: live::Source<Vec<Given>>,
    },
}

pub(crate) type Effect = prosopon::Effect<Ask, Never, Never>;

fn show_field(field: &str) -> Effect {
    let field = field.to_owned();
    Effect::Scroll {
        to: Scroll::Into { field },
    }
}

/// This page starts again, from the later seat that another page kept.
fn again(address: &str) -> Effect {
    let href = address.to_owned();
    Effect::Leave { href }
}

fn seated(seat: Seat, things: Vec<Thing>, run: Run) -> Stage {
    Stage::Seated(Box::new(Room::enter(seat, Held::default(), things, run)))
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
        (Link::Invite { shared, inviter }, Device::Empty(Fresh { key, shown, .. })) => {
            let seat = Seat {
                key,
                shared,
                whom: Whom::Inviter {
                    them: inviter,
                    shown,
                },
            };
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
                    room: Box::new(Room::enter(*seat, Held::default(), things, run)),
                },
                Whom::Took(them, _) if here && *them == answerer => seated(*seat, things, run),
                Whom::Awaited | Whom::Took(..) | Whom::Inviter { .. } | Whom::TakenBy(_) => {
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
            Stands::Answering(_, shown) => Link::Answer {
                genesis: shared.genesis().clone(),
                answerer: key.public().clone(),
                shown: shown.clone(),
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

    /// Hears what the talk says, and says aloud what the device does not keep, when that is news.
    fn hear(&mut self, spoken: Spoken<Line>) -> Vec<Effect> {
        let was = view::unkept(self);
        if let Some(room) = self.stage.room_mut() {
            room.hear(spoken);
        }
        // Before anybody is taken here: another page of this person may have taken somebody else already.
        if self.stage.room().is_some_and(Room::is_past) {
            return vec![again(&self.address)];
        }
        self.compare();
        let news = view::unkept(self).filter(|words| was != Some(*words));
        let said = news.map(|words| Effect::Announce {
            words: words.to_owned(),
            politeness: Politeness::Assertive,
        });
        said.into_iter().collect()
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
                if let Stage::Nobody(Fresh { key, shared, .. }) = self.stage.clone() {
                    let whom = Whom::Awaited;
                    self.stage = seated(Seat { key, shared, whom }, Vec::new(), self.run);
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
            // A device that has forgotten starts the page again itself, so only a refusal is left to show.
            Msg::Forgot(Keeping::Unkept(_)) => {
                if let Stage::Left(left) = &self.stage {
                    self.stage = (**left).clone();
                    let words = view::NOT_REMOVED.to_owned();
                    let kind = ToastKind::Error;
                    return vec![Effect::Toast { words, kind }];
                }
            }
            Msg::Forgot(Keeping::Kept) => {}
            Msg::Sat => return vec![again(&self.address)],
            Msg::Delivered(Delivered {
                talk,
                read,
                unopened,
            }) => {
                // The talk that began at one of these letters has not heard them.
                if let Some(room) = self.stage.room_mut()
                    && room.seat.id() == talk
                {
                    room.delivered(read, unopened);
                }
            }
            Msg::Talk(spoken) => return self.hear(spoken),
        }
        Vec::new()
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
        let model = Model {
            address: flags.address,
            fold: None,
            run: flags.run,
            stage: open(flags.device, flags.link, flags.run),
        };
        (model, Vec::new())
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        model.step(msg)
    }

    fn view(model: &Model) -> Node<Msg> {
        view::page(model)
    }

    /// What I wrote that has not arrived. A letter that says that something has arrived answers me, so it is not held back as
    /// news that would move the page.
    fn sealed(model: &Model) -> Sealed {
        let room = model.stage.room();
        room.map(|room| room.talk().sealed()).unwrap_or_default()
    }

    fn subscriptions(model: &Model) -> Subs<Slot, Sub> {
        // What is still being kept belongs to the talk that was left.
        if let Stage::Left(_) = model.stage {
            return Subs::default();
        }
        let Some(room) = model.stage.room() else {
            let (slot, device) = prosopon::device(Stream::Device);
            return Subs::new().with(Slot::Own(slot), Sub::Own(device));
        };
        let (id, mail) = (room.seat.id(), room.mail.clone());
        room.talk().sources().map(
            |slot| Slot::Talk(id.clone(), slot),
            |source| Sub::Talk {
                mail: mail.clone(),
                source,
            },
        )
    }
}

type Input<A, S> = prosopon::Input<Delivered, Never, A, S, Beside>;

/// What the page says, read once. What this program did not ask for is not heard.
fn own(input: Input<Ask, Stream>) -> Option<Msg> {
    match input {
        prosopon::Input::Context(delivered) => Some(Msg::Delivered(delivered)),
        prosopon::Input::Changed { things, .. } => Held::of(&things).seat.map(|_| Msg::Sat),
        prosopon::Input::Kept {
            ask: Ask::Forget,
            keeping,
        } => Some(Msg::Forgot(keeping)),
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
