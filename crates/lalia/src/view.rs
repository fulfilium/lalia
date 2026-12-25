//! What a person sees.

use std::num::NonZeroU8;

use components::field::{Heard, Keyed, Said, Typed, Unkeyed};
use components::{
    Answered, Back, Body, By, Code, Disclosure, Field, Go, Layout, Message, Reached, Tone, Write,
    button, code, column, disclosure, field, label, line, page as frame, pinned, talk,
};
use prosopon::Keeping;
use viewtree::Attr::{self, Data};
use viewtree::gap::Mark;
use viewtree::node::Handler;
use viewtree::optic::Optic;
use viewtree::{Moment, Node, When, view};

use crate::app::{Astray, Fold, Model, Msg, Network, Stage};
use crate::chat::{Chat, DRAFT};
use crate::meeting::Numbers;
use crate::said::{Unfit, Words};
use crate::talk::{Place, Talk};

const AWAY: &str = "No connection. What you write is kept here and goes when it is back.";
const AWAY_UNKEPT: &str =
    "No connection. What you wrote goes when it is back. Keep this page open until then.";
const AWAY_FIRST: &str = "No connection. The talk opens when it is back.";
const UNOPENED: &str = "Something arrived that could not be opened, so it was left out. If you miss a message, ask for it.";
const WRONG: &str = "These are not the numbers of the phone that answered. Ask for them again. If they are still wrong, someone else has answered: stop, and invite again.";

/// Said under a message that the relay would not take.
const NOT_SENT: &str = "Not sent.";

/// Said under the last message that the other person's program holds with all before it.
const ARRIVED: &str = "Arrived";

const TOO_LONG: &str = "This is too long for one message. Send it in parts.";

const NOTHING_YET: &str = "Nothing has arrived from their phone yet. Leave this open.";

pub(crate) const NOT_REMOVED: &str =
    "Not removed: this phone did not let go of it. It is all still here.";

const NO_ROOM: &str =
    "This phone could not keep that. Free some space, or it is gone when you close this page.";
const BARRED: &str =
    "This browser does not let the page keep anything. This talk is gone when you close the page.";

/// The fold that says what leaving means.
pub(crate) const LEAVE: &str = "leave";

/// How many lines the box grows to.
const LINES: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);

type Page = Node<Msg>;

pub fn page(model: &Model) -> Page {
    let shown = || {
        let link = model.link().and_then(|link| Code::of(&link).ok());
        link.map(|link| code(&link, "A code for a camera"))
    };
    match &model.stage {
        // It is gone at once. The page takes a moment to start again, and the press needs an answer until then.
        Stage::Left(_) => frame(
            "Talk",
            Back::Nowhere,
            label("Removing this talk from this phone…"),
        ),
        Stage::Nobody(_) => told(
            "Talk",
            "Write with one other person. What you write stays on your phone and theirs.",
            "Invite someone",
            Msg::Invite,
        ),
        Stage::Inviting { offers, typed, .. } => meeting(
            model,
            inviting(model.fold, shown(), !offers.is_empty(), typed),
        ),
        Stage::Answered { .. } => answered(model.fold),
        Stage::Answering { seat, them, .. } => {
            let numbers = Numbers::of(seat.shared.genesis(), them, seat.key.public());
            meeting(model, answering(model.fold, shown(), numbers))
        }
        Stage::Asked { seat, them, .. } => {
            let numbers = Numbers::of(seat.shared.genesis(), them, seat.key.public());
            meeting(model, asked(model.fold, numbers))
        }
        Stage::Late { .. } => told(
            "This invite was already used",
            "It works for one phone. Ask for a new one.",
            "Go on",
            Msg::Leave,
        ),
        Stage::Astray(why, _) => astray(*why),
        Stage::Talking(chat) => talking(model, chat),
    }
}

/// The page of a person who waits for an answer. `offered` says whether a phone has answered.
fn inviting(open: Option<Fold>, code: Option<Page>, offered: bool, typed: &str) -> Page {
    let (said, waits) = match Numbers::read(typed) {
        None => (Said::Quiet, None),
        Some(_) if offered => (Said::Refused(WRONG.to_owned()), None),
        Some(_) => (Said::Quiet, Some(label(NOTHING_YET))),
    };
    let kind = Keyed::Digits { most: None };
    let numbers = Field::new("numbers", "The numbers on their phone", kind, typed)
        .hint("Four times four, as they read them to you")
        .said(said);
    let kept = typed.to_owned();
    let heard = move |heard| match heard {
        Heard::Typed(Typed(typed)) => Msg::Numbers(typed),
        Heard::Enter | Heard::Escape => Msg::Numbers(kept.clone()),
    };
    let elsewhere = Layout::empty()
        .with("how", label("Send them this link. Then call them. Their phone shows numbers: type them here as they read them to you."))
        .with("copy", button("Copy the link", Go::Act(Msg::Copy)))
        .with("numbers", field(&numbers, heard))
        .with("waits", waits);
    plain(
        "Invite someone",
        Layout::empty()
            .with("how", label("Ask them to point their phone’s camera at this. Then point yours at the code on their phone."))
            .with("code", code)
            .with("elsewhere", folded(open, Fold::Elsewhere, "They are somewhere else", elsewhere))
            .with("stop", stop(open, "Stop inviting", "The code and the link stop working.")),
    )
}

