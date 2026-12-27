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
arrived x     = the other program has reported x and my signature on it
```

- **A message** is the word of one root key. The reader labels it by the root that proved it, never by the name that
  the writer gave.
- **The exchange is a join.** Union does not care about loss that is repaired, repetition or order, so the talk needs no
  sequence number of its own, no acknowledgement message and no retry counter. One letter does both halves:
  a report of what I hold, and the prints that you lack. The report states its run and its number in that run
  (see "A run"). The library decides what is owed, and the exchange ends when
  neither side owes a letter (see "The exchange is the library's").
- **"Arrived" is not a new fact.** It is read from the reports in the other person's letters.
- **Both people see one order**, because the three parts of a place are the same on both sides.

## The hypothesis: is the other person's program a keeper of a `Shelf`?

Yes. In the types of Prosopon `e96b104` it was not yet, and what follows says what stood in the way. We ran a `Shelf`
over this chat's own events to check. Since Prosopon `54cea83` there is a shelf whose writers sign
(`prosopon_store::signed::Shelf`), no row of the table holds any more, and this chat stands on it: see "The talk stands on
the library's shelf".

What holds: ada seals a message, bo's shelf joins the object, ada's shelf joins an answer with bo's heads and no object,
and the message settles. "Arrived" is "settled, under the other side's heads". The function that decides it
(`prosopon_store::covers`) is the one that the exchange needs.

What stopped it, in the order of weight:

| Place | What it does | Why a talk cannot use it |
|---|---|---|
| `Shelf::seal`, `Recorded::print(event, at, actor)` | Makes one unsigned object for one write, by an actor's name | A message here is two objects, the event and its signature. The shelf has no place for a key, and `Store::object(key)` answers one object. A sealed write is proven for nobody. |
| `Folded::read(replica)` | A function of the replica alone | A talk is read once for each root. The reading needs the root, and the shelf has nowhere to hold it. |
| `Shelf::frontier` | One set of names that only grows, fed by `heads` and by the heads of each `value` | A talk has two holders: this device and the other person. A value that the device's own keeper computed settles a write that the other person never received. |
| The same frontier | Only grows | When the other person's program has lost its store, its true report cannot say so, and nothing is sent again. The outbox stays empty. |
| `Syncing::Send { objects, readings }` | Sends the shelf's own unsettled writes | It does not say what this side holds, so the other side cannot compute what to send. That suits a keeper that sends everything each time, and not a peer. |
| `Shelf::own` | Holds the writes sealed since the shelf was made | After a reload the message is held, and it is no longer an own write: it has no mark, and it is not sent again. |
| `Shelf::join` | Believes the name beside a text until it reads the text | One bad name refuses the whole message with the good objects in it. A false text under a true name is accepted, and then the true text for that name is not taken when it arrives. A keeper is trusted; a stranger is not. |

So the first chat had no `Shelf`, and did not bend to look like one. What would make the two one thing went into
[`what-was-missing.md`](what-was-missing.md), and the library then built it.

## The types

- `Words`: a text that is not blank. A blank draft makes no `Words`, so there is no blank message.
- `Says::Said { text }`: the one event.
- `Said`: the shared part that the two write, over the library's signed shelf. `Live<Talk>` of the library holds
  it, and keeps and sends.
- `Room`: a seat, and the talk that it begins. It is made from a seat and in no other way. `Room::stands` reads which page
  that is: inviting, answering, asked, late or talking.
- The reading is a map from `Place` to `Words`, and whose a message is stands in its place. Whether it has arrived is
  the library's `Standing` of the write: what each holder has said of it.

**The one general piece** is the exchange over a set of objects. It names no message, so it belongs
in a library. It was written here first, and since the Prodrome `861b2f4` the library has it.

`arrived` is a reading, and not a flag. A first version asked whether everything above a message was reported. The law
"nothing that the other person writes changes what is read as mine" then failed: a false revocation, which nobody had
reported yet, took the mark away.

**What this deletes** against a usual chat: an outbox, an acknowledgement message, a retry queue with counters, a list of
delivered messages, and a conflict rule.

### Five questions for each concept

**`Letter`.** *Meaning:* a report of a set, and a part of that set. *Already there:* yes, both halves are functions of the
two sets, so nothing about it is stored. *Law:* hearing a letter twice is hearing it once, and the order of letters does
not matter for what is held. *By construction:* it has one parser and no other way in. *What goes:* acknowledgement messages.

**The reports.** The library's shelf keeps them. *Meaning:* what one run of the other program reported is what that run
holds, and `reached` is everything that any of them has said it holds. *Already there:* one could be thought to be the
other, and the frontier of a `Shelf` makes that mistake. A mark must never go away, so it needs `reached`. What to send
must follow a store that was lost, so it needs the account of the run that lives now. *Law:* `reached` is a monotone join,
and so is the account of each run, so the order in which letters arrive says nothing. *By construction:* only the shelf
writes them. *What goes:* a "sent" flag on each message.

**`Place`.** *Meaning:* where a message stands in the talk. *Already there:* the time, the name and the root are in the
objects. *Law:* it is a total order that both sides compute alike. *By construction:* it is the key of the map, so an
unsorted talk cannot be written. *What goes:* a sort at each place that shows messages.

## What the person sees

The pictures are of the built page at 390 points of width, made by the scenes in `web/e2e/`.

**One page has one main act.** What a person seldom wants stands in a fold: a line that opens. Under it stands the
truth about what the press does, and then the button, which is red when it takes the talk or the invite from the
phone. Every other act is quiet. "Leave" is two presses with the truth between them, and no page needs
a way back.

| | |
|---|---|
| **Nobody yet.** One sentence and one thing to do. No account, no name, no settings. | <img src="drawings/nobody-yet.png" width="260"> |
| **Inviting.** The code is the link, so the other person's own camera opens it. What is secret stands after `#`, which a browser never sends to a server. | <img src="drawings/inviting.png" width="260"> |
| **Inviting someone who is elsewhere.** They get the link, and then the two are on the phone. The other phone shows numbers. The person who invited types what they hear, and the talk opens at the last digit. | <img src="drawings/inviting-far.png" width="260"> |
| **The numbers are wrong.** The one line says what to do first, and what it means when that does not help. | <img src="drawings/wrong-numbers.png" width="260"> |
| **Answering.** The person who was invited shows a code back. The reason is told as something that a person can picture. | <img src="drawings/answering.png" width="260"> |
| **Answering from elsewhere.** They read the numbers aloud. | <img src="drawings/by-voice.png" width="260"> |
| **Numbers were typed.** By the other person, or by someone who changed the invite. The page cannot know, so it asks what only the other person's voice can tell. | <img src="drawings/asked.png" width="260"> |
| **The camera has read the answer.** The link of an answer can also come in a message from a stranger, so the page asks the one thing that it cannot know. | <img src="drawings/pointed.png" width="260"> |
| **Another phone has opened the invite.** The other person's new phone, or a stranger. "What now?" opens the fold for leaving. | <img src="drawings/another-phone.png" width="260"> |
| **Leaving.** What goes, and what the other person keeps. | <img src="drawings/leaving.png" width="260"> |
| **The invite was already used.** | <img src="drawings/invite-used.png" width="260"> |
| **An invite, when there is a talk already.** | <img src="drawings/busy.png" width="260"> |
| **Something could not be opened**. | <img src="drawings/not-opened.png" width="260"> |
| **The relay is not reached**. | <img src="drawings/relay-away.png" width="260"> |
| **An answer opened on another phone.** | <img src="drawings/not-mine.png" width="260"> |

