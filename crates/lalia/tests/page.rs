//! What the page of a talk does with what it is told, and what waits so that nothing moves while it is read.

use lalia::app::{Ask, Lalia, Msg, Network, Stage};
use lalia::chat::{Chat, Reader};
use lalia::device::Held;
use lalia::flags::{Device, Flags};
use lalia::meeting::{Seat, Whom};
use lalia::talk::Talk;
use prosopon::{Effect, Keeping};
use viewtree::program::Hearing;
use viewtree::state::ObjectKey;
use viewtree::{Covered, Moment, News, Program, Runtime, Scroll};

mod people;
use people::{ada, arrived, at, bo, carried, delivered, shared, told, two, words};

/// Ada's page, whose reader sees all of it, and bo.
fn pages() -> (Runtime<Lalia>, Talk) {
    let [_, talk] = two();
    let seat = Seat {
        key: ada(),
        shared: shared(),
        whom: Whom::TakenBy(bo().public().clone()),
        after: None,
    };
    let (mut page, _) = Runtime::start(Flags {
        address: String::new(),
        link: None,
        device: Device::Talk(Box::new(seat), Vec::new()),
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
    page.look(None, &(1..1000).collect::<Vec<_>>());
}

type Effects = Vec<<Lalia as Program>::Effect>;

/// A letter arrives, as the host hands it over.
fn arrives(page: &mut Runtime<Lalia>, from: &Talk) -> Effects {
    let hear = |delivery| {
        let read = Covered::default();
        let heard = page.hear(Msg::Heard(delivery), Hearing::Reading, &read);
        heard.0.effects
    };
    delivered(&[told(from)])
        .into_iter()
        .flat_map(hear)
        .collect()
}

/// Ada writes `text`, and presses "Send" at `second`.
fn writes(page: &mut Runtime<Lalia>, text: &str, second: i64) -> Effects {
    page.own(Msg::Typed(text.to_owned()));
    page.own(Msg::Send(Moment(at(second).timestamp_millis())))
        .effects
}

/// Both hold what the other wrote.
fn meet(page: &mut Runtime<Lalia>, bo: &mut Talk) {
    for _ in 0..2 {
        bo.hear(vec![carried(told(&chat(page).talk))]);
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
    bo.say(&words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    bo.say(&words("two"), at(2)).expect("said");
    let effects = arrives(&mut page, &bo);
    assert_eq!(
        (shown(&page).len(), page.news()),
        (2, News::New { rows: 1 })
    );
    assert!(goes_to_the_end(&effects));
}

#[test]
fn a_reader_further_up_is_not_moved() {
    let (mut page, mut bo) = pages();
    page.own(Msg::Reader(Reader::FurtherUp));
    bo.say(&words("one"), at(1)).expect("said");
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    assert_eq!(shown(&page).len(), 1);
}

/// Ada's page shows her messages of seconds 1 and 9, and bo writes one of second 5 before he hears of the later one.
fn crossed() -> (Runtime<Lalia>, Talk) {
    let (mut page, mut bo) = pages();
    writes(&mut page, "first", 1);
    meet(&mut page, &mut bo);
    writes(&mut page, "last", 9);
    see_all(&mut page);
    bo.say(&words("late"), at(5)).expect("said");
    (page, bo)
}

/// The messages on the page, which may wait behind those of the talk.
fn shown(page: &Runtime<Lalia>) -> Vec<String> {
    let Stage::Talking(chat) = &page.seen().stage else {
        panic!("no talk");
    };
    let said = chat.talk.said().values();
    said.map(|words| words.as_str().to_owned()).collect()
}

/// A letter that brought something is kept on the device, and then answered.
fn kept_and_answered(effects: &Effects) -> bool {
    let mut then = effects
        .iter()
        .skip_while(|it| !matches!(it, Effect::Keep { .. }));
    then.any(|it| matches!(it, Effect::Post { ask: Ask::Post, .. }))
}

#[test]
fn a_late_message_waits_for_a_press_and_the_exchange_does_not() {
    let (mut page, mut bo) = crossed();
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    assert_eq!(
        (shown(&page), page.news()),
        (
            vec!["first".to_owned(), "last".to_owned()],
            News::New { rows: 1 }
        )
    );
    // A letter that comes after it is answered too.
    bo.say(&words("next"), at(20)).expect("said");
    assert!(kept_and_answered(&arrives(&mut page, &bo)));
    page.apply();
    assert_eq!(shown(&page), ["first", "late", "last", "next"]);
}

/// The library names what was written, and `web/page/main.ts` then shows the talk as it is.
#[test]
fn writing_shows_what_waits() {
    let (mut page, mut bo) = crossed();
    arrives(&mut page, &bo);
    writes(&mut page, "mine", 30);
    let wrote = ObjectKey("mine".to_owned());
    page.pend(wrote.clone(), []);
    let includes = Covered {
        includes: [wrote].into(),
        ..Covered::default()
    };
    page.hear(Msg::Reader(Reader::AtTheEnd), Hearing::Reading, &includes);
    assert_eq!(shown(&page), ["first", "late", "last", "mine"]);
    see_all(&mut page);
    bo.hear(vec![carried(told(&chat(&page).talk))]);
    arrives(&mut page, &bo);
    assert_eq!(Lalia::unanswered(page.seen()).len(), 0);
}

#[test]
fn a_mark_does_not_wait() {
    let (mut page, mut bo) = pages();
    writes(&mut page, "good night", 1);
    see_all(&mut page);
    assert_eq!(Lalia::unanswered(page.model()).len(), 1);
    bo.hear(vec![told(&chat(&page).talk)]);
    arrives(&mut page, &bo);
    assert_eq!(
        (Lalia::unanswered(page.model()).len(), page.news()),
        (0, News::None)
    );
}

/// Bo hears the message of second 9, and his letter that says so brings the one of second 5.
#[test]
fn a_mark_does_not_wait_for_the_late_message_that_comes_in_the_same_letter() {
    let (mut page, mut bo) = crossed();
    bo.hear(vec![told(&chat(&page).talk)]);
    arrives(&mut page, &bo);
    assert_eq!(Lalia::unanswered(page.seen()).len(), 0);
    assert_eq!(
        (shown(&page), page.news()),
        (
            vec!["first".to_owned(), "last".to_owned()],
            News::New { rows: 1 }
        )
    );
}

#[test]
fn a_press_empties_the_box_and_leaves_the_caret_in_it() {
    let (mut page, _) = pages();
    let focus: <Lalia as Program>::Effect = Effect::Focus {
        field: "draft".to_owned(),
    };
    let sent = writes(&mut page, " hello\n", 1);
    assert!(sent.len() > 1 && sent.last() == Some(&focus));
    assert_eq!((shown(&page).len(), chat(&page).draft.as_str()), (1, ""));
    assert_eq!(writes(&mut page, " \n", 2), []);
    assert_eq!(shown(&page).len(), 1);
}

#[test]
fn words_that_no_time_can_be_given_stay_in_the_box() {
    let (mut page, _) = pages();
    page.own(Msg::Typed("one".to_owned()));
    page.own(Msg::Send(Moment(i64::MAX)));
    assert_eq!((shown(&page).len(), chat(&page).draft.as_str()), (0, "one"));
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

/// The device has no room for one message, and keeps it with the next one.
#[test]
fn the_notice_goes_when_nothing_is_unkept() {
    let (mut page, _) = pages();
    let mut keeps = |text, second| {
        let [Effect::Keep { roots, .. }, ..] = &writes(&mut page, text, second)[..] else {
            panic!("it is kept first");
        };
        roots
            .iter()
            .map(|root| root.thing.clone())
            .collect::<Vec<_>>()
    };
    let first = keeps("one", 1);
    let both = keeps("two", 2);
    assert!(first.iter().all(|thing| both.contains(thing)));
    page.own(Msg::Kept(Keeping::NoRoom));
    assert_eq!(page.model().keeping, Keeping::NoRoom);
    page.own(Msg::Added(Held::read(&both)));
    assert_eq!(page.model().keeping, Keeping::Kept);
    // The device refuses to keep a place in the mailbox: nothing of the talk is lost, and nobody is told so.
    assert_eq!(page.own(Msg::Kept(Keeping::NoRoom)).effects, []);
}

/// What is no letter changes nothing that is read, and the person is told once.
#[test]
fn what_is_no_letter_is_left_out() {
    let (mut page, mut bo) = pages();
    bo.say(&words("one"), at(1)).expect("said");
    meet(&mut page, &mut bo);
    for delivery in arrived(&["{}".to_owned(), "no letter".to_owned()]) {
        page.hear(Msg::Heard(delivery), Hearing::Reading, &Covered::default());
    }
    assert_eq!((shown(&page).len(), chat(&page).unopened), (1, 2));
    page.own(Msg::LeftOut);
    assert_eq!(chat(&page).unopened, 0);
}

#[test]
fn a_message_that_is_too_long_stays_in_the_box() {
    let (mut page, _) = pages();
    let long = "a".repeat(10_001);
    page.own(Msg::Typed(long.clone()));
    let effects = page.own(Msg::Send(Moment(0))).effects;
    assert_eq!((effects, &chat(&page).draft), (Vec::new(), &long));
}
