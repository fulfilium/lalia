//! The laws of a talk, over transports and people that behave badly.

use std::collections::{BTreeSet, VecDeque};

use lalia::key::Key;
use lalia::letter::Letter;
use lalia::said::{Event, Says, Unfit, Words};
use lalia::talk::{By, News, Place, Reached, Talk};
use prodrome::change::mk_change;
use prodrome::event::{Actor, Envelope, Hash, canonical_envelope, seal_hash};
use prodrome::exchange::{self, Report};
use prodrome::fpl::datetime_of;
use prodrome::sign::{KeyAdded, mk_key_revoked};
use proptest::prelude::*;

mod people;
use people::{ada, at, bo, carried, genesis, key, told, two, words};

/// A talk as nobody in particular sees it.
fn text(talk: &Talk) -> Vec<(Place, Words)> {
    talk.said()
        .iter()
        .map(|(place, message)| (place.clone(), message.words.clone()))
        .collect()
}

fn mine(talk: &Talk) -> Vec<(String, By)> {
    let by_me = |by: &By| matches!(by, By::Me(_));
    talk.said()
        .values()
        .filter(|m| by_me(&m.by))
        .map(|m| (m.words.as_str().to_owned(), m.by))
        .collect()
}

/// A letter of `by` to `to` that says that its writer holds `hold`.
fn reports(by: &Key, to: &Key, hold: BTreeSet<Hash>, prints: Vec<String>) -> Letter {
    let both = BTreeSet::new();
    let report = Report { both, more: hold };
    by.write_to(to.public(), exchange::Letter { report, prints })
}

/// The names in the report of `letter`, as the person of `reader` reads them.
fn names(letter: Letter, reader: &Key) -> BTreeSet<Hash> {
    let (_, report) = letter.report.open(reader.public()).expect("a report");
    &report.both | &report.more
}

/// Both programs open on a transport that delivers, and write until neither has news. The answer is how many letters
/// that took.
fn meet(talks: &mut [Talk; 2]) -> usize {
    let mut opens = |who: usize| talks[who].tell().expect("a letter");
    let mut under_way = VecDeque::from([(1, opens(0)), (0, opens(1))]);
    let mut letters = 0;
    while let Some((to, letter)) = under_way.pop_front() {
        letters += 1;
        assert!(letters <= 12, "the exchange did not end");
        under_way.extend(
            talks[to]
                .hear(vec![carried(letter)])
                .1
                .into_iter()
                .map(|answer| (1 - to, answer)),
        );
    }
    letters
}

/// What happens while the transport is bad.
#[derive(Clone, Debug)]
enum Turn {
    Say {
        who: usize,
        second: i64,
    },
    /// The program opens, and tells the other what it holds.
    Open {
        who: usize,
    },
    /// One letter under way arrives. It may stay under way, to arrive again, and it may arrive with prints cut out or
    /// cut short.
    Arrive {
        which: prop::sample::Index,
        stays: bool,
        cut: Vec<prop::sample::Index>,
        short: bool,
    },
    Lose {
        which: prop::sample::Index,
    },
}

fn turn() -> impl Strategy<Value = Turn> {
    let which = any::<prop::sample::Index>;
    prop_oneof![
        3 => (0..2_usize, 0..50_i64).prop_map(|(who, second)| Turn::Say { who, second }),
        2 => (0..2_usize).prop_map(|who| Turn::Open { who }),
        4 => (which(), any::<bool>(), prop::collection::vec(which(), 0..3), any::<bool>())
            .prop_map(|(which, stays, cut, short)| Turn::Arrive { which, stays, cut, short }),
        1 => which().prop_map(|which| Turn::Lose { which }),
    ]
}

