# Design: a talk between two people

This note was written before the code. It says what a talk means, what the first look at the libraries showed, what a
person sees in each state, and in which order the work is done. "The note" below is
[`design-two-owners.md`](https://github.com/fulfilium/prodrome/blob/main/docs/design-two-owners.md) of the Prodrome,
which designs the exchange, the two roots, the first meeting and the relay. This note does not repeat it.

## What a talk means

```text
Talk          = a set of objects, closed under parents
said root     : Talk -> a map from Place to Words      Place = (time, name, root), in that order
shown a b     = said a  joined with  said b            the keys differ, because each holds its root
hear          = union of the sets
arrived x     = x is in said(my root) of the objects that the other program has reported
```

- **A message** is the word of one root key. The reader labels it by the root that proved it, never by the name that
  the writer gave.
- **The exchange is a join.** Union does not care about loss that is repaired, repetition or order, so the talk needs no
  sequence number, no acknowledgement and no retry counter. One letter does both halves:
  `{ hold: the tips of what I hold, prints: what you lack }`. A program answers a letter that brought it something, or
  that shows that the other lacks something. When neither is true, the exchange ends.
- **"Arrived" is not a new fact.** It is read from the `hold` of the other person's letters.
- **Both people see one order**, because the three parts of a place are the same on both sides.

## The hypothesis: is the other person's program a keeper of a `Shelf`?

In meaning, yes. In the types of the revision that we pin, no. We ran a `Shelf` over this chat's own events to check.

What holds: ada seals a message, bo's shelf joins the object, ada's shelf joins an answer with bo's heads and no object,
and the message settles. "Arrived" is "settled, under the other side's heads". The function that decides it
(`prosopon_store::covers`) is the one that the exchange needs.

What stops it, in the order of weight:

| Place | What it does | Why a talk cannot use it |
|---|---|---|
| `Shelf::seal`, `Recorded::print(event, at, actor)` | Makes one unsigned object for one write, by an actor's name | A message here is two objects, the event and its signature. The shelf has no place for a key, and `Store::object(key)` answers one object. A sealed write is proven for nobody. |
| `Folded::read(replica)` | A function of the replica alone | A talk is read once for each root. The reading needs the root, and the shelf has nowhere to hold it. |
| `Shelf::frontier` | One set of names that only grows, fed by `heads` and by the heads of each `value` | A talk has two holders: this device and the other person. A value that the device's own keeper computed settles a write that the other person never received. |
| The same frontier | Only grows | When the other person's program has lost its store, its true report cannot say so, and nothing is sent again. The outbox stays empty. |
| `Syncing::Send { objects, readings }` | Sends the shelf's own unsettled writes | It does not say what this side holds, so the other side cannot compute what to send. That suits a keeper that sends everything each time, and not a peer. |
| `Shelf::own` | Holds the writes sealed since the shelf was made | After a reload the message is held, and it is no longer an own write: it has no mark, and it is not sent again. |
| `Shelf::join` | Believes the name beside a text until it reads the text | One bad name refuses the whole message with the good objects in it. A false text under a true name is accepted, and then the true text for that name is not taken when it arrives. A keeper is trusted; a stranger is not. |

So the chat does not use a `Shelf`, and it does not bend to look like one. What would make the two one thing is in
[`what-was-missing.md`](what-was-missing.md).

## The types

- `Words`: a text that is not blank. A blank draft makes no `Words`, so there is no blank message.
- `Says::Said { text }`: the one event.
- `Letter { hold: set of names, prints: list of texts }`: a message between programs. It is parsed once, at the edge. A
  text that is no letter is no value of the type, and nothing past the edge sees it. It does not carry the note's
  `unsendable` list: this chat has no sealed parts, so the list would always be empty.
- `Talk`: my secret key, the other's root key, the prints, and the reading of them. `say`, `tell` and `hear` are its
  three operations. The name of a print is computed from its text, in `hear`.
- `By::Me(Reached) | By::Them`: whose message it is. Only a message of mine has a mark.

**The one general piece** is the exchange: `tell` and `hear` over a set of objects. It names no message, so it belongs
in a library. The list of what was missing says so.

`arrived` is a reading, and not a flag. A first version asked whether everything above a message was reported. The law
"nothing that the other person writes changes what is read as mine" then failed: a false revocation, which nobody had
reported yet, took the mark away.

**What this deletes** against a usual chat: an outbox, an acknowledgement message, a retry queue with counters, a list of
delivered messages, and a conflict rule.

### Five questions for each concept

**`Letter`.** *Meaning:* a report of a set, and a part of that set. *Already there:* yes, both halves are functions of the
two sets, so nothing about it is stored. *Law:* hearing a letter twice is hearing it once, and the order of letters does
not matter for what is held. *By construction:* it has one parser and no other way in. *What goes:* acknowledgements.

**The two reports, `theirs` and `reached`.** *Meaning:* `theirs` is what the other program says it holds now, and
`reached` is everything that it has ever said it holds. *Already there:* one could be thought to be the other, and the
frontier of a `Shelf` makes that mistake. A mark must never go away, so it needs the union. What to send must follow a
store that was lost, so it needs the last report. *Law:* `reached` is a monotone join, and `theirs` is the last value.
*By construction:* only `hear` writes them, and both from one letter. *What goes:* a "sent" flag on each message.

**`Place`.** *Meaning:* where a message stands in the talk. *Already there:* the time, the name and the root are in the
objects. *Law:* it is a total order that both sides compute alike. *By construction:* it is the key of the map, so an
unsorted talk cannot be written. *What goes:* a sort at each place that shows messages.

## What the person sees

The pictures are made with the library's own components at 390 points of width, before the page existed. The codes
and numbers in them are samples.

| | |
|---|---|
| **Nobody yet.** One sentence and one thing to do. No account, no name, no settings. | <img src="drawings/nobody-yet.png" width="260"> |
| **Inviting.** The code is the link, so the other person's own camera opens it. The secret stands after `#`, which a browser never sends to a server. | <img src="drawings/inviting.png" width="260"> |
| **Answering.** The person who was invited shows a code back. The reason is told as something that a person can picture: someone saw the code over a shoulder. The word "key" does not appear. | <img src="drawings/answering.png" width="260"> |
| **Not in one room.** They call each other and read numbers. The two answers are the only two outcomes. | <img src="drawings/by-voice.png" width="260"> |
| **The talk, with nothing said.** | <img src="drawings/nothing-said.png" width="260"> |
| **The talk.** Mine stand at the right, are tinted and say "You". The quiet mark is the word "arrived"; before it, there is nothing to read, because nothing is asked of the person. | <img src="drawings/the-talk.png" width="260"> |
| **No network.** Writing works. One line at the foot says what happens to the words. | <img src="drawings/no-network.png" width="260"> |
| **The invite was already used.** | <img src="drawings/invite-used.png" width="260"> |
| **Something could not be opened.** | <img src="drawings/not-opened.png" width="260"> |
| **The other side seems to have a new key.** Said as "another phone", with the one check that settles it. | <img src="drawings/new-key.png" width="260"> |
| **The relay has not been reached for a while.** | <img src="drawings/relay-away.png" width="260"> |
| **Leaving.** What goes, and what the other person keeps. | <img src="drawings/leaving.png" width="260"> |

What changed between the first drawing and these: the Send button was unavailable while the box was empty, and it said
why. It then changed its size and its line at the first letter, so the box moved under the finger. Now the button is
always the same, and a press with an empty box puts the caret in the box. Messages were bold, as the titles of a
list's items are, and now they are plain text.

### The states of sending a message

| State | What the person sees |
|---|---|
| Before | The box and "Send". |
| Just tapped | The message stands in the talk, the box is empty with the caret in it, and the talk is at its end. |
| Tapped with an empty box | The caret goes in the box. Nothing else changes. |
| On its way | The same as "just tapped". Nothing spins, because nothing is wanted of the person. |
| Kept here, with no network | The same, and one line at the foot: "No connection. What you write is kept here and goes when it is back." |
| Refused | Nobody else can refuse it. When the device has no usable time, the words go back in the box: "Not sent: the clock of this device is not set. Set it, then send again." |
| Done | "arrived" stands after the time. The message does not move. |
| Undone | Not offered. The other person keeps what arrived, and a button must not say otherwise. |

### The states of receiving one

| State | What the person sees |
|---|---|
| Reading the end of the talk | The new message stands under the last one, and the talk follows. |
| Reading further up | Nothing moves. The new message is at the end when they go there. |
| It belongs before a message that they see | Nothing moves. One line at the foot says "A message arrived further up." with "Show", which brings it into the talk and into sight. Writing something shows it too. |

The library has a rule for the last case: a reading that would move what is in view waits behind "1 update". It holds the
whole letter back, so the program neither joins it nor answers it, and each later letter waits behind it. The other
person's messages would then not say "arrived" until the reader pressed. So the letter is always heard, and only the
message waits.

**`late`, the messages that wait.** *Meaning:* the places before the last one shown that were not shown. *Already there:*
the library knows the rows in view and does not tell the program. *Law:* what is shown is all that is said, without
`late`, and an exchange never depends on it. *By construction:* only `Msg::Heard` fills it, from the two readings.
*What goes:* nothing yet. It goes when the library can hold back a drawing and not a message.

### Two simplicities

*Behavior.* The person learns one mark and one line. There is one way to send. An error speaks only when the person can
do something. *Code.* The exchange is two functions. The talk is read again as a whole after each change, which is simple
and costs time in a long talk: with 1,000 messages, writing one more took 38 ms in the test build. Part 2 keeps a talk
over a reload, so it must do better. *Where both differ:* a message that waits costs the person one line and one press, and
the code one set. Without it, a message would push away the line that they are reading.

## The order of the work

1. **The talk between two programs in one browser.** The schema, writing, the exchange, one reading for each person, the
   page, and two views side by side over a cable that is a function call. A cable that loses, repeats, reorders and cuts
   is the test of the law. A reload starts a new talk, because the keys and the store on the device come with part 2.
2. **Who is who.** Keys, the invite, the answer, the numbers to compare, the store on the device, and leaving.
3. **The relay and the envelope.** `nix run .` then serves both, and two browser windows are two people.
4. **`what-was-missing.md`, finished**, in the order of cost.

## Where this departs from the note

- A message is named by its writer's key and its instant, and not by a random name. One key writes one message at one
  instant (the program moves a second one on by a millisecond), so the name is as unique, and the program stays a
  function of what it is told. An onlooker of the objects learns nothing more: both facts stand in the object already.
- A letter has no `unsendable` list, for the reason above.
- The Prodrome that this Prosopon pins does not yet take a stranger's texts without names (stage 1 of the note).
  `Talk::hear` computes each name from its text, and a comment there says which stage deletes the line.