What changed between the first drawing and these: the Send button was unavailable while the box was empty, and it said
why. It then changed its size and its line at the first letter, so the box moved under the finger. For a time the button was
always the same. The library's box now says its name inside while it is empty, so "Send" waits in grey without words, and
nothing moves at the first letter.

### The states of sending a message

| State | What the person sees |
|---|---|
| Before | The box, and "Send" in grey until there is something to send. |
| Just tapped | The message stands in the talk, the box is empty with the caret in it, and the talk shows its end. |
| On its way | The message stands as it did, with nothing under it. "Send" takes the next one at once, and it leaves when the relay has answered for this one. |
| Kept here, with no network | The same, and one line at the foot: "No connection. What you write is kept here and goes when it is back." |
| Not kept here, because the phone has no room | The same, and "This phone could not keep that. Free some space, or it is gone when you close this page." The page asks again by itself, and the line goes when all that waits is kept. |
| Not kept here, because the browser stopped keeping things after the talk began | The same, and "This browser does not keep what you do here. What is new here is gone when you close this page." The page asks again by itself, and the line goes when all that waits is kept. |
| The device's own answer does not read | The library's words: "This device kept something that this page cannot read, so it may be missing here." The library's script writes no such answer, so no picture shows this. |
| Not kept here, and no network | Both lines, and the second says "No connection. What you wrote goes when it is back. Keep this page open until then." |
| Refused by the relay | Each message keeps the mark it has. At the foot of the talk: "Not sent.", with "Try now". What the other person writes still comes in. The line goes at the press, and comes back if the relay refuses again. A new letter is sent at once, and the line stands until the relay takes one. When the connection is lost too, the line says that in its place. The page also tries again by itself, and the line goes when the relay takes a letter. |
| Refused by this phone | When the device has no usable time, the words stay in the box: "Not sent: the clock of this device is not set. Set it, then send again." |
| Done | "Arrived" under the last message that got there with all that was written before it. No later one says "Arrived" while an earlier one has not. |
| Undone | Not offered. The other person keeps what arrived, and a button must not say otherwise. |