/// The page that the link of an answer opens on the phone that sent the invite.
fn answered(open: Option<Fold>) -> Page {
    let no = Layout::empty()
        .with(
            "why",
            label(
                "Then anyone could have sent it. Call them, and type the numbers on their phone.",
            ),
        )
        .with("back", button("Back to the invite", Go::Act(Msg::Decline)));
    let body = column([
        ("then", label("Then it is them, and the talk can open.")),
        (
            "no",
            folded(open, Fold::Elsewhere, "No, the link came in a message", no),
        ),
    ]);
    let body = Body::Acting(body, "Yes, open the talk".into(), Ok(Go::Act(Msg::Take)));
    frame(
        "Did you just point your camera at their phone?",
        Back::Nowhere,
        body,
    )
}

/// The page of a person who opened an invite, until the one who sent it has taken them.
fn answering(open: Option<Fold>, code: Option<Page>, numbers: Numbers) -> Page {
    let elsewhere = Layout::empty()
        .with("how", label("Call them, and read these numbers to them. When they have typed them, the talk opens on their phone first."))
        .with("numbers", read_aloud(numbers))
        .with("wrong", label("If their phone says that the numbers are wrong, stop. Someone is in between."));
    plain(
        "One more step",
        Layout::empty()
            .with("how", label("Now show this to the person who invited you. Their camera reads it, and the talk opens."))
            .with("code", code)
            .with("why", label("Someone could have seen their code over a shoulder. This is how they know that it was you who answered."))
            .with("elsewhere", folded(open, Fold::Elsewhere, "They are somewhere else", elsewhere))
            .with("stop", stop(open, "Stop", "This phone forgets the invite.")),
    )
}

/// The page of a person who answered, when numbers were typed on the phone of whoever sent the invite. That can be someone
/// who changed the invite on its way, so the page asks for what only the other person's own voice can tell.
fn asked(open: Option<Fold>, numbers: Numbers) -> Page {
    let body = column([
        ("how", label("Read them these numbers, and ask.")),
        ("numbers", read_aloud(numbers)),
        (
            "call",
            label(
                "If you have not talked to them yet, call them now. Someone may have changed the invite on its way to you.",
            ),
        ),
        (
            "stop",
            stop(
                open,
                "No, the numbers are wrong",
                "Then someone is in between. Stop here, and ask them for a new invite.",
            ),
        ),
    ]);
    let act = Ok(Go::Act(Msg::TheirsOpened));
    let body = Body::Acting(body, "Yes, it has opened".into(), act);
    frame("Has the talk opened on their phone?", Back::Nowhere, body)
}

/// The numbers that one person reads to the other.
fn read_aloud(numbers: Numbers) -> Page {
    view! { Div {Attr::Class => "numbers"} [numbers.to_string()] }
}

fn stop(open: Option<Fold>, words: &str, then: &str) -> Page {
    let then = Layout::empty()
        .with("then", label(then))
        .with("stop", leaves("Stop"));
    folded(open, Fold::Leave, words, then)
}

/// The act that takes the talk, or the invite to it, from this phone.
fn leaves(words: &str) -> Page {
    Tone::Destructive.button(words, Go::Act(Msg::Leave))
}

/// A page with one sentence and one thing to do.
fn told(title: &str, words: &str, act: &str, msg: Msg) -> Page {
    frame(
        title,
        Back::Nowhere,
        Body::Acting(label(words), act.into(), Ok(Go::Act(msg))),
    )
}

fn plain(title: &str, parts: Layout<Msg>) -> Page {
    frame(title, Back::Nowhere, column(parts))
}

/// What a person seldom wants, behind a press of its own.
fn folded(open: Option<Fold>, fold: Fold, words: &str, body: Layout<Msg>) -> Page {
    let id = match fold {
        Fold::Elsewhere => "elsewhere",
        Fold::Leave => LEAVE,
    };
    Disclosure::new(words, disclosure::Fold::of_open(open == Some(fold)), id)
        .with_button([(Data("field"), id.to_owned())])
        .drawn("", Msg::Fold(fold), || vec![column(body)])
}

