//! What the page of a talk does with what it is told, and what waits so that nothing moves while it is read.

use lalia::app::{Lalia, Msg};
use prosopon::Effect;
use simulator::{Line, System};
use viewtree::live::{Fault, Heard, Reach, Refusal};
use viewtree::{Moment, News, Program};

mod people;
use people::world::names::*;
use people::world::{Relay, Who, arrives, meets, met, talks};
use people::{Phone, hears, meet, posts, relay, room, said, says, see_all, two, writes};

/// The messages on the page, which may wait behind those of the talk.
fn shown(page: &Phone) -> Vec<String> {
    said(&page.seen().stage)
}

fn refused(page: &mut Phone) {
    let to = relay(page);
    says(page, to, Heard::Refused(Refusal::Words(String::new())));
}

#[test]
fn a_new_message_stands_after_the_last_and_does_not_wait() {
    let [mut page, mut bo] = two();
    writes(&mut bo, "one", 1);
    meet(&mut page, &mut bo);
    see_all(&mut page);
    writes(&mut bo, "two", 2);
    hears(&mut page, posts(&mut bo));
    assert_eq!(
        (shown(&page).len(), page.news()),
        (2, News::New { rows: 1 })
    );
}

/// Ada's page shows her messages of seconds 1 and 9, and bo writes one of second 5 before he hears of the later one.
fn crossed() -> [Phone; 2] {
    let [mut page, mut bo] = two();
    writes(&mut page, "first", 1);
    meet(&mut page, &mut bo);
    writes(&mut page, "last", 9);
    see_all(&mut page);
    writes(&mut bo, "late", 5);
    [page, bo]
}

#[test]
fn a_late_message_waits_for_a_press_and_the_exchange_does_not() {
    let [mut page, mut bo] = crossed();
    hears(&mut page, posts(&mut bo));
    assert_eq!(
        (shown(&page), page.news()),
        (
            vec!["first".to_owned(), "last".to_owned()],
            News::New { rows: 1 }
        )
    );
    // What waits is told to bo as heard, and a letter that comes after it is answered too.
    for (text, second) in [("next", 20), ("and next", 21)] {
        assert_eq!(posts(&mut page).len(), 1);
        writes(&mut bo, text, second);
        hears(&mut page, posts(&mut bo));
    }
    page.apply();
    assert_eq!(shown(&page), ["first", "late", "last", "next", "and next"]);
}

#[test]
fn a_mark_does_not_wait() {
    let [mut page, mut bo] = two();
    meet(&mut page, &mut bo);
    writes(&mut page, "good night", 1);
    see_all(&mut page);
    assert_eq!(Lalia::unanswered(page.model()).len(), 1);
    hears(&mut bo, posts(&mut page));
    hears(&mut page, posts(&mut bo));
    assert_eq!(
        (Lalia::unanswered(page.model()).len(), page.news()),
        (0, News::None)
    );
}

/// Bo hears the message of second 9, and his letter that says so brings the one of second 5. It answers her, so all of it
/// is shown, and the late one is told as new until it is in view.
#[test]
fn a_mark_brings_the_late_message_that_comes_in_the_same_letter() {
    let [mut page, mut bo] = crossed();
    hears(&mut bo, posts(&mut page));
    hears(&mut page, posts(&mut bo));
    assert_eq!(Lalia::unanswered(page.seen()).len(), 0);
    assert_eq!(
        (shown(&page), page.news()),
        (
            vec!["first".to_owned(), "late".to_owned(), "last".to_owned()],
            News::New { rows: 1 }
        )
    );
}

/// What the relay refuses is said at once, and what the other person writes is heard meanwhile. The letter goes again only
/// for a try, or as a part of another one.
#[test]
fn a_refusal_does_not_wait_and_the_other_person_is_still_heard() {
    let [mut page, mut bo] = two();
    meet(&mut page, &mut bo);
    writes(&mut page, "one", 9);
    see_all(&mut page);
    refused(&mut page);
    let no = || Fault::Refused(String::new());
    assert_eq!(room(&page).relay(), Ok(Reach::Failed(no())));
    assert_eq!((posts(&mut page).len(), page.news()), (0, News::None));
    refused(&mut page);
    // Another letter goes at once, and what was said of the first stands until the relay answers.
    writes(&mut page, "and one", 10);
    assert_eq!(room(&page).relay(), Ok(Reach::Failed(no())));
    refused(&mut page);
    page.own(Msg::TryNow);
    assert_eq!(room(&page).relay(), Ok(Reach::Trying(no())));
    assert_eq!(posts(&mut page).len(), 1);
    assert_eq!(room(&page).relay(), Ok(Reach::Here));
    refused(&mut page);
    writes(&mut bo, "two", 11);
    hears(&mut page, posts(&mut bo));
    assert_eq!(shown(&page), ["one", "and one", "two"]);
}

#[test]
fn a_press_empties_the_box_and_leaves_the_caret_in_it() {
    let [mut page, _] = two();
    let focus: <Lalia as Program>::Effect = Effect::Focus {
        field: "draft".to_owned(),
    };
    assert_eq!(writes(&mut page, " hello\n", 1), [focus]);
    assert_eq!((shown(&page).len(), room(&page).typed.as_str()), (1, ""));
    assert_eq!(writes(&mut page, " \n", 2), []);
    assert_eq!(shown(&page).len(), 1);
}