### The states of receiving one

| State | What the person sees |
|---|---|
| Reading the end of the talk | The new message stands under the last one, and the talk follows. |
| Reading further up | Nothing moves. The library's line at the foot: "1 new", with "Show", which goes to it. |
| It belongs between two messages that they see | Nothing moves. The same line, and "Show" puts it in its place. |
| It comes with the word that a message of theirs arrived | Both are shown at once. A talk longer than the window holds the reader's place; a shorter one stands over the box, so a late message moves what is above it. The simulator's law does not allow this: entry 74 of [what was missing](what-was-missing.md). |
| It belongs above what they see | Nothing moves. The same line. |

The library decides what may move, and tells of what is not in view. The program hears every letter at once, so the
exchange goes on while a person reads, and only the picture waits. Coming to the message answers the line, and so does
"Show".

Only the messages wait. The lines at the foot are always of now.

Writing also shows what waits, so nobody answers without having seen what the other wrote, and the talk then shows its
end. The library does both.

### Two simplicities

*Behavior.* The person learns two lines. There is one way to send. An error speaks only when the person
can do something. *Code.* The talk is read again as a whole after each change, which is
simple and costs time in a long talk. Part 2 keeps a talk over a reload, so it measures this and does better: see
"Time" there. *Where both differ:* a message that waits costs the person one line and one press, and the code nothing
since Prosopon `7762b0a`. Without it, a message would push away the line that they are reading.

## Part 2: who is who

### What it means

```text
Seat     = what one program holds of its own authority: its secret, the talk's nonce, and whom it writes with
whom     = Awaited                  I invited, and nobody was taken
         | Took(root, how)          I invited, and took them: by sight or by voice
         | Inviter(root)            the invite named them, and I do not know yet that they are who invited me
         | TakenBy(root)            the invite named them, and they took me
Invite   = (nonce, root of the inviter)        the link that the inviting phone shows
Answer   = (nonce, root of the answerer, shown)  the link that the other phone shows back
shown    = a value that only the code of the answer holds, and no letter
sight    = hash of shown and the root of who took     only who read the code can make it, and for one root alone
taken    = the greatest of what the inviter's root has signed:  nobody < another < me by voice < me by sight
numbers  = 16 digits of the hash of the talk's nonce and both roots, in the order inviter, answerer
device   = a set of things: the state of the seat, how far each talk has read its mailbox, and what the shelf keeps
```

- **A seat is authority, and it is not in the talk.** It holds the only two facts that decide whose word is read: my
  secret and their root. No letter can write it. Only a link that a person opened, or numbers that a person typed, can
  take a root, and a root that was taken is never replaced.
- **An answer needs no message of its own.** The program that answers registers its key in the talk, as every writer
  does, and tells its letter. The program that invited reads the roots that offer themselves out of that letter. Each is a claim, and
  changes nobody's seat.
- **Being taken is a word that the inviter signs.** It names the root that they took, and how they knew it. "I was taken"
  and "this invite was already used" both follow from that one object, so whoever else registers decides nothing. The
  object is made from the seat, and the same seat makes the same object, so nothing about it is stored beside the seat.
  The law: whoever else registers, and in any order of the letters, the one who was taken reads that they were, and every
  other reads that another was. Until the word arrives, each reads "nobody yet".
- **A camera proves itself.** The code on the answering phone holds a value that no letter holds. The inviter's word
  carries a hash of that value and the inviter's own root. So the program of the person who answered knows that whoever
  took them read their screen, and the talk opens with no press. Someone who changed the invite cannot make this word,
  and cannot use the true inviter's, because it holds for one root.
- **Numbers prove nothing to the person who reads them aloud.** Someone who changed the invite can type them too. So the
  page asks whether the talk has opened on the other person's phone, which only that person's voice can say.
- **Another phone** is a key that registers itself in the talk and belongs to neither of the two. The person who invited
  is told, because it can read the talk.
- **What the device keeps is a join too.** It is a set of things that grows until the person leaves, but that a new state
  of the seat takes the place of the old one. The library keeps it, with the talk's objects in one write (`Alongside`). The
  chat adds two kinds (`crates/lalia/src/device.rs`): the state of the seat, and the last letter that each talk has read.
  The greatest state of the seat holds, and the greatest letter. So the relay gives a later letter a greater name.

### The reviewer's questions