/// Where a link led that could not be followed.
fn astray(why: Astray) -> Page {
    let (title, words, on) = match why {
        Astray::Broken => (
            "This link is not whole",
            "A part of it is missing. Ask for it again, and copy all of it.",
            "Go on",
        ),
        Astray::Busy => (
            "There is room for one talk here",
            "To answer the new invite, leave this talk first. Then open the invite again.",
            "Back to the talk",
        ),
        Astray::NotMine => (
            "This code is for the phone that sent the invite",
            "Open it there, in the browser that shows the invite. Or call each other, and use the numbers.",
            "Go on",
        ),
    };
    told(title, words, on, Msg::GoOn)
}

fn talking(model: &Model, chat: &Chat) -> Page {
    let leave = Layout::empty()
        .with("here", label("Every message is removed from this phone, and you cannot come back to this talk. To write to them again, invite them again."))
        .with("there", label("The other person keeps everything that has arrived."))
        .with("leave", leaves("Leave"));
    let leave = folded(model.fold, Fold::Leave, "Leave this talk", leave);
    let messages = talk(
        &Messages,
        chat,
        Answered::In,
        0,
        "Say the first word.",
        &chat.talk,
        message,
        Place::row,
        // "Try again" tells the other program anew, which sends the oldest of what has not arrived, as far as one letter goes.
        |_, ()| Msg::TryNow,
    );
    let another = chat.talk.has_another().then(|| {
        line(
            "Another phone has opened this invite. It can read this talk.",
            [button("What now?", Go::Act(Msg::WhatNow))],
        )
    });
    let unopened =
        (chat.unopened > 0).then(|| line(UNOPENED, [button("All right", Go::Act(Msg::LeftOut))]));
    let keeping = model.keeping;
    let words = match keeping {
        Keeping::Kept => AWAY,
        Keeping::NoRoom | Keeping::Barred => AWAY_UNKEPT,
    };
    let foot = pinned(vec![
        another,
        unopened,
        loss(keeping),
        away(model.network, words),
    ]);
    let body = view! { Div [leave, messages] };
    let body = Body::Writing(body, write(chat));
    view! { Div [frame("Talk", Back::Nowhere, body), foot] }
}

/// What a person loses who closes the page now, when the device answered a keep with `keeping`.
pub(crate) fn unkept(keeping: Keeping) -> Option<&'static str> {
    match keeping {
        Keeping::Kept => None,
        Keeping::NoRoom => Some(NO_ROOM),
        Keeping::Barred => Some(BARRED),
    }
}

fn loss(keeping: Keeping) -> Option<Page> {
    unkept(keeping).map(|words| line(words, []))
}

fn away(network: Network, words: &str) -> Option<Page> {
    match network {
        Network::Here => None,
        Network::Trying => Some(line("Trying…", [])),
        Network::Away => Some(line(words, [button("Try now", Go::Act(Msg::TryNow))])),
    }
}

/// A page of the first meeting, which needs the network.
fn meeting(model: &Model, page: Page) -> Page {
    let lines = vec![loss(model.keeping), away(model.network, AWAY_FIRST)];
    view! { Div [page, pinned(lines)] }
}

/// The box to write in and the one way to send.
fn write(chat: &Chat) -> Write<Msg> {
    let field = Field::new(
        DRAFT,
        "Message",
        Unkeyed::Lines { most: LINES },
        &*chat.draft,
    );
    let send = match chat.words() {
        Ok(_) => Ok(Go::Press(
            When::Release,
            Handler::new((), |(), at| Msg::Send(at)),
        )),
        Err(Unfit::Blank) => Err("Write a message first".to_owned()),
        Err(Unfit::TooLong) => Err(TOO_LONG.to_owned()),
    };
    Write::new(&field, |Typed(words)| Msg::Typed(words), "Send", send)
}

/// The messages of the open talk, each marked when the relay refused it.
struct Messages;

impl Optic<Chat> for Messages {
    type Key = Place;
    type Focus = Words;

    fn keys(&self, chat: &Chat) -> Vec<Place> {
        chat.talk.said().keys().cloned().collect()
    }

    fn at<'a>(&self, chat: &'a Chat, place: &Place) -> Option<&'a Words> {
        chat.talk.said().get(place)
    }

    fn mark<'a>(&self, chat: &'a Chat, place: &Place, _now: u64) -> Mark<'a> {
        if chat.refused(place) {
            Mark::Refused { words: NOT_SENT }
        } else {
            Mark::Quiet
        }
    }
}

fn message(place: &Place, words: &Words, talk: &Talk) -> Message {
    let by = if place.root != *talk.me() {
        By::Other("Them".to_owned())
    } else if talk.arrived_through(place) {
        By::Me(Reached::Further(ARRIVED.to_owned()))
    } else {
        By::Me(Reached::Saved)
    };
    Message {
        by,
        at: Moment(place.at.and_utc().timestamp_millis()),
        words: words.as_str().to_owned(),
    }
}