/// Plays the turns, and answers how many messages were written.
fn play(talks: &mut [Talk; 2], turns: Vec<Turn>) -> usize {
    let mut under_way: Vec<(usize, Letter)> = Vec::new();
    let mut written = 0;
    for turn in turns {
        match turn {
            Turn::Say { who, second } => {
                written += 1;
                let news = talks[who]
                    .say(&words(&format!("message {written}")), at(second))
                    .expect("said");
                under_way.push((1 - who, talks[who].telling(&news).expect("a letter")));
            }
            Turn::Open { who } => {
                under_way.push((1 - who, talks[who].tell().expect("a letter")));
            }
            Turn::Arrive {
                which,
                stays,
                cut,
                short,
            } if !under_way.is_empty() => {
                let which = which.index(under_way.len());
                let (to, mut letter) = under_way[which].clone();
                if !stays {
                    under_way.swap_remove(which);
                }
                for index in cut {
                    if !letter.prints.is_empty() {
                        let print = index.index(letter.prints.len());
                        let whole = letter.prints.swap_remove(print);
                        if short {
                            letter.prints.push(whole[..whole.len() / 2].to_owned());
                        }
                    }
                }
                let marks = |talk: &Talk| {
                    mine(talk)
                        .iter()
                        .filter(|(_, by)| *by == By::Me(Reached::Them))
                        .count()
                };
                let before = marks(&talks[to]);
                under_way.extend(
                    talks[to]
                        .hear(vec![carried(letter)])
                        .1
                        .into_iter()
                        .map(|answer| (1 - to, answer)),
                );
                assert!(marks(&talks[to]) >= before, "a mark went away");
            }
            Turn::Lose { which } if !under_way.is_empty() => {
                under_way.swap_remove(which.index(under_way.len()));
            }
            Turn::Arrive { .. } | Turn::Lose { .. } => {}
        }
    }
    written
}

#[derive(Default)]
struct Kept {
    prints: Vec<String>,
    reached: BTreeSet<Hash>,
}

impl Kept {
    fn add(&mut self, news: &News) {
        self.prints.extend(news.prints.values().cloned());
        self.reached.extend(news.reached.iter().copied());
    }
}