**What stops a careless press of "They are the same"?** There is no such press. The inviting person types what they
hear, and their own page never shows the numbers, so nobody can agree to numbers that they did not hear. One comparison
serves both people: the numbers are made from both roots, so a third party in between makes them differ, and the talk
opens for neither: the inviter's page says that the numbers are wrong, and the other page asks before it opens. A person
who presses "Yes, it has opened" without having called is not protected, and the page says to call first. Someone in
between must find a key that gives the same 16 digits, about 2^53 keys. That search can start when they see the invite,
and it ends at the call.

**What does the person who invites see when the two are on the phone?** The fold "They are somewhere else" on the
inviting page: the link to copy, and the field for the numbers. It is there from the start, so nobody has to wait for a
page to change. When no answer has arrived yet, the field says so, and the talk opens when it does.

**"Is it still them?" What does comparing do?** Nothing now, and the page is gone. A root is a phone. A new phone, theirs
or a stranger's, needs a new invite, which is a new talk. The line says that another phone has the invite and can read
the talk, and leaving says that the old talk goes. We weighed keeping the old talk under a second root: the new key
would register the old one and revoke it from that point on, as the note describes. It keeps the history, and it asks
the person to answer "is it still them?" for a key, which is the question that a thief also wants answered with yes. It
can be added later without a change to what is stored.

**What is kept on the device?** Only what parsed as an object. A text that is no object is dropped by the shelf, before
anything is stored. An object whose parents are missing is kept, because the exchange completes it. The other person can
still fill the device with true objects. The limit on the size of a letter is part of the envelope.

**Two tabs of one person.** Each tab is a program on the same device. What one keeps is told to
the other (`Sub::Device`), and it is joined as a letter's prints are. When both write at once, both messages are in the
set and both tabs show both. When one tab takes an answer, the other hears of a greater seat and starts again from the
device. When one leaves, the library starts every tab again. The camera needs this: it opens the answer in a new tab, and the old one follows.

**Time.** One more message in a talk of 1,000, in Chromium, from the press to the next picture (the middle of five), and
one letter typed in the box. "A slow phone" is the same machine with the browser's processor slowed four times.

| | One more message | On a slow phone | One letter | On a slow phone | Opening the talk, slow phone |
|---|---|---|---|---|---|
| Before these changes | 111 ms | 509 ms | 18 ms | 91 ms | 1.9 s |
| Now | 40 ms | 178 ms | 2 ms | 10 ms | 2.0 s |

