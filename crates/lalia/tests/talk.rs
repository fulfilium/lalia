//! The laws of a talk, over a relay and people that behave badly.

use std::collections::BTreeSet;

use lalia::key::Key;
use lalia::said::{Event, Says, Unfit, Words};
use prodrome::change::mk_change;
use prodrome::event::{Actor, Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::exchange::{self, Report, SignedReport};
use prodrome::fpl::datetime_of;
use prodrome::sign::{KeyAdded, Secret, mk_key_revoked};
use proptest::prelude::*;
use prosopon::Thing;
use simulator::{Move, Parcel, System, laws, schedules};

mod people;
use people::world::{Action, Event as Happens, Relay, Who, going, met, open};
use people::{
    Phone, ada, bo, genesis, hears, meet, opens, posts, room, said, shared, two, words, writes,
};

type Letter = exchange::Letter<SignedReport>;

fn read(phone: &Phone) -> Vec<String> {
    said(&phone.model().stage)
}

/// What bo can write to harm ada, each signed by bo's own key.
fn harm(which: usize, target: Hash) -> Vec<String> {
    let genesis = seal_hash(&Envelope::<Event>::Genesis(genesis()));
    let name = |key: &Key| key.actor().clone();
    let said = |actor: Actor, message: &str| {
        let time = datetime_of(chrono::DateTime::UNIX_EPOCH.naive_utc()).expect("a time");
        let text = words("a lie");
        let event = Event::of(message.to_owned(), time, actor, Says::Said { text });
        Envelope::Change(mk_change(genesis, Vec::new(), event).expect("a change"))
    };
    let object = match which {
        0 => said(name(&ada()), "forged"),
        // Ada's key for a message, so that the two would be one entity.
        1 => said(name(&bo()), &format!("k{}-0", ada().public().as_str())),
        2 => Envelope::KeyAdded(KeyAdded {
            genesis,
            actor: name(&ada()),
            key: bo().public().clone(),
        }),
        _ => Envelope::KeyRevoked(
            mk_key_revoked(genesis, vec![target], name(&ada()), ada().public().clone())
                .expect("a revocation"),
        ),
    };
    let signature = Envelope::<Event>::Signed(bo().sign(&seal_hash(&object)));
    vec![canonical_envelope(&object), canonical_envelope(&signature)]
}

/// The person writes some words at a second of their clock.
fn writing() -> impl Strategy<Value = Move<Who, Action, Happens>> {
    let who = prop::sample::select(&[Who::Ada, Who::Bo] as &'static [_]);
    let words = prop::sample::select(&["Hi", "Tea?", "At five"] as &'static [_]);
    (who, 0..50_i64, words)
        .prop_map(|(who, second, words)| Move::Act(who, Action::Writes(second, words)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The laws of the library hold, and what the two write is read, at most 8 letters carry what they lack after a bad
    /// time, and no mark of a message comes back or stays.
    #[test]
    fn both_read_the_same_talk(mut turns in schedules(&[Who::Ada, Who::Bo], writing(), 40)) {
        turns.retain(|happens| !matches!(happens, Move::Device(..)));
        let schedule = [met(), turns.clone()].concat();
        laws::converges(&Relay::default(), &schedule);
        laws::keeps(&Relay::default(), &schedule);

        let both = [Who::Ada, Who::Bo];
        let mut system = System::new(Relay::default()).run(met());
        let mut written = 0;
        for happens in turns {
            if let Move::Act(who, Action::Writes(..)) = happens
                && open(&system, who)
            {
                written += 1;
            }
            let hears = match happens {
                Move::Arrive(Parcel::Frame(who)) | Move::Again(Parcel::Frame(who)) => Some(who),
                _ => None,
            };
            let before = hears.filter(|who| open(&system, *who));
            let before = before.map(|who| (who, going(&system, who)));
            system = system.run([happens]);
            if let Some((who, before)) = before {
                prop_assert!(going(&system, who).is_subset(&before), "a mark came back");
            }
        }
        // Both pages are open, and then each one's line opens anew.
        let reopens = [both.map(Move::Open), both.map(Move::Cut)].concat();
        let system = system.run(reopens);
        let posted = system.world().posted;
        let system = system.settle();
        let letters = system.world().posted - posted;
        prop_assert!(letters <= 8, "{} letters", letters);
        for who in both {
            prop_assert_eq!(said(&system.model(who).stage).len(), written);
            prop_assert!(going(&system, who).is_empty());
        }
    }

    #[test]
    fn nothing_that_bo_writes_changes_what_is_read_as_adas(
        count in 1..5_u8,
        harms in prop::collection::vec(0..4_usize, 1..6),
    ) {
        let [mut ada, mut bo] = two();
        for second in 0..count {
            writes(&mut ada, &format!("mine {second}"), second.into());
        }
        let target = room(&ada).talk().unanswered().pop_first().expect("a message").0;
        let target = Hash::new(target).expect("a name");
        meet(&mut ada, &mut bo);
        let before = read(&ada);
        let prints = harms.iter().flat_map(|which| harm(*which, target)).collect();
        let report = Report::Begin { both: BTreeSet::new(), more: BTreeSet::new() };
        let secret = Secret::new(&"b".repeat(64)).expect("64 digits");
        let letter = exchange::Letter { report, prints }.sign(&secret, people::ada().public());
        let letter = Thing::from(letter.print());
        for phone in [&mut ada, &mut bo] {
            hears(phone, vec![letter.clone()]);
        }
        meet(&mut ada, &mut bo);
        prop_assert!(room(&ada).talk().unanswered().is_empty());
        for phone in [&mut ada, &mut bo] {
            phone.apply();
            let mine: Vec<_> = read(phone).into_iter().filter(|it| it != "a lie").collect();
            prop_assert_eq!(&mine, &before);
        }
        prop_assert_eq!(read(&ada), read(&bo));
    }
}

/// A letter of which prints are cut out or cut short does no harm, and the whole one is read after it.
#[test]
fn a_letter_with_prints_cut_out_or_cut_short_does_no_harm() {
    let [mut ada, _] = two();
    for (text, second) in [("one", 1), ("two", 2)] {
        writes(&mut ada, text, second);
    }
    opens(&mut ada);
    let whole = posts(&mut ada).remove(0);
    let text = whole.text().expect("a text");
    let prints = Letter::parse(text).expect("a letter").prints.len();
    for (first, second) in (0..prints).flat_map(|first| (0..=first).map(move |it| (first, it))) {
        for short in [false, true] {
            let mut letter = Letter::parse(text).expect("a letter");
            // The later print first, so that the earlier one keeps its place.
            for print in BTreeSet::from([first, second]).into_iter().rev() {
                let cut = letter.prints.remove(print);
                if short {
                    letter.prints.insert(print, cut[..cut.len() / 2].to_owned());
                }
            }
            let [_, mut bo] = two();
            hears(&mut bo, vec![letter.print().into()]);
            hears(&mut bo, vec![whole.clone()]);
            assert_eq!(
                read(&bo),
                ["one", "two"],
                "without {first} and {second}, {short}"
            );
        }
    }
}

/// A letter fits in what the relay takes, however its words are printed.
#[test]
fn a_talk_that_fits_in_no_letter_crosses_in_many() {
    let [mut ada, mut bo] = two();
    for n in 0..30 {
        writes(&mut ada, &format!("{n}{}", "é".repeat(9_000)), n);
    }
    for letter in meet(&mut ada, &mut bo) {
        let bytes = letter.bytes().len();
        assert!(bytes < 200 << 10, "{bytes} bytes");
    }
    assert_eq!(read(&bo).len(), 30);
}

#[test]
fn a_message_that_fits_in_no_letter_is_no_message() {
    assert!(Words::try_from("é".repeat(10_000)).is_ok());
    assert_eq!(Words::try_from("é".repeat(10_001)), Err(Unfit::TooLong));
    assert_eq!(Words::try_from(" \n".to_owned()), Err(Unfit::Blank));
}

#[test]
fn a_clock_that_goes_back_keeps_my_messages_in_the_order_written() {
    let [mut ada, _] = two();
    for (text, second) in [("first", 9), ("second", 3), ("third", 9)] {
        writes(&mut ada, text, second);
    }
    assert_eq!(read(&ada), ["first", "second", "third"]);
}

/// The stored form of a message. A change of it is a change of every store that a person has.
#[test]
fn the_print_of_a_message_is_this() {
    let [mut talk, _] = two();
    writes(&mut talk, "  it's late\ngood night ", 1);
    opens(&mut talk);
    let letter = posts(&mut talk).remove(0);
    let prints = Letter::parse(letter.text().expect("a text"))
        .expect("a letter")
        .prints;
    let change = prints
        .iter()
        .find(|print| print.starts_with("Change("))
        .expect("a change");
    let key = format!("k{}", ada().public().as_str());
    let genesis = seal_hash(&Envelope::<Event>::Genesis(shared().genesis().clone())).to_hex();
    assert_eq!(
        change.replace(&key, "KEY").replace(&genesis, "GENESIS"),
        r#"Change(genesis='GENESIS', deps=(), event=Said(message='KEY-1000000', at=datetime(1970, 1, 1, 0, 0, 1), actor='KEY', text="it's late\ngood night"))"#
    );
}
