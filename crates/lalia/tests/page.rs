//! What the page of a talk does with what it is told, and what waits so that nothing moves while it is read.

use chrono::{Offset, Utc};
use lalia::app::{Ask, Change, Lalia, Msg, Network, Parcel, Stage};
use lalia::chat::{Chat, Reader};
use lalia::flags::{Device, Flags, Store};
use lalia::meeting::{Seat, Whom};
use lalia::talk::Talk;
use prosopon::Effect;
use viewtree::program::Hearing;
use viewtree::state::ObjectKey;
use viewtree::{Covered, Program, Runtime, Scroll};

mod people;
use people::{ada, arrived, at, bo, carried, delivered, shared, two, words};

/// Ada's page, whose reader sees all of it, and bo.
fn pages() -> (Runtime<Lalia>, Talk) {
    let [_, talk] = two();
    let seat = Seat {
        key: ada(),
        shared: shared(),
        whom: Whom::TakenBy(bo().public().clone()),
    };
    let (mut page, _) = Runtime::start(Flags {
        address: String::new(),
        link: None,
        zone: Utc.fix(),
        device: Device::Talk(Box::new(seat), Store::default()),
    });
    see_all(&mut page);
    (page, talk)
}

fn chat(page: &Runtime<Lalia>) -> &Chat {
    let Stage::Talking(chat) = &page.model().stage else {
        panic!("no talk is open");
    };
    chat
}

/// Every element painted is in view.
fn see_all(page: &mut Runtime<Lalia>) {
    page.look(&(1..1000).collect::<Vec<_>>());
}

type Effects = Vec<<Lalia as Program>::Effect>;

/// A letter arrives, as the host hands it over.
fn arrives(page: &mut Runtime<Lalia>, from: &Talk) -> Effects {
    page.hear(
        Msg::Heard(delivered(vec![from.tell()])),
        Hearing::Reading,
        &Covered::default(),
    )
    .0
    .effects
}

/// Both hold what the other wrote.
fn meet(page: &mut Runtime<Lalia>, bo: &mut Talk) {
    for _ in 0..2 {
        bo.hear(vec![carried(chat(page).talk.tell())]);
        arrives(page, bo);
        page.apply();
    }
    see_all(page);
}

fn goes_to_the_end(effects: &Effects) -> bool {
    effects.contains(&Effect::Scroll { to: Scroll::End })
}