Half a second is felt, so three things changed here. The module is built for speed and not for size (1,013 KB, where
it was 739 KB, before the server's compression). The list of messages was one `lazy` part of the page, so a letter
typed does not draw it again. And a message that I wrote was added to the reading by hand. The library's `Proof::grow`
then proved the new objects alone, for my message and for a letter, so that shortcut went. Since the library keeps
the talk in the browser's database, opening this talk takes 0.6 s where it took 0.4 s on the same machine, and 1.7 s
where it took 1.3 s on a slow phone. Writing takes as long as before. Without the shortcut writing one more message
took 165 ms on a slow phone, where it took 135 ms, and otherwise about 35 ms, as before. Since a press carries its
time, no timer stands between the press and the message: 125 ms on a slow phone, where the page before took 148 ms in
the same runs. Since the browser writes the times, opening takes 1.9 s on a slow phone, where it took 1.6 s in the
same runs (entry 49). The library then made each row a lazy part and kept its two formatters of times (entries 31 and
49). Opening takes 1.56 s on a slow phone, where it took 1.79 s in the same runs. One more message takes 112 ms there,
as before (110 ms): the drawing was no longer what it waits for. Nearly all of the program's step is the talk's own,
which seals and proves the message.

### The types

- `Seat { key, shared, whom: Whom }`, with one JSON form that the device keeps. It has no `Debug`, so no log or error
  can print the secret.
- `Link::Invite | Link::Answer`, read once from the text after `#`. A text that is neither is `Link::Broken`, and the
  page says that a part of the link is missing. The page takes the text out of the address at once, so it does not stay
  in the history.
- `Numbers`: 16 digits. Typed text is read as `Numbers` only when it has 16 digits, whatever stands between them.
- `Stage`: the page that stands. It is made from what the device holds and the link in one function, so there is one way
  into each page, and starting again from the device gives the same page.

### Five questions for each concept

**`Seat`.** *Meaning:* one program's authority in one talk. *Already there:* no. It must not be read from the talk,
because the other person writes there. *Law:* no letter changes it except `Inviter(r)` to `TakenBy(r)`, with the same
`r`, and only when `r` signed that it saw this phone.
*By construction:* the root stands inside the case, so a talk without a root cannot be written. *What goes:* the flags of
part 1, in which the page handed each program a key of the other.

**`Taken`.** *Meaning:* the greatest of what one root has said about whom it took. *Already there:* no. "They hold my
registration" looked like it, and it is not: once the inviter is in the talk, they hold every stranger's too. *Law:* a
maximum over a set, so order and repetition do not matter. *By construction:* it is read from the objects that the
inviter's root proves, so nobody else can add to it. *What goes:* `is_taken`, which read it from the reports, and `Late`
by any third key.

**`Numbers`.** *Meaning:* a function of the nonce and the two roots. *Already there:* yes, so it is computed and never
stored or sent. *Law:* both phones show the same numbers exactly when they hold the same two roots. *By construction:*
the inviting page has no way to draw them. *What goes:* two buttons and a page.

**The device's store.** *Meaning:* a set of things that grows, where the seat is the greatest of its states. *Already there:* it is the talk's own
set. *Law:* storing in any order, twice, or from two tabs gives the same seat and the same talk. *By construction:* a thing's name is
its hash. *What goes:* saving and loading a talk as one document, which two tabs would overwrite.

### What the person sees of each act

| Act | Just tapped | On its way | Refused | Done | Undone |
|---|---|---|---|---|---|
| Invite someone | The code stands there. It needs no network. | Nothing to wait for. | Cannot be. | The code. | "Stop inviting". |
| Copy the link | "Copied" | - | The library's own words, when the browser forbids it. | "Copied" | - |
| Type the numbers | The digits. | "Nothing has arrived from their phone yet. Leave this open." | "These are not the numbers of the phone that answered. …" | The talk opens. | "Leave this talk". |
| Say that it opened on their phone | The talk stands there. | - | "No, the numbers are wrong" opens the way to stop. | The talk. | "Leave this talk". |
| Open the talk after the camera | The talk stands there. | - | "This code is for the phone that sent the invite." | The talk. | "Leave this talk". |
| Leave | "Removing this talk from this phone…" | The page starts again. | "Not removed: this phone did not let go of it. It is all still here.", on the page that was left. | The first page. | Not offered: the words before the button say so. |
| Any of them, when the device has no room | The act is done for now. | - | "This phone could not keep that. Free some space, or it is gone when you close this page." | - | - |
| Any of them, when the browser keeps nothing | The act is done for now. | - | "This browser does not keep what you do here. What is new here is gone when you close this page." | - | - |

### Two simplicities

*Behavior.* One rule for messages out of view, where there were two. One way to compare, with no decision to make. The
person learns no word for a key. Two things got longer: an answer that the camera read asks the person who invited for
one press, and a comparison by voice asks the other person for one. *Code.* The
page around the two phones no longer mints keys. One function opens every page.

### Where part 2 departs from the note

- The invite does not carry the three first prints. The nonce makes the genesis, and the inviter's own letter brings the
  rest, so the picture is half as large. The secret that seals the letters joins it in part 3, with the envelope that
  uses it.
- A message rested on what its writer held (`deps`), so that a report named one or two messages. Since the library's
  shelf writes it, each message stands alone again, and a snapshot of the shelf keeps the report short.
- A new phone is a new talk, and not a second root.
- When a report names something that is not held here, what to send is not decided by all that was ever reported. It is
  decided by what the other person's signed events rest on. The test of the law above found the reason: a stranger with
  the invite can report too, and could so keep the inviter's word from the one who was taken. Part 3 replaced this: a
  report is signed, and only the other person's counts.

### What was built otherwise than drawn

- "Answering" got the fold "Stop", so a person who opened a wrong invite is not held on that page.
- After wrong numbers the page scrolls until the words about them and "Stop inviting" are both in view. The first picture
  of the built page cut the words off at the window's edge.
- The camera of a phone is a button beside the network's switch, over each of the two phones. It opens the link that the
  other phone's code holds. A real camera reads the same picture: the codes in the scene's pictures were read by a
  separate decoder.

## A run

A **run** is one life of one store: from where it starts until it ends or is lost. What a run once said that it holds stays
true of it, so its reports join in any order, also a late one. A page draws 32 random bytes at each load (`seed.drawn()`
in `web/page/main.ts`), does not keep them, and gives them in the flags as `run`. A name that two lives share would make
them one, and what the first one lost would not be sent again.

A page can begin two talks in one load: the talk of a seat that took nobody, and the talk that begins when somebody is
taken. The second starts with what the device brings, which can be less than the first one held. So each is a run of its
own, made from the load's name and the reader's key (`talk::begin`). Without that, a phone of neither person was not heard
of again after somebody was taken on a device that kept nothing (`tests/meeting.rs`).

The generated schedules have the refusals of a device too, and the laws say what holds then:

- No device has a talk with no seat. A device has the seat that its page stands on, or a later one, unless a write is on
  its way to it or the page says that it is not kept.
- The network comes back and the devices keep again before the steps of a meeting are done again. A device that refuses
  to the end keeps no new seat, and a page that reloads on it is where the device was.
- Where both pages stay open, every write is read. After a page went, every write is read where every device keeps and no
  page went while its device wrote. A page that reloads on a device that refused loses what nobody else holds.
- At most 8 letters repair a bad time.
- What a page had read of the other person, it reads when it opens again and the other person never comes back. So no
  device keeps a place past a letter that it lacks. The laws above cannot see that: with both back, the other program
  sends again what a page lacks.

These laws have one page of each person in a talk. With two tabs of one person and a device that refuses, a message can
stay in one tab: the device did not keep it, the other person's page is closed, and no path leads from one tab to the
other (Prosopon's `docs/crossed-letters.md`, section 6).

## Part 3: the relay and the envelope

### What it means

```text
shared      = 32 random bytes that the invite carries
talk's nonce, two mailbox names, two keys = functions of shared
letter      = (what I hold, at which letter of which run, which of yours I heard, prints you may lack, my signature)
letters     : a list of letters means the union of their prints, and of the reports that the other person signed, by run
sealed      = nonce, AES-256-GCM(key of the direction, padded letter)
relay       = a list of (mailbox, sealed bytes), from which it may drop anything at any time
position    = how far this device has kept a mailbox
```

- **The relay is a list that forgets.** It appends to a mailbox and reads a mailbox after a position. The exchange
  repairs a loss, so no answer of the relay is a promise, and no program ever asks it to keep something.
- **One secret.** The invite carries `shared` in the place of the talk's nonce. The nonce, the names of the two
  mailboxes and the two keys are derived from it, so nothing new is compared, stored twice, or able to disagree.
- **Hearing is a join, so hearing many letters is hearing one.** A phone that opens after a hundred messages joins all
  their prints, reads the talk once, and answers once.
- **A position is kept beside what the letters brought.** "The talk is shared parts of the library" says
  what follows from that.
- **A report is the word of a root.** See the first question.

### The reviewer's questions

**1. Reports.** The envelope stops everyone who never saw the invite, and the relay is one of them: they cannot write a
letter that opens. It does not stop anyone who saw the invite, because they can derive both keys. So a letter also
carries its writer's signature on what it says that it holds, and only the other person's report counts for "arrived" and
for what they are known to hold. A signature is made and checked once for each letter. "Arrived" is then true: the other
person's own key has said it. A stranger's letter is still answered, from its own report, because that is how a second
phone learns that the invite was used. The README's sentence about "arrived" goes, and so does the set of signed events
from which part 2 guessed what the other person holds.

**2. Who can read.** Whoever photographed the invite can read every letter that they can fetch or that somebody recorded,
of the past and of the future. They cannot write in the name of either person. Something could take this away after the
first meeting: each phone makes a second key pair, signs its public half with its root, and the two derive a new secret
that no photograph shows. It would protect what is written after the meeting from a person who only reads. It needs a second
key on each device, a moment at which both sides change the mailbox, and an answer to a letter that crosses that moment.
We do not build it here. The envelope is one function from a secret to two keys, so a later version changes the
secret and not the objects. The README keeps its sentence.

**3. The answer's code.** The value in it is made on the answering phone and is put in the link and nowhere else. A letter
has three fields, and none can hold it. The inviter's signed word holds a hash of it with the inviter's root. The relay
answers with a status and a fixed word, and never with what was sent. It logs one line, its own address, when it starts.
A test reads every letter of a first meeting and looks for the value, and another reads all that the relay writes out.

**4. What the person sees.**

| What happens | What the person sees |
|---|---|
| The relay is full | Nothing. It drops its oldest letters. When a phone connects again, it tells what it holds, and what is missing is sent again. |
| The relay lost everything | Nothing, or "No connection" while it is away. Both phones report again when it is back. |
| A letter is too large | Nothing. A letter carries as many prints as fit, parents first, and the next one carries the rest. |
| One message is too large | "This is too long for one message. Send it in parts." The words stay in the box. |

**5. Addresses.** The relay listens on `127.0.0.1`. It has no option for another host, and it takes a port alone.

### The relay

One file, `relay/relay.mjs`, with Node and nothing else.

- `POST /<mailbox>` appends the body. A mailbox is 32 hexadecimal digits. Over 256 KiB is refused (413).
- `GET /<mailbox>?after=<position>` is a stream of events: what is there after the position, then each letter as it comes.
  A position names the run of the relay that gave it. After a restart an old one means the beginning.
- It keeps letters in memory, for 14 days, and at most 64 MiB of them in all. The oldest go first.

*Why not the framework's file server?* `serve.mjs` serves the page here too, and it already holds one small mailbox of its
own, the place of a deck. It exports nothing and takes no route from outside, so the relay is a second process beside it.
The page names the relay's address in one place, `index.html`.

### The envelope

`web/page/envelope.ts`, over WebCrypto: HKDF-SHA-256 from `shared` gives, for each direction, the mailbox's name and an
AES-256-GCM key. Each letter has a fresh random nonce of 12 bytes. Its length is written before it, and zeros fill it up to
1 KiB, 2 KiB, 4 KiB and so on, so the relay sees one of nine sizes. What is too large is dropped before it is opened, what
does not open is dropped before it is parsed, and what opens and is no letter changes nothing.

### Five questions for each concept

**`Shared`.** *Meaning:* the one value that both people have and the relay has not. *Already there:* the talk's nonce was
such a value, and it is now derived from this one. *Law:* two programs with one `Shared` have one genesis, the same two
mailboxes and the same two keys. *By construction:* a talk whose nonce and secret do not belong together cannot be written.
*What goes:* the nonce in the seat, in the invite and in what a device starts from.

**The signed report.** *Meaning:* "I, this root, hold all of this." *Already there:* the letter said it, without saying who.
*Law:* no letter that the other person did not sign changes a mark. *By construction:* only a report that verifies reaches
the two sets of part 1. *What goes:* the guess from signed events, and a limit in the README.

**A position.** *Meaning:* a place in one run of the relay's list. *Already there:* the browser's event stream has it, as
the id of an event. *Law:* reading again from any earlier position gives the same talk. *What goes:* nothing. Without it each opening would read 14 days again.

### What the person sees

| State | What the person sees |
|---|---|
| Sending, with a relay | As in part 1. A letter leaves and nothing says so. "Arrived" comes when the other phone has told that it holds the message. |
| The relay is not reached | One line at the foot: "No connection. What you write is kept here and goes when it is back.", with "Try now". |
| The relay is not reached during the first meeting | "No connection. The talk opens when it is back.", with "Try now". |
| "Try now", just tapped | The line says "Trying…" at once. |
| Done | The line goes. |
| Not done | The first line again. |
| Something did not open | "Something arrived that could not be opened, so it was left out. If you miss a message, ask for it.", with "All right". |
| "All right" | The line goes, and that letter is not read again. |
| The message is too long | "This is too long for one message. Send it in parts." The words are in the box. |
| Opening after a long time | The talk with everything that arrived, at its end. |

The first drawing had a second state, "Nothing could be sent or fetched since 19:05", for a relay that is away for a
while. It is the same fact with the same thing to do, so one line serves both.

`/` is one phone now. Two browser windows are two people when the browser keeps them apart, so the second one is a private
window.

### Two simplicities

*Behavior.* The person learns one button. Nothing is said of a relay, of a full one, or of a lost one. *Code.* The cable
goes: both ways to run the page use the relay. A list of letters is heard where one was, and that costs no code and makes
the opening of a phone that was away one reading in place of many.

### The order of the work

1. `Shared` in the place of the nonce, and the signed report.
2. Many letters heard as one, letters that fit, and a message that is too long.
3. The relay with its test. 4. The envelope with its test. 5. The page over both, and the cable goes.
6. The scenes: two browsers over the relay, one of them offline, and the relay emptied in the middle.

### Where the code departs from this note

- The page with two phones side by side is gone. This note kept it first. Two windows are two people now, and the scenes
  play two browsers, so nothing used it, and it needed its own switches for the network.
- A position is the name of a letter, not a place in one run of the relay. When the relay does not hold that letter, it
  dropped it, so everything that is left came later, and the stream starts with that. No run has to be named.
- The pages of the first meeting say that there is no connection. This note had it for the talk alone. The pictures showed
  a code on a phone that could never hear an answer, without a word about it.
- A browser that goes offline does not end a stream that is open, so the page ends it.
- "Trying…" stands as high as the line that it replaces. In the first picture the foot of the page moved under the finger.
- The words "logs one line" hold for the relay by itself. `nix run .` shows the page's address alone, because it is the one
  to open.

### The exchange is the library's

Since the Prodrome `861b2f4` the exchange of this chat is `prodrome::exchange`. The shelf held one `Peer`, for the other
person, and since Prosopon `480969de` one for each program that it speaks to, with an account for each run of it. What
went: the rule for what the other lacks, the two reports, the signed form of a report, its JSON form, and the check that a
text is in its one form.

**When a program sends.** This program never says when. The library has a letter for each holder of the talk, made
of what that holder is not known to have, and its line posts one letter at a time:

- When the line opens, the letter **begins**: it tells all that is held here, and is always answered. So what was lost goes
  again when either of the two connects.
- After that a letter brings only what is new. A letter that the relay took and lost waits until a line opens.
- A line that is not reached opens again after about 5 seconds, or when the browser is online, or when the person presses
  "Try now". A line that refused a letter stays open, and the letter goes again at the same times.
- A request that nobody answers is given up after 5 seconds, and later for a large letter (`web/page/mail.ts`).
- The relay refuses a letter and not one message, so "Not sent." is said once, at the foot, while a message of mine waits.

**Who else writes.** A report is signed for one reader. One that is for me and not from the person I took is answered as
any program is, and what was heard of it is forgotten when the line opens again. Nothing of it is kept on the device. That
is how another phone learns that the invite was used. A report
for somebody else says nothing to me, and the prints beside it still join.

**Who invites has no reader yet.** Their first letter carries a report for their own key, and the other program takes its
prints alone (entry 46). A key serves one talk, so a report needs no name of the talk.

### The talk is shared parts of the library

Since prosopon#197 the talk is a `Live<Talk>` of the library (`viewtree::live`) whose store is the signed shelf. It keeps
what the device lacks, sends what the other program lacks, and says of each write who has it, and of each holder where it is.
This program is a sum of pages, and a `Room` holds the `Live` in each page that has a seat.

- **Where the relay and the device are is read from the `Live`.** `Live::other` says whether the relay is reached and whether
  it refused, and `Live::device` why the device took nothing. A try that the library makes by itself changes neither, and a
  press on "Try now" reads as `Trying`. The seat goes in one write with the talk, so this program keeps nothing beside
  them. A full phone refuses a write whole, the seat, the talk and the place together. When somebody is taken, the next
  talk is on the same phone, and a full one says so once.
- **A source is named by its talk** (`MailId`): the talk's name, and for whom its letters are. When somebody is taken, a new
  talk begins with the same name on the same device, and an answer to the talk before is heard by nobody.
- **Each page that has a seat holds one.** While nobody is taken it holds the keys that register, and the person's letters
  are for their own key. When somebody is taken, a new talk begins from the new seat, and fetches from the other program
  what it lacks.
- **This program keeps two things itself:** the seat, and the place in the mailbox. Neither is an object of the talk, and
  the device keeps them in one write with the objects (`Held` in `crates/lalia/src/device.rs`). So no device has a talk with
  no seat, or a place past a letter that it lacks. The place is a fact about one talk: a new talk has none, and reads its
  mailbox from the start. When another page of the person keeps a later seat, this page starts again from it.
- **A talk that an older build kept opens with its seat and its messages.** Its place in the mailbox had no name of a talk,
  so it is not read, and the mailbox is read again from the start. A notice that something could not be opened can then
  come once more.
- **Time.** At Prosopon `a794a69`, in a talk of 1,000 messages a typed character takes 3 ms, my own message 15 ms, a letter that brings one 24 ms,
  and each answer of the device or the relay about 17 ms (native, release build, middle of nine, the slower of two runs).
  The build before took 2, 9, 17 and 5 ms (entry 69). The table in part 2 is of an older program.

### What stays open

- Whoever has the invite can write objects without end. They count as part of what each phone holds, so a report can grow
  until no letter carries it, and the talk stops. The README says so. A limit would have to say whose objects a program
  may forget, and the exchange has no word for that.
- A reader of a mailbox who has its name can add to it. Such a letter does not open, and the page says so once for all that
  came together. The relay alone knows the name of a mailbox besides those who have the invite.

## The order of the work

1. **The talk between two programs in one browser.** The schema, writing, the exchange, one reading for each person, the
   page, and two views side by side over a cable that is a function call. A cable that loses, repeats, reorders and cuts
   is the test of the law. A reload starts a new talk, because the keys and the store on the device come with part 2.
2. **Who is who.** Keys, the invite, the answer, the numbers to read aloud, the store on the device, and leaving.
3. **The relay and the envelope.** `nix run .` serves both, and two browser windows are two people.
4. **`what-was-missing.md`, finished**, in the order of cost.

## Where this departs from the note

- A message is named by its writer's key and its instant, and not by a random name. One key writes one message at one
  instant (the program moves a second one on by a millisecond), so the name is as unique, and the program stays a
  function of what it is told. An onlooker of the objects learns nothing more: both facts stand in the object already.
- A letter has no `unsendable` list, for the reason above.
- The Prodrome that this Prosopon pins does not yet take a stranger's texts without names (stage 1 of the note).
  The first `Talk::hear` computed each name from its text. The shelf does that now.