#[test]
fn words_that_no_time_can_be_given_stay_in_the_box() {
    let [mut page, _] = two();
    page.own(Msg::Typed("one".to_owned()));
    for time in [i64::MAX, -1] {
        page.own(Msg::Send(Moment(time)));
        assert_eq!((shown(&page).len(), room(&page).typed.as_str()), (0, "one"));
    }
}

#[test]
fn a_press_looks_for_the_network_and_only_an_answer_ends_the_look() {
    let [mut page, _] = two();
    let to = relay(&page);
    let look = |page: &Phone, stands: Reach<String>| assert_eq!(room(page).relay(), Ok(stands));
    says(&mut page, to.clone(), Heard::Unreached);
    assert_eq!(posts(&mut page).len(), 0);
    says(&mut page, to.clone(), Heard::Unreached);
    page.own(Msg::TryNow);
    look(&page, Reach::Trying(Fault::Away));
    says(&mut page, to, Heard::Unreached);
    look(&page, Reach::Failed(Fault::Away));
}

/// Bo and ada have met, on the library's simulator.
fn talking() -> System<Relay> {
    System::new(Relay::default()).run(met())
}

/// Whether ada's page `who` says that her phone does not have what she sees.
fn unkept(system: &System<Relay>, who: Who) -> bool {
    let words = Lalia::view(system.model(who)).words();
    words.contains("could not keep")
}

/// How often the page of `who` said something aloud.
fn announced(system: &System<Relay>, who: Who) -> usize {
    let says = |line: &&Line| matches!(line, Line::Shown { effect } if effect.contains("Announce"));
    system.log(who).iter().filter(says).count()
}

/// The device has no room for one message, and keeps it with a later one.
#[test]
fn the_notice_goes_when_nothing_is_unkept() {
    let device = |system: &System<Relay>| {
        let room = system.model(Ada).stage.room().expect("a seat");
        room.talk().device().map_err(str::to_owned)
    };
    let no_room = Ok(Reach::Failed(Fault::Refused(NoRoom)));
    let system = talking().run([
        Device(Ada, Unkept(NoRoom)),
        Act(Ada, Writes(1, "one")),
        Arrive(Keep(Ada)),
    ]);
    assert_eq!(
        (device(&system), announced(&system, Ada)),
        (no_room.clone(), 1)
    );
    // Nobody is told twice, and a try on a phone that is still full changes nothing.
    let system = system.run([Act(Ada, Writes(2, "two")), Wait(6_000)]);
    assert_eq!((device(&system), announced(&system, Ada)), (no_room, 1));
    let system = system.run([
        Device(Ada, Kept),
        Act(Ada, Writes(3, "three")),
        Arrive(Keep(Ada)),
    ]);
    assert_eq!(device(&system), Ok(Reach::Here));
    assert!(!unkept(&system, Ada));
}

/// The phone is full while ada invites, and is the same phone when she takes who answers.
#[test]
fn a_full_phone_is_told_once_while_two_meet() {
    let meeting = |device| {
        let steps = meets(false).into_iter();
        let steps = steps.flat_map(|step| {
            step.into_iter()
                .chain(arrives(&[Ada, BoScans(AdasInvite)], 4))
        });
        System::new(Relay::default()).run([device].into_iter().chain(steps))
    };
    let full = meeting(Device(Ada, Unkept(NoRoom)));
    assert!(talks(&full, Ada) && unkept(&full, Ada));
    let told = |system: &System<Relay>| announced(system, Ada);
    assert_eq!(told(&full), told(&meeting(Device(Ada, Kept))) + 1);
}

/// Another page of the same person kept what this one could not. Nothing is lost then, and nothing says so.
#[test]
fn what_another_page_kept_is_kept() {
    // The tab that her camera opened is her second one.
    let second = AdaScans(BosAnswer);
    let system = talking()
        .run([
            Open(second),
            Device(Ada, Unkept(NoRoom)),
            Act(Bo, Writes(1, "one")),
        ])
        // Bo's letter comes to this page, and not yet to the second one.
        .run(arrives(&[Bo, Ada], 2));
    assert!(unkept(&system, Ada));
    // The second one keeps the letter and then its place. No time passes, so this page does not try again by itself.
    let system = system.run([
        Device(Ada, Kept),
        Arrive(Frame(second)),
        Arrive(Keep(second)),
        Arrive(Keep(second)),
    ]);
    assert!(!unkept(&system, Ada));
}

/// What is no letter changes nothing that is read, and the person is told once.
#[test]
fn what_is_no_letter_is_left_out() {
    let system = talking()
        .run([Act(Bo, Writes(1, "one"))])
        .settle()
        .run([Happens(JunkForTheInviter)])
        .settle();
    let unopened =
        |system: &System<Relay>| system.model(Ada).stage.room().expect("a seat").unopened;
    assert_eq!(
        (said(&system.model(Ada).stage).len(), unopened(&system)),
        (1, 3)
    );
    assert_eq!(unopened(&system.run([Act(Ada, SaysAllRight)])), 0);
}

#[test]
fn a_message_that_is_too_long_stays_in_the_box() {
    let [mut page, _] = two();
    let long = "a".repeat(10_001);
    page.own(Msg::Typed(long.clone()));
    let effects = page.own(Msg::Send(Moment(0))).effects;
    assert_eq!((effects, &room(&page).typed), (Vec::new(), &long));
}