#[test]
fn a_new_message_stands_after_the_last_and_does_not_wait() {
    let (mut page, mut bo) = pages();
    bo.say(words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    bo.say(words("two"), at(2)).expect("said");
    let effects = arrives(&mut page, &bo);
    assert_eq!((shown(&page).len(), page.waiting()), (2, 0));
    assert!(goes_to_the_end(&effects));
}

#[test]
fn a_reader_further_up_is_not_moved() {
    let (mut page, mut bo) = pages();
    page.own(Msg::Reader(Reader::FurtherUp));
    bo.say(words("one"), at(1)).expect("said");
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    assert_eq!((shown(&page).len(), chat(&page).unseen.len()), (1, 1));
    // The end of the page answers the line.
    page.own(Msg::Reader(Reader::AtTheEnd));
    assert_eq!(chat(&page).unseen.len(), 0);
}

#[test]
fn show_goes_to_the_first_message_that_is_not_in_view() {
    let (mut page, mut bo) = pages();
    bo.say(words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    page.own(Msg::Reader(Reader::FurtherUp));
    for (n, said) in [(2, "two"), (3, "three")] {
        bo.say(words(said), at(n)).expect("said");
        arrives(&mut page, &bo);
    }
    let field = chat(&page).unseen.first().expect("the second").row();
    assert_eq!(chat(&page).unseen.len(), 2);
    let to = Scroll::Into { field };
    assert!(page.own(Msg::Show).effects == [Effect::Scroll { to }]);
    assert_eq!(chat(&page).unseen.len(), 0);
}

/// Ada's page shows her messages of seconds 1 and 9, and bo writes one of second 5 before he hears of the later one.
fn crossed() -> (Runtime<Lalia>, Talk) {
    let (mut page, mut bo) = pages();
    page.own(Msg::Sent(words("first"), at(1)));
    meet(&mut page, &mut bo);
    page.own(Msg::Sent(words("last"), at(9)));
    see_all(&mut page);
    bo.say(words("late"), at(5)).expect("said");
    (page, bo)
}

/// The messages on the page, which may wait behind those of the talk.
fn shown(page: &Runtime<Lalia>) -> Vec<String> {
    let Stage::Talking(chat) = &page.seen().stage else {
        panic!("no talk");
    };
    let said = chat.talk.said().values();
    said.map(|m| m.words.as_str().to_owned()).collect()
}

/// A letter that brought something is kept on the device, and then answered.
fn kept_and_answered(effects: &Effects) -> bool {
    matches!(
        effects[..],
        [
            Effect::Post { ask: Ask::Keep, .. },
            Effect::Post { ask: Ask::Post, .. },
            ..
        ]
    )
}

#[test]
fn a_late_message_waits_for_a_press_and_the_exchange_does_not() {
    let (mut page, mut bo) = crossed();
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    assert_eq!(
        (shown(&page), page.waiting()),
        (vec!["first".to_owned(), "last".to_owned()], 1)
    );
    // A letter that comes after it is answered too.
    bo.say(words("next"), at(20)).expect("said");
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    page.apply();
    assert_eq!(shown(&page), ["first", "late", "last", "next"]);
}

/// While the page is behind, both models write the message, and each on what it holds, so the two are not one object. The
/// page names what was written, as `web/page/main.ts` does, and then shows the talk as it is.
#[test]
fn writing_shows_what_waits() {
    let (mut page, mut bo) = crossed();
    arrives(&mut page, &bo);
    let kept = page.own(Msg::Sent(words("mine"), at(30))).effects;
    let Effect::Post {
        body: Parcel::Device(Change::Keep { prints, .. }),
        ..
    } = &kept[0]
    else {
        panic!("not kept");
    };
    let wrote = ObjectKey(prints[0].0.clone());
    page.pend(wrote.clone(), []);
    let includes = Covered {
        includes: [wrote].into(),
        ..Covered::default()
    };
    page.hear(Msg::Reader(Reader::AtTheEnd), Hearing::Reading, &includes);
    assert_eq!(shown(&page), ["first", "late", "last", "mine"]);
    see_all(&mut page);
    bo.hear(vec![carried(chat(&page).talk.tell())]);
    arrives(&mut page, &bo);
    assert_eq!(Lalia::unanswered(page.seen()).len(), 0);
}

#[test]
fn a_mark_does_not_wait() {
    let (mut page, mut bo) = pages();
    page.own(Msg::Sent(words("good night"), at(1)));
    see_all(&mut page);
    assert_eq!(Lalia::unanswered(page.model()).len(), 1);
    bo.hear(vec![chat(&page).talk.tell()]);
    arrives(&mut page, &bo);
    assert_eq!(
        (Lalia::unanswered(page.model()).len(), page.waiting()),
        (0, 0)
    );
}

#[test]
fn a_press_empties_the_box_and_leaves_the_caret_in_it() {
    let (mut page, _) = pages();
    let press = |page: &mut Runtime<Lalia>, draft: &str| {
        page.own(Msg::Typed(draft.to_owned()));
        page.own(Msg::Send).effects
    };
    let focus: <Lalia as Program>::Effect = Effect::Focus {
        field: "draft".to_owned(),
    };
    let ask = Ask::Time(words("hello"));
    let time = Effect::Timer { ask, after: 0 };
    assert!(press(&mut page, " hello\n") == [time, focus.clone()]);
    assert_eq!(chat(&page).draft, "");
    assert!(press(&mut page, " \n") == [focus]);
}

#[test]
fn words_that_no_time_can_be_given_go_back_to_the_box() {
    let (mut page, _) = pages();
    page.own(Msg::Sent(words("one"), chrono::DateTime::<Utc>::MAX_UTC));
    page.own(Msg::Unsent(words("two")));
    assert_eq!((shown(&page).len(), chat(&page).draft.as_str()), (0, "two"));
}

#[test]
fn the_page_tells_what_it_holds_when_the_network_is_back() {
    let (mut page, _) = pages();
    assert!(page.own(Msg::Network(Network::Away)).effects.is_empty());
    assert!(matches!(
        page.own(Msg::Opened).effects[..],
        [Effect::Post { .. }]
    ));
}

#[test]
fn a_press_looks_for_the_network_and_only_an_answer_ends_the_look() {
    let (mut page, _) = pages();
    page.own(Msg::Network(Network::Away));
    let effects = page.own(Msg::TryNow).effects;
    assert!(matches!(effects[..], [Effect::Post { .. }]));
    assert_eq!(page.model().network, Network::Trying);
    page.own(Msg::Network(Network::Away));
    assert_eq!(page.model().network, Network::Away);
}

/// What is no letter changes nothing that is read, and the person is told once.
#[test]
fn what_is_no_letter_is_left_out() {
    let (mut page, mut bo) = pages();
    bo.say(words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    let delivery = arrived(&["{}".to_owned(), "no letter".to_owned()]);
    page.hear(Msg::Heard(delivery), Hearing::Reading, &Covered::default());
    assert_eq!((shown(&page).len(), chat(&page).unopened), (1, 2));
    page.own(Msg::LeftOut);
    assert_eq!(chat(&page).unopened, 0);
}

#[test]
fn a_message_that_is_too_long_stays_in_the_box() {
    let (mut page, _) = pages();
    let long = "a".repeat(10_001);
    page.own(Msg::Typed(long.clone()));
    let effects = page.own(Msg::Send).effects;
    assert!(matches!(
        effects[..],
        [Effect::Toast { .. }, Effect::Focus { .. }]
    ));
    assert_eq!(chat(&page).draft, long);
}
