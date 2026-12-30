//! What the page of a talk does with what it is told, and what waits so that nothing moves while it is read.

use lalia::app::{Lalia, Model, Msg};
use prosopon::Effect;
use simulator::{Line, Move, System};
use viewtree::live::{Fault, Heard, Reach, Refusal};
use viewtree::{Moment, News, Program};

mod people;
use people::world::names::*;
use people::world::{
    Action, Event as Happens, Relay, Schedule, Who, arrives, going, meets, met, talks,
};
use people::{Phone, hears, meet, posts, relay, room, said, says, see_all, two, writes};

/// The messages on `page`, the model that its lists are a view of: what waits is not among them.
fn shown(page: &Model) -> Vec<String> {
    said(&page.stage)
}

fn refused(page: &mut Phone) {
    let to = relay(page);
    says(page, to, Heard::Refused(Refusal::Words(String::new())));
}

/// Ada has every message of her page in view, from its start.
fn reads() -> Move<Who, Action, Happens> {
    Look(Ada, 0..9)
}

/// Everything between the two tabs arrives.
fn all_arrives() -> Schedule {
    arrives(&[Ada, Bo], 6)
}

#[test]
fn a_new_message_stands_after_the_last_and_does_not_wait() {
    let story = [
        vec![Act(Bo, Writes(1, "one"))],
        all_arrives(),
        vec![reads(), Act(Bo, Writes(2, "two"))],
        all_arrives(),
    ];
    let system = talking().run(story.concat());
    assert_eq!(
        (shown(system.seen(Ada)).len(), system.news(Ada)),
        (2, News::New { rows: 1 })
    );
}

/// Ada's page shows her messages of seconds 1 and 9, and bo writes one of second 5 before he hears of the later one.
fn crossed() -> Schedule {
    let first = vec![Act(Ada, Writes(1, "first"))];
    let then = vec![
        Act(Ada, Writes(9, "last")),
        reads(),
        Act(Bo, Writes(5, "late")),
        // Each device keeps what it was given, signs, and keeps what it signed.
        Arrive(Keep(Ada)),
        Arrive(Keep(Ada)),
        Arrive(Keep(Ada)),
        Arrive(Keep(Bo)),
        Arrive(Keep(Bo)),
        Arrive(Keep(Bo)),
    ];
    [first, all_arrives(), then].concat()
}

#[test]
fn a_late_message_waits_for_a_press_and_the_exchange_does_not() {
    let story = [crossed(), vec![Arrive(Request(Bo, 0)), Arrive(Frame(Ada))]];
    let system = talking().run(story.concat());
    assert_eq!(
        (shown(system.seen(Ada)), system.news(Ada)),
        (
            vec!["first".to_owned(), "last".to_owned()],
            News::New { rows: 1 }
        )
    );
    // What waits is told to bo as heard, and a letter that comes after it is answered too.
    let mut system = system;
    for writes in [Writes(20, "next"), Writes(21, "and next")] {
        system = system.run(all_arrives());
        assert!(going(&system, Bo).is_empty());
        system = system.run([Act(Bo, writes)]);
    }
    let system = system.run(all_arrives());
    assert!(going(&system, Bo).is_empty());
    assert_eq!(
        (shown(system.seen(Ada)).len(), system.news(Ada)),
        (2, News::New { rows: 3 })
    );
    let system = system.run([Apply(Ada)]);
    assert_eq!(
        shown(system.seen(Ada)),
        ["first", "late", "last", "next", "and next"]
    );
}

#[test]
fn a_mark_does_not_wait() {
    let system = talking().run([Act(Ada, Writes(1, "good night")), reads()]);
    assert_eq!(Lalia::sealed(system.seen(Ada)).unanswered.len(), 1);
    let system = system.run(all_arrives());
    assert_eq!(
        (
            Lalia::sealed(system.seen(Ada)).unanswered.len(),
            system.news(Ada)
        ),
        (0, News::None)
    );
}

/// Bo has no network while her message of second 9 reaches the relay. Once back he hears it, and the letter that he had
/// sent by then is lost. The one he sends next brings the message of second 5 and his mark. The mark shows at once, and
/// the late message waits until a person asks for it.
#[test]
fn a_late_message_waits_also_in_the_letter_that_brings_a_mark() {
    let lost = vec![
        Cut(Bo),
        Arrive(Request(Ada, 0)),
        Back(Bo),
        Arrive(Frame(Bo)),
        Lose(Request(Bo, 0)),
        Wait(6_000),
    ];
    let system = talking().run([crossed(), lost].concat());
    let posted = system.world().posted;
    let system = system.run([Arrive(Request(Bo, 0)), Arrive(Frame(Ada))]);
    assert_eq!(system.world().posted - posted, 1);
    assert_eq!(Lalia::sealed(system.model(Ada)).unanswered.len(), 0);
    assert_eq!(
        (shown(system.seen(Ada)), system.news(Ada)),
        (
            vec!["first".to_owned(), "last".to_owned()],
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
    assert_eq!(shown(page.seen()), ["one", "and one", "two"]);
}

#[test]
fn a_press_empties_the_box_and_leaves_the_caret_in_it() {
    let [mut page, _] = two();
    let focus: <Lalia as Program>::Effect = Effect::Focus {
        field: "draft".to_owned(),
    };
    assert_eq!(writes(&mut page, " hello\n", 1), [focus]);
    assert_eq!(
        (shown(page.seen()).len(), room(&page).typed.as_str()),
        (1, "")
    );
    assert_eq!(writes(&mut page, " \n", 2), []);
    assert_eq!(shown(page.seen()).len(), 1);
}

#[test]
fn words_that_no_time_can_be_given_stay_in_the_box() {
    let [mut page, _] = two();
    page.own(Msg::Typed("one".to_owned()));
    for time in [i64::MAX, -1] {
        page.own(Msg::Send(Moment(time)));
        assert_eq!(
            (shown(page.seen()).len(), room(&page).typed.as_str()),
            (0, "one")
        );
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
        // The device keeps what it was given, signs, and then keeps what it signed.
        Arrive(Keep(Ada)),
        Arrive(Keep(Ada)),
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
        Arrive(Keep(Ada)),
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