/// What bo can write to harm ada, each signed by bo's own key.
fn harm(which: usize, target: Hash) -> Vec<String> {
    let genesis = seal_hash(&Envelope::<Event>::Genesis(genesis()));
    let name = |key: &Key| key.actor().clone();
    let said = |actor: Actor, message: &str| {
        let time = datetime_of(at(7).naive_utc()).expect("a time");
        let event = Event::of(
            message.to_owned(),
            time,
            actor,
            Says::Said {
                text: words("a lie"),
            },
        );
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

proptest! {
    #[test]
    fn both_read_the_same_talk_once_every_print_arrived(turns in prop::collection::vec(turn(), 0..40)) {
        let mut talks = two();
        let written = play(&mut talks, turns);
        let letters = meet(&mut talks);
        prop_assert!(letters <= 8, "{letters} letters");
        prop_assert_eq!(text(&talks[0]), text(&talks[1]));
        prop_assert_eq!(talks[0].said().len(), written);
        for talk in &talks {
            prop_assert!(mine(talk).iter().all(|(_, by)| *by == By::Me(Reached::Them)));
            prop_assert!(told(talk).prints.is_empty());
        }
    }

    #[test]
    fn nothing_that_bo_writes_changes_what_is_read_as_adas(
        said in 1..5_usize,
        harms in prop::collection::vec(0..4_usize, 1..6),
    ) {
        let mut talks = two();
        for second in 0..said {
            talks[0].say(&words("mine"), at(i64::try_from(second).expect("small"))).expect("said");
        }
        meet(&mut talks);
        let before = mine(&talks[0]);
        let target = talks[0].said().keys().next().expect("a message").name;
        let prints = harms.iter().flat_map(|which| harm(*which, target)).collect();
        let letter = reports(&bo(), &ada(), BTreeSet::new(), prints);
        talks[0].hear(vec![carried(letter.clone())]);
        talks[1].hear(vec![carried(letter)]);
        prop_assert_eq!(mine(&talks[0]), before);
        let as_adas = talks[1].said().values().filter(|m| m.by == By::Them).count();
        prop_assert_eq!(as_adas, said);
        meet(&mut talks);
        prop_assert_eq!(text(&talks[0]), text(&talks[1]));
    }

    /// Many letters heard at once are the same letters heard one by one.
    #[test]
    fn hearing_many_letters_is_hearing_each(turns in prop::collection::vec((0..2_usize, 0..50_i64, any::<bool>()), 1..12)) {
        let [mut ada, mut bo] = two();
        let mut letters = Vec::new();
        for (who, second, heard) in turns {
            let text = words(&format!("at {second}"));
            if who == 0 {
                let news = ada.say(&text, at(second)).expect("said");
                if heard { bo.hear(vec![ada.telling(&news).expect("a letter")]); }
            } else {
                let news = bo.say(&text, at(second)).expect("said");
                letters.push(bo.telling(&news).expect("a letter"));
            }
        }
        let mut one_by_one = ada.clone();
        ada.hear(letters.clone());
        for letter in letters {
            one_by_one.hear(vec![letter]);
        }
        prop_assert_eq!(ada.said(), one_by_one.said());
    }

    /// What the device kept opens as the same talk with the same marks, in whatever order it is read, and when two pages
    /// of one person kept it together.
    #[test]
    fn what_was_kept_is_the_talk(
        turns in prop::collection::vec((any::<bool>(), 0..3_usize, 0..50_i64), 1..20),
    ) {
        let [mut page, mut bo] = two();
        let mut beside = page.clone();
        let mut kept = Kept::default();
        for (delivered, who, second) in turns {
            let text = words(&format!("at {second}"));
            match who {
                0 => { bo.say(&text, at(second)).expect("said"); }
                1 => {
                    let news = page.say(&text, at(second)).expect("said");
                    kept.add(&news);
                    beside.join(news.prints.into_values(), &news.reached);
                }
                _ => {
                    let news = beside.say(&text, at(second)).expect("said");
                    kept.add(&news);
                    page.join(news.prints.into_values(), &news.reached);
                }
            }
            if delivered {
                for _ in 0..2 {
                    bo.hear(vec![told(&page)]);
                    let news = page.hear(vec![told(&bo)]).0;
                    kept.add(&news);
                    beside.join(news.prints.into_values(), &news.reached);
                }
            }
        }
        prop_assert_eq!(beside.said(), page.said());
        let [mut opened, _] = two();
        opened.join(kept.prints.into_iter().rev(), &kept.reached);
        prop_assert_eq!(opened.said(), page.said());
    }

    #[test]
    fn a_text_that_is_no_letter_is_not_read(noise in ".*", name in "[0-9a-fA-F]{0,70}") {
        prop_assert!(Letter::parse(&noise).is_err());
        let is_name = name.len() == 64 && !name.contains(char::is_uppercase);
        let named = Hash::of_bytes(b"a name");
        let text = reports(&bo(), &ada(), [named].into(), Vec::new()).print();
        prop_assert!(Letter::parse(&text).is_ok());
        let text = text.replace(&named.to_hex(), &name);
        prop_assert_eq!(Letter::parse(&text).is_ok(), is_name);
    }

    #[test]
    fn prints_that_are_no_objects_change_nothing_that_is_read(prints in prop::collection::vec(".*", 0..5)) {
        let mut talks = two();
        talks[0].say(&words("good night"), at(1)).expect("said");
        meet(&mut talks);
        let before = talks[0].said().clone();
        let mut letter = told(&talks[1]);
        letter.prints = prints;
        let (news, answers) = talks[0].hear(vec![letter]);
        prop_assert_eq!(talks[0].said(), &before);
        prop_assert_eq!((news, answers), (News::default(), Vec::new()));
    }
}

/// A long talk crosses in letters that each fit, and what one brought can be read before the next.
#[test]
fn a_talk_that_fits_in_no_letter_crosses_in_many() {
    let [mut ada, mut bo] = two();
    for n in 0..60 {
        ada.say(&words(&format!("{n}{}", "é".repeat(9_000))), at(n))
            .expect("said");
    }
    let mut letter = ada.tell().expect("a letter");
    for so_far in 0.. {
        let text = letter.print();
        assert!(text.len() < 200 << 10, "{} bytes", text.len());
        let before = bo.said().len();
        let Some(answer) = bo.hear(vec![letter]).1.pop() else {
            break;
        };
        assert!(
            bo.said().len() > before || bo.said().len() == 60,
            "{so_far}"
        );
        let Some(next) = ada.hear(vec![answer]).1.pop() else {
            break;
        };
        letter = next;
    }
    assert_eq!(bo.said().len(), 60);
}

/// Each program takes no message of the other that says "no", as one of another version could, and each offers it again in
/// every letter.
#[test]
fn an_exchange_ends_where_each_side_refuses_an_object() {
    let mut talks = two();
    for talk in &mut talks {
        for (second, text) in [(1, "no"), (2, "yes")] {
            talk.say(&words(text), at(second)).expect("said");
        }
    }
    let mut under_way = vec![(1, talks[0].tell().expect("a letter"))];
    let mut letters = 0;
    while let Some((to, mut letter)) = under_way.pop() {
        letters += 1;
        assert!(letters <= 12, "the exchange did not end");
        letter.prints.retain(|print| !print.contains("text='no'"));
        let answers = talks[to].hear(vec![letter]).1.into_iter();
        under_way.extend(answers.map(|answer| (1 - to, answer)));
    }
    assert!(letters > 2, "both were heard");
    for talk in &mut talks {
        assert!(
            told(talk)
                .prints
                .iter()
                .any(|print| print.contains("text='no'"))
        );
    }
}

/// Someone with the invite reports that they hold everything, and no message of ada's says that it arrived.
#[test]
fn a_report_of_somebody_else_marks_nothing() {
    let [mut ada, _] = two();
    ada.say(&words("hello"), at(1)).expect("said");
    let hold = names(told(&ada), &bo());
    for (by, reached) in [("c", Reached::Here), ("b", Reached::Them)] {
        let report = reports(&key(by), &people::ada(), hold.clone(), Vec::new());
        ada.hear(vec![carried(report)]);
        assert_eq!(mine(&ada), [("hello".to_owned(), By::Me(reached))]);
    }
    // A report of the stranger alone does not keep the message from bo.
    let [mut ada, mut bo] = two();
    ada.say(&words("hello"), at(1)).expect("said");
    let hold = names(told(&ada), &people::bo());
    ada.hear(vec![reports(&key("c"), &people::ada(), hold, Vec::new())]);
    bo.hear(vec![told(&ada)]);
    assert_eq!(bo.said().len(), 1);
}

#[test]
fn a_message_that_fits_in_no_letter_is_no_message() {
    assert!(Words::try_from("é".repeat(10_000)).is_ok());
    assert_eq!(Words::try_from("é".repeat(10_001)), Err(Unfit::TooLong));
    assert_eq!(Words::try_from(" \n".to_owned()), Err(Unfit::Blank));
}

/// The parser reads a print with other spacing, and the program would send it on under another name.
#[test]
fn an_object_in_another_form_is_not_kept() {
    let [mut ada, mut bo] = two();
    ada.say(&words("hello"), at(1)).expect("said");
    let mut letter = ada.tell().expect("a letter");
    for print in &mut letter.prints {
        *print = print.replace("(genesis", "( genesis");
    }
    let (news, _) = bo.hear(vec![letter]);
    for (name, print) in &news.prints {
        assert_eq!(*name, Hash::of_bytes(print.as_bytes()));
    }
    assert_eq!(bo.said().len(), 0);
}

#[test]
fn a_program_that_lost_everything_gets_the_talk_again() {
    let mut talks = two();
    talks[0].say(&words("one"), at(1)).expect("said");
    talks[1].say(&words("two"), at(2)).expect("said");
    meet(&mut talks);
    let whole = text(&talks[0]);
    let [_, empty] = two();
    talks[1] = empty;
    meet(&mut talks);
    assert_eq!(text(&talks[1]), whole);
}

#[test]
fn a_clock_that_goes_back_keeps_my_messages_in_the_order_written() {
    let [mut talk, _] = two();
    for (text, second) in [("first", 9), ("second", 3), ("third", 9)] {
        talk.say(&words(text), at(second)).expect("said");
    }
    assert_eq!(
        mine(&talk)
            .iter()
            .map(|(text, _)| text.as_str())
            .collect::<Vec<_>>(),
        ["first", "second", "third"]
    );
}

/// The stored form of a message. A change of it is a change of every store that a person has.
#[test]
fn the_print_of_a_message_is_this() {
    let [mut talk, _] = two();
    talk.say(&words("  it's late\ngood night "), at(1))
        .expect("said");
    let prints = told(&talk).prints;
    let change = prints
        .iter()
        .find(|print| print.starts_with("Change("))
        .expect("a change");
    let key = format!("k{}", ada().public().as_str());
    let genesis = seal_hash(&Envelope::<Event>::Genesis(genesis())).to_hex();
    let first = Talk::enter(&self::genesis(), ada(), bo().public().clone());
    let rests_on = names(told(&first), &bo());
    let rests_on = rests_on.first().expect("the registration").to_hex();
    assert_eq!(
        change
            .replace(&key, "KEY")
            .replace(&genesis, "GENESIS")
            .replace(&rests_on, "BEFORE"),
        r#"Change(genesis='GENESIS', deps=('BEFORE',), event=Said(message='KEY-1000000', at=datetime(1970, 1, 1, 0, 0, 1), actor='KEY', text="it's late\ngood night"))"#
    );
}
