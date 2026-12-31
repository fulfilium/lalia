# What was missing

This is the list of places where writing this chat needed a guess, a look into a library's source, a piece written by
hand that looks general, or a way around something. It was kept from the first hour. The first revisions were
Prosopon `e96b104` and Prodrome `05eb80f`. An entry that a later revision serves says so in its first line, and what that
replaced here is gone.

The entries stand in the order of what each one cost, the dearest first. The number of an entry is its name, from the
order in which it was found, so that other lists can go on naming it. Each entry says what it cost, what was wanted,
where I looked, what I did, and the smallest change that would have served.

"I" is the program that wrote this repository, which knew neither library before.

## What cost a design, or a fault

Each of these changed what was built, or let a fault in that a test or a reader found later.

### 23. The exchange is not in the library

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270): `exchange::Peer` has `letter`, `tell`,
`hear` and `reached`, and a report is signed for its reader. What it left open is entries 46 and 47.*

- **Cost:** about 80 lines of `talk.rs`. The rule for what the other side lacks was written three times, once in each
  part.
- **Wanted:** `tell` and `hear`.
- **Looked:** the note says that the parts of it which the library must define are `hold` and `lack`.
- **Did:** wrote them over `Dag::tips` and `Dag::closure`.
- **Would serve:** a type `Exchange` over a set of prints with `tell`, `hear` and `reached`, with its laws. It names
  nothing of a chat.

### 1. A write of a shelf cannot be signed

*Served by [prosopon#134](https://github.com/fulfilium/prosopon/pull/134): the shelf's `seal` writes the event and the signature on it, and the chat's
own way to write a message is gone. The shelf is `shelf::Shelf` today, and the device signs what it writes.*

- **Cost:** the first question of the work. A trial over a real `Shelf`, which was thrown away, and a design without
  it. Entries 2 to 6 are of the same trial.
- **Wanted:** to seal a message with the person's key.
- **Looked:** `crates/prosopon-store/src/shelf.rs`, `Recorded::print`.
- **Did:** wrote the objects with the Prodrome's own functions, beside no shelf.
- **Would serve:** `Recorded::print` answers the objects of a write, one or more, and the shelf is made with a signer (a
  function from a name to a signature) in place of the actor's name.

### 3. A shelf has one keeper

*Served by [prosopon#134](https://github.com/fulfilium/prosopon/pull/134): `Write::with` names each holder that has a message, the device and the other
person. The two reports that `Talk` kept are gone.*

- **Cost:** as entry 1. The two reports that `Talk` keeps are this frontier.
- **Wanted:** "kept on this device" and "held by the other person" as two answers about one message.
- **Looked:** `Shelf::join`, `Shelf::frontier`.
- **Did:** kept the other side's last report and the union of its reports in `Talk`. The Prodrome's `Peer` keeps both
  now, and a shelf held one `Peer` for the other person.
- **Would serve:** a frontier for each holder, with the holder's name given to `join`. A write then has one gap for
  each holder. The last report must be kept beside the union: the union decides the mark, the last report what to send.

### 34. The exchange with a third program that can write

*Overtaken: in part 2 a report was nobody's word, and a stranger could make a message say "arrived". Part 3 signs it.*

- **Cost:** a stall that a property test found in part 2, and a change of the letter in part 3.
- **Wanted:** two programs to reach the same set although a stranger with the invite reports too.
- **Looked:** the note's exchange. It takes the other side's report as the other side's, and a report names no writer.
- **Did:** `crates/lalia/src/letter.rs` signs what a letter says that its writer holds. A report of the other person
  decides the marks and what they lack. A report of anyone else is answered and not believed. `Key::sign` signs the
  name of an object, so the report is hashed as if it were one.
- **Would serve:** a report that its writer signs, in the library's exchange, and a way to sign bytes that are no
  object, with a word before them that no object begins with.

### 10. A reading that waits stops the program, and not only the picture

*Served by [prosopon#110](https://github.com/fulfilium/prosopon/pull/110), as far as it goes: the program hears and
answers every letter while the picture waits, and the list of late messages is gone. In use, the library's rule tells
a person less than the list did. Entries 41 to 43 say where.*

- **Cost:** a trial to see it, then a rule of our own, `Unseen` in `chat.rs`, which was designed twice.
- **Wanted:** a letter to be joined and answered while the reader reads on.
- **Looked:** `viewtree::program::Runtime::reading`. A message that would move a row in view is held before `update`, so
  its effects are held too, and so is each message after it. We ran it: one late message in a talk, and no later letter
  was read or answered until the person pressed "Show".
- **Did:** the program keeps a list of late messages, draws its own line and its own "Show", and so never moves a row in
  view.
- **Would serve:** hold back the view and not the message: `update` runs, its effects go, and the painter waits. Or a
  law in the documents that a program whose messages must be answered needs its own rule.

### 41. A message above what is in view is told by nobody

*Served by [prosopon#128](https://github.com/fulfilium/prosopon/pull/128): "1 new" counts a row above and a row below
what is in view, and "Show" goes to it. We played the case below: the talk stood still, the line came, and one press
showed the message. The page's own line, its set and its message are gone.*

- **Cost:** a line that the page had before, and that a person who comes back needs.
- **Wanted:** "1 new message is not in view" for a message that belongs further up. A person writes a screen of messages
  with no network, and the other's earlier message comes when it is back.
- **Looked:** `viewtree::still`. Rows before the first one in view may come without a word, and "N updates" counts only
  while something waits. The program does not know which rows are in view, so it cannot say it either.
- **Did:** nothing. We played it with twelve messages: the talk stands still, and nothing says that one came.
- **Would serve:** the runtime telling the program, or its own line, which new rows were drawn out of view.

### 42. What waits holds the whole page back, also the lines that are not in the list

*Served by [prosopon#140](https://github.com/fulfilium/prosopon/pull/140) and
[prosopon#146](https://github.com/fulfilium/prosopon/pull/146), whose talk shows what waits when the person writes, so
the two lines of `web/page/main.ts` are gone. Only the rows of a list wait, so what stands at the foot is always of now,
and a scene plays it.*

- **Cost:** a message that never said "arrived", found by a test, and eight lines to name what was written.
- **Wanted:** while a late message waits: "No connection." at the foot, "Another phone has opened this invite.", and my own
  message with its mark.
- **Looked:** `Runtime::weigh` and `Runtime::both`. The page is the view of one older model, so a line at the foot waits
  with the rows. A press steps both models. A message of mine names what its writer held, and the two models hold different
  things, so they write two objects. The mark is for the one that is not on the page.
- **Did:** for the message, `web/page/main.ts` names each write (`writes.wrote`) and then tells a state that holds it, which
  shows the model now. For the lines at the foot, nothing: they wait until the person presses "Show" or writes.
- **Would serve:** a part of the view that is not the list, and is always of the model now. And an effect with which the
  program says that its page is to be shown now.

### 43. News can move the rows in view all the same

*Served by [prosopon#137](https://github.com/fulfilium/prosopon/pull/137): a row that comes before the first one in view waits where the browser would not
hold the page. The other half was here: the page handed a delivery over twice, first what the letters report and then all of
it, so "arrived" was said at once and the message that came with it waited. Since
[prosopon#157](https://github.com/fulfilium/prosopon/pull/157) and
[#146](https://github.com/fulfilium/prosopon/pull/146) the page hands a delivery over once, the talk holds the reader's
place, and what is left of this is entry 54.*

- **Cost:** one expectation of the scene, and a page that moves while it is read.
- **Wanted:** nothing moves while it is read.
- **Looked:** two places. An answer to what the person wrote is shown at once with all that its message brings: the letter
  that says "arrived" also brings a late message, and my own message below it moves down by one row (68 points). And a row
  that comes before the first one in view counts as moving nothing, because the page is scrolled to make up for it. A talk
  that is shorter than the window cannot be scrolled, so there it moves too.
- **Did:** kept it. A letter could be heard as two messages, the marks and then the rest, and we did not try it.
- **Would serve:** an answer that shows what it answers, and lets the rest of its message wait. And `still` asking whether
  the page can be scrolled.

### 44. What the device keeps is taken for the person's own

*Served by [prosopon#124](https://github.com/fulfilium/prosopon/pull/124): `Effect::Keep` and `Added` say whose the
things are, and the library names what I wrote. `Outside`, the handler and the empty `Added` are gone.*

- **Cost:** two tries that a scene refused, 24 lines of `app.rs`, and 8 of `main.ts`.
- **Wanted:** to keep what the other person wrote, with nothing moving under a reader.
- **Looked:** `Input::at` of `prosopon`. `Added` reads as `ReadAt::Own`, "only this person's tabs keep things on their
  device". That is true, and this program also keeps what letters brought. A page hears of its own keeps too. So a
  late message that waited behind "1 update" came back from the device a moment later and was shown under the reader.
  The first word of a source is shown at once as well. The other way round, a message that I wrote while the page was
  behind did not show what waited.
- **Did:** `Outside` in `app.rs` reads an `Added` as my own only when a fact in it is mine. `main.ts` sends an empty
  `Added` first, and names each thing that I wrote with `writes.wrote`, which it knows by how its text begins.
- **Would serve:** `Effect::Keep` that says whose the things are, `Person` or `Outside`, as `Stored` does. `Added`
  then carries it, a keep of the person's is named to `writes` by the library, and what this page kept itself is not
  told to it again.

### 45. What is forgotten can still be there

*Served by [prosopon#124](https://github.com/fulfilium/prosopon/pull/124): `forget` commits in the task that asks. The
sentence stays for another reason: the page needs a moment to start again, 0.25 s on a slow phone from this machine
and more over a network, and the press needs an answer until then. Since
[prosopon#145](https://github.com/fulfilium/prosopon/pull/145) a refused forgetting answers, and the page says that
nothing was removed. What that answer says on a page that can keep nothing is entry 56.*

- **Cost:** one scene that failed, and a sentence on the page.
- **Wanted:** "Leave" to have happened when the page says so.
- **Looked:** `web/src/prosopon/device.ts`. `keep` commits in the task that asks for it, and `forget` does not. When
  the tab was shut in the moment after "Leave" was pressed, the talk was still on the device in 19 of 20 tries. With
  `tx.commit()` in `forget` it was there in none of 20.
- **Did:** the page says "Removing this talk from this phone…" until it starts again, and does not say that it is
  done.
- **Would serve:** `tx.commit()` in `forget`.

### 46. A report needs a reader, and who invites has none

- **Cost:** a letter with a report that nobody opens, and a paragraph that explains it.
- **Wanted:** the person who invited to tell whoever answers what they hold, before they know any key.
- **Looked:** `Letter::sign` takes the key of one reader, and `SignedReport::open` gives the report to that reader
  alone.
- **Did:** signed the first letter for its writer's own key. The other program takes the prints, and the report says
  nothing to it.
- **Would serve:** a letter with no report, for a reader who is not known yet.

### 47. The rule against endless answers also keeps back an answer that was lost

*Served by [prosopon#157](https://github.com/fulfilium/prosopon/pull/157) and the Prodrome `ccf2a55`: a letter begins or
answers, and one that begins always gets what is owed. A lost answer comes again when either program next connects or
writes. The two tests open one connection, and a scene loses one answer and opens no second stream.*

- **Cost:** one property test that failed, and one case that heals later than before.
- **Wanted:** the other person to connect again, say that they still lack my messages, and get them.
- **Looked:** `docs/design-exchange.md`, "When a program sends". An answer that is equal to the last letter waits for
  a clock. When I stayed connected and the relay dropped my letter, the report of the other is the same as before, so
  my answer is too, and it waits.
- **Did:** followed the rule. My next connection sends it, and so does anything new that I have to tell. The test has
  that connection now.
- **Since then:** the signing shelf has `due`, which gives what was held back at a tick of a clock. The chat has no clock.
- **Would serve:** a letter that says whether it answers or begins. One that begins would always get what is owed, and
  an exchange that does not end is made of answers alone.

### 2. A shelf is read by nobody in particular

*Served by [prosopon#134](https://github.com/fulfilium/prosopon/pull/134): `Shelf::by` reads what one root key proves. The two proofs that `Talk` kept are
gone.*

- **Cost:** as entry 1.
- **Wanted:** one reading for each root key.
- **Looked:** `Folded::read(replica)`.
- **Did:** read the `Dag` twice, once for each root, with `Proof::through`.
- **Would serve:** `Folded::read(replica, registrar)`, or a part that holds the root it is read under.

### 6. A shelf believes the name that arrives beside a text

*Served by [prosopon#119](https://github.com/fulfilium/prosopon/pull/119) for the names: a text is named by its bytes.
Since [prosopon#134](https://github.com/fulfilium/prosopon/pull/134) the signing
shelf drops a text that is no object alone, and the chat joins a stranger's texts with it.*

- **Cost:** as entry 1, and the one that is a fault for any keeper that is not trusted.
- **Wanted:** to give a stranger's objects to `join`.
- **Looked:** `Shelf::join`, by a run. One object with a bad name refuses the message with its good objects. An object
  with a false text under a true name is accepted, and the true text is not taken when it arrives later.
- **Did:** computed each name from its text.
- **Would serve:** `join` over texts, which computes the names.

### 4. A shelf does not say what it holds

*Served by [prosopon#119](https://github.com/fulfilium/prosopon/pull/119): a page and its server exchange the
Prodrome's letters, and a letter has the report of what its writer holds. Since
[prosopon#134](https://github.com/fulfilium/prosopon/pull/134) the signing shelf writes and answers them, and the chat's own `letter`,
`send` and `owed` are gone.*

- **Cost:** as entry 1.
- **Wanted:** the other side to compute what I lack.
- **Looked:** `Syncing::Send { objects, readings }`.
- **Did:** the message of the note, `{ hold, prints }`.
- **Would serve:** `hold` in `Send`. A keeper that needs nothing of it ignores it.

### 5. After a reload, a shelf forgets which writes are its own

*Served by [prosopon#119](https://github.com/fulfilium/prosopon/pull/119): `Recorded::event` reads the person's own
writes back from the store. In the signing shelf of
[prosopon#134](https://github.com/fulfilium/prosopon/pull/134) own writes are those that my key proves, and `unkept` is what the
device still lacks. The chat's list of news is gone.*

- **Cost:** as entry 1.
- **Wanted:** an unsent message to be sent after the page was closed and opened.
- **Looked:** `Shelf::new`, `Shelf::own`.
- **Did:** what to send is computed from the other side's report, and not from a list of own writes.
- **Would serve:** the same: own writes are those that my key proves, and the outbox is those above the report.

### 58. "Send" takes no press while a letter's post is unanswered

*Served by [prosopon#169](https://github.com/fulfilium/prosopon/pull/169): a press waits for the person's keep alone. A
scene sends a second message while the first is held.*

- **Cost:** a second message that waits in the box on a slow network. A person with one bar of signal sees "Send" spin
  and cannot send the next one. It was so before this pin too.
- **Wanted:** a message that the device keeps is done for the person, whether the relay has answered or not.
- **Looked:** `components.css` and `web/src/prosopon/host.ts`. A control whose press waits for its answer is `aria-busy`
  and takes no press. The press of "Send" leads to `Effect::Post`, so it waits for the relay.
- **Did:** nothing. The page shows what the library does.
- **Would serve:** an effect that the press does not wait for, such as a post that a program says is nobody's to await.

### 63. A page of shared state cannot stand inside another program

*Served by [prosopon#197](https://github.com/fulfilium/prosopon/pull/197): `viewtree::live::Live` is the shared parts without a page, `Subs::map` puts its sources under
the program's own slots, and `page::Input::heard`, `page::Reply::stored` and `live::Slot::hears` read the host's inputs. The
view that nothing drew, the part `now` and the second reading of each input are gone here.*

- **What is left:** about 55 lines of `app.rs` that any program with sources of its own and a `Live` has to write: the sum of
  the two slots with its `kind`, the way from a handle to one of them, and `Hosted`. **Would serve:** that sum in the library,
  `Slot<Own, Name> { Own(Own), Live(Name, live::Slot) }`, which reads an input into the program's own or into `Spoken`.
- **Cost:** 137 lines, most of what the chat still has of its own syncing.
- **Wanted:** a program whose state is a sum, with the library's page of the talk in the case that has a seat. A talk begins
  while the program runs, and a `Paged` begins with its store.
- **Looked:** `viewtree::page`. `Model::known` and `Paged::update` are public. What reads an input into its message is not
  (`Input::heard`, `Reply::stored`, `holder`), and neither is a map over `Subs`.
- **Did:** `app.rs` has a slot and a source of two cases, reads each input again, and hands the messages on. `talk.rs` has a
  view that nothing draws, because a page must have one.
- **Would serve:** a value `page::Inner<Talk>` with `start(store)`, `step(msg)` and `known()`, for a page without a view;
  `Subs::map(slot, source)`; and one function that reads an input into the inner page's message or hands it back. Its law:
  the page inside the sum does what it does alone.

### 64. A page does not say what it knows of its holders

*Served by [prosopon#197](https://github.com/fulfilium/prosopon/pull/197): `Live::device` and `Live::other` say where each
holder is, and why it took nothing. A try that the library makes by itself changes no words, and a press is `live::Msg::Try`.
`Network`, its `after` and the guess "no room" are gone here.*

- **Cost:** 91 lines that listen beside the page.
- **Wanted:** "No connection", "Not sent." and "This phone could not keep that", in the chat's words.
- **Looked:** `KnownPart::reach` is one word for all holders. `Running::unkept` is private, and has the host's words where
  `Keeping` had the kind. `Paged::view` always draws the library's own line at the foot.
- **Did:** `Network::after` and `Model::hear` read the same answers a second time, and the chat draws the page itself. A
  refusal of the device is told as "no room", because its words do not name the kind.
- **Would serve:** for each holder `Here`, `Away` or `Refused { words }`, the kind of a refused keep, and a page that may draw
  its own foot.

### 65. A page's own facts have no place beside its store

*Served by [prosopon#200](https://github.com/fulfilium/prosopon/pull/200): `Alongside` puts a page's own facts (`Facts`) beside its
store, and the device keeps both in one write, with one rule for what it refused. `Model::kept`, `Model::read`, `keep`,
`keeps`, `sits` and the asks `Seat` and `Read` are gone. The place in the mailbox names its talk.*

### 70. The simulator's device answers in the same move

*Served by [prosopon#200](https://github.com/fulfilium/prosopon/pull/200): `Parcel::Keep(who)` is a write that is on its way. A page can
close before that write arrives, and opens again as the device is then.*

### 67. What a line says first after each letter is not news

*Served by [prosopon#196](https://github.com/fulfilium/prosopon/pull/196) at `a794a69`: what a holder says after its first
answer is news, also after a letter. The chat's wrapper of 19 lines is gone.*

- **Cost:** that wrapper. Without it a message from the other person moved the page while its reader was further up, and
  nothing told of it. Two browser scenes found that.
- **Wanted:** a message that is told as "1 new".
- **Looked:** the source of a holder starts again when its letter changes, and the host took the first thing that a source says
  for the page's load.
- **Did:** said at the edge that what a line brings is news.
- **Would serve:** that a line's later words are news, also when its source has started again.

## What cost a file

A piece that names nothing of this chat, and that the next application would write again.

### 36. The envelope

- **Cost:** 63 lines and their laws. The lines are few. To be sure of them is the cost, and no specialist has read
  them.
- **Wanted:** a text sealed for one direction, with its size hidden.
- **Looked:** both libraries for `subtle`, `seal` and `encrypt`. The note describes it and nothing has it.
- **Did:** `web/page/envelope.ts`, 60 lines over WebCrypto, with its laws as a test.
- **Taken back:** I first asked for this file in a library. It belongs to the application, as the relay does.
- **Would serve:** the guide naming this file as the example, with what a copy must keep, because a mistake in it is
  silent.

### 37. A stream that an application opens itself

*Served by [prosopon#123](https://github.com/fulfilium/prosopon/pull/123): the id beside the data, `offline` as a
failure, and `look`. The relay writes the name of a letter once, as the id. What `mail.ts` still does itself is to say
when to look: a letter that reaches the relay after one that did not.*

- **Cost:** most of the 90 lines of `mail.ts`, and one failed scene that showed that an open stream does not notice a
  lost network.
- **Wanted:** the framework's reconnection for a stream that starts after a position, on another server.
- **Looked:** `web/src/prosopon/stream.ts`. It is good and reusable. It hands over the data of an event and not its
  id. It opens a stream again only when it gave that stream up. It does not notice that the browser went offline, or
  that a post to the same server failed.
- **Did:** the relay writes the position into the data too, and `web/page/mail.ts` closes and opens the stream in those
  cases.
- **Would serve:** the id beside the data, `offline` as a failure, and a function that says "look again now".

### 35. Nothing to carry sealed letters

- **Cost:** 74 lines and their test.
- **Wanted:** a mailbox that is appended to and read after a position.
- **Looked:** `web/serve.mjs`, which every built page brings. It has one such thing, the place of a deck, and takes no
  other route. The Prodrome's note about two owners describes a relay, and no code has it.
- **Did:** `relay/relay.mjs`, 74 lines, as a second process on a second port.
- **Taken back:** I first asked for this file in the Prodrome. The relay belongs to the application, and one user is
  too few to say otherwise.
- **Would serve:** the guide of the exchange naming this file as the example to start from.

### 27. Nothing keeps a program's state on the device

*Served by [prosopon#112](https://github.com/fulfilium/prosopon/pull/112): `Effect::Keep` adds, `prosopon::Device` in
the flags is what was held, and `web/page/device.ts` is gone. What it takes for granted is entry 44, and leaving is
entry 45.*

- **Cost:** 68 lines, and a door through a post to `/device`.
- **Wanted:** a talk that is there after a reload, with no server.
- **Looked:** `docs/DESIGN.md`, `prosopon-store`, `web/src/prosopon`. The store's cache is of what a server said.
- **Did:** `web/page/device.ts`, 68 lines with the second page of entry 28: one key of `localStorage` for each object,
  a post to `/device` as an effect, and the refusal when the storage is full.
- **Would serve:** a place for a set of named texts that only grows, over the browser's database, as an effect to add
  and as part of the flags.

### 28. Two pages of one person

*Served by [prosopon#112](https://github.com/fulfilium/prosopon/pull/112): `Sub::Device` tells every tab what was
added, and `Effect::Forget` starts every tab again.*

- **Cost:** a part of the same 68 lines, and one more way into the talk.
- **Wanted:** a second tab to show what the first one wrote.
- **Looked:** for a word on it in both libraries. A relay's stream would serve it, and only with a network.
- **Did:** the browser's `storage` event as a stream of the program, and `join`.
- **Would serve:** the same place as in entry 27, with a subscription to what other pages added.

### 24. A talk is read again from its texts after each change

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270) for the reading: `Proof::grow` proves the
new objects alone. In a talk of 1,000 messages a letter that brings one takes 5 ms, where it took 10.5 ms (native,
middle of nine), and the shortcut for my own message is gone. Without the shortcut my own message takes 4 ms, where it
took 2 ms. One thing is still missing: `grow` over a table of `Checks`. Two roots check each signature twice, so what
the device kept is proven as a whole with `Proof::through`. The part of the browser is entry 31. On the signing shelf the
gain was lost again (entry 51). Served by
[prosopon#171](https://github.com/fulfilium/prosopon/pull/171): its Prodrome's `Proof::grow` takes a table of `Checks`, and
the signing shelf of [prosopon#162](https://github.com/fulfilium/prosopon/pull/162) gives it one.*

- **Cost:** a measurement, and a shortcut for my own message that has to be right by argument.
- **Wanted:** to add two objects to a `Dag` that I hold, and to read what they add.
- **Looked:** `Dag`, `Proof`, `prove`.
- **Did:** used `Dag::grow` and `Dag::holds`, which are hidden from the documentation and serve the first half well. The
  proof is made again as a whole. In a talk of 1,000 messages that is about 11 ms for each of the two roots in the test
  build, and each letter pays it. For my own message I add it to the reading by hand, because I know that my signature
  on it adds nothing else.
- **Would serve:** `Dag::grow` and `Dag::holds` in the documentation, and `Proof::with(objects)`, which reads the new
  objects alone when none of them is about a key.

### 29. A picture of a code

*Served by [prosopon#123](https://github.com/fulfilium/prosopon/pull/123): `components::code`. The crate, the export
and the use of the door are gone. The scenes read the code from the picture, as a camera does.*

- **Cost:** a crate, an export and a door that was made for something else.
- **Wanted:** a link as a code that a camera reads.
- **Looked:** the catalogue, and `Attr::Src` with a `data:` address, which the painter drops.
- **Did:** the crate `qrcodegen`, an export of the module, and the host's door for foreign HTML, which was made for
  something else.
- **Would serve:** a component `Code` that takes a text and draws the picture.

### 9. A list knows no "mine and theirs"

*Served by [prosopon#139](https://github.com/fulfilium/prosopon/pull/139): `components::talk` draws the messages of two people, and `Body::Writing` the
box. The row, the box and their CSS are gone. What is left of it is entry 50, and the end of the talk is entry 13.*

- **Cost:** a row and its look by hand.
- **Wanted:** two people's messages in one list, told apart.
- **Looked:** `components::item`, `components::list`. An `Item` draws its own `li`, and the page cannot give it a
  class. `docs/components.md` plans a `conversation(items, row, composer)` with the newest row kept in view, and the
  catalogue has none.
- **Did:** drew the row by hand (`said` in `view.rs`), in the rows of `list`, with twelve lines of CSS.
- **Would serve:** `conversation`, and a side on `Item`, such as `Item::by(Me | Them)`, with its look in
  `components.css`.

### 26. A `Secret` cannot be kept

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270): `expose_seed` gives the text to keep, so no
text stands beside the secret. `Secret` is `Clone` too. The key still holds it in an `Rc`, so that the model does not
copy it.*

- **Cost:** `key.rs`, 93 lines with what a code shows.
- **Wanted:** to hold a key in a program's model, which is cloned, and to store it on the device.
- **Looked:** `prodrome::sign::Secret`. It has no `Clone`, and it does not give its text back. Both are good reasons
  for a server's key.
- **Did:** `Key`, which holds the text beside an `Rc<Secret>`, with no `Debug`.
- **Would serve:** `Secret::to_text`, with a name that says what it gives away, and `Clone`.

## What cost a round

Something was built, looked at or run, and then built again.

### 21. How to declare my own event in Rust

*Served by [prodrome#292](https://github.com/fulfilium/prodrome/pull/292): the guide has the program "An event of your
own, signed". It is newer than the Prodrome that this program pins, and nothing here had to change for it.*

- **Cost:** a search that went from the guide to the tests and then to the sources.
- **Wanted:** one event with one text, in a store that is held in memory, signed by a key and read under a root.
- **Looked:** section 5 of `guide-a-store-you-can-share-later.md` shows how to sign in Rust, for a todo in a store on
  disk. Section 4 shows a schema that is declared as text. An event as a Rust type I found only in
  `core/tests/schemas/` and `schema/headed.rs`, and the objects without a store in `change.rs` and `event.rs`.
- **Did:** wrote the `Body` of the event (30 lines for one event with one field), and made the objects with
  `mk_change`, `seal_hash` and `canonical_envelope`.
- **Would serve:** one more example in the guide: declare an event as a Rust type, write it, sign it, and read it
  under one root, with nothing on disk.

### 11. A keyed part below a list makes each new row wait

*Served by [prosopon#114](https://github.com/fulfilium/prosopon/pull/114): only the items of a list are rows. The box
and the button stand in `components::row`, and the comment is gone.*

- **Cost:** a new message that did not appear, and a run to find out why.
- **Wanted:** a list that grows at its end, above a box to write in.
- **Looked:** `viewtree::still`. Every keyed node is a row, and the parts of `components::row` and `column` are keyed. A
  new row between the last message and the box is then a row between two in view, and it waits. We ran it with
  `row([field, button])`: the new message waited.
- **Did:** drew the box and the button in a plain `Div` with the class of `row`, and wrote a comment that says why.
- **Would serve:** a layout's parts are not rows. Only the rows of a list are.

### 25. The parser reads an object that is not in its one form

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270): `Dag::from_texts` takes an object only in
its one form.*

- **Cost:** a loop that would not have ended: each side asking for a text under another name. It was seen before it
  was met.
- **Wanted:** to keep a stranger's text as it came, under the name of that text.
- **Looked:** `parse_envelope`, `canonical_envelope`. The parser reads other spacing and other quotes.
- **Did:** printed each parsed object again, and dropped it when the print was not the text. Otherwise my program
  would send it on under another name, and the other side would ask for the first one for ever.
- **Would serve:** one function from a stranger's text to a name and an object, which refuses a text in another form.
  Stage 1 of the note can be this function.

### 7. Which of the two ways to write a page?

*Served by [prosopon#109](https://github.com/fulfilium/prosopon/pull/109): its README and `docs/components.md` say in
the same words when to write a `Page`.*

- **Cost:** reading both ways before the first line.
- **Wanted:** to know whether to write a `Page` or a `Program`.
- **Looked:** Prosopon's `README.md` says that `Page` is an experiment and not the way to write a page.
  `docs/components.md` and the nearest example, the recipe box, use it as the way.
- **Did:** wrote a `Program`, as `prosopon-slides` does.
- **Would serve:** one sentence in both documents that says when to take which.

### 31. A long list is drawn as a whole

*Served by [prosopon#120](https://github.com/fulfilium/prosopon/pull/120): each row of `list` is a lazy part, and the
`lazy` around the whole list is gone. One more message in a talk of 1,000 costs 165 ms of script on a slow phone,
where it cost 240 ms. The picture still comes after about 125 ms, as before: 83 ms of that are the program's step, and
nearly all of it is the talk's own, which seals and proves my message.*

- **Cost:** a round of measurements. It is not solved.
- **Wanted:** a talk of 1,000 messages to take one more without a wait.
- **Looked:** `components::list`, `viewtree::lazy`, which helps while nothing in the list changes.
- **Did:** `lazy` around the whole list. One new row still draws all 1,000. A press takes 40 ms in all, and 180 ms with
  the processor slowed four times.
- **Would serve:** `list` making each row a `lazy` part by itself, and later drawing only the rows near the window.

### 32. The module is built for size only

*Served by [prosopon#109](https://github.com/fulfilium/prosopon/pull/109): `wasmOf` takes `level`, and
`docs/DESIGN.md` says what the profile gives. This page stays at `z`. One more message in a talk of 1,000 took 34 ms
at `z` and 40 ms at `3`, and 141 ms and 143 ms on a processor slowed four times (the middle of three runs), so the
level gains nothing here.*

- **Cost:** one more, in the same round.
- **Wanted:** a faster program, for a larger file.
- **Looked:** `wasmOf` in the flake. The profile is the application's, and `wasm-opt -Oz` after it is not.
- **Did:** `opt-level = 3` in this repository's profile, which took the press from 111 ms to 61 ms.
- **Would serve:** a word in `docs/DESIGN.md` that the profile may be changed and what it gives, and the level of
  `wasm-opt` as an argument.

### 13. "At the bottom" means within one screen of it

*Served by [prosopon#146](https://github.com/fulfilium/prosopon/pull/146): a page with a talk opens at its end and holds
that end for a reader who has it in view. A message that the person sends shows the end from anywhere. The chat's scroll
listener, its `Reader` and its scrolls to the end are gone.*

- **Cost:** a source of the page's own, because the one that is there would move a reader.
- **Wanted:** to follow the talk only for a reader who sees its last message.
- **Looked:** `scroll.of(box).now()`. It says `bottom` for a reader who is less than a screen above the end, and such a
  reader would be moved.
- **Did:** measured the distance in `web/page/main.ts` and told it to the program as a source of the page's own.
- **Would serve:** a source `End` in `prosopon::Sub` whose answer is whether the end is in view, or a scroll effect that
  follows the end only then.

### 39. Scenes with two people

*Served by [prosopon#109](https://github.com/fulfilium/prosopon/pull/109): `served` answers the address and a `stop`
that waits for the end. The scene starts, stops and starts the relay again with it, and its own copy is gone.*

- **Cost:** one round of the scenes that all failed for one hook.
- **Wanted:** two browsers and a second server in one scene.
- **Looked:** `web/e2e/harness.ts` and `cdp.ts`. `launch` gives a second browser, and that works well.
- **Did:** `served`, which runs a command and waits for its address, is not exported, so the scene has its own. A hook
  made inside a scene ends with that scene, which cost one round.
- **Would serve:** `served` exported, with a way to stop what it started.

### 20. The list of files for a scene outside the repository is one short

*Served by [prosopon#109](https://github.com/fulfilium/prosopon/pull/109): the harness is `web/harness/`, and
`scripts/web.sh` takes it whole and names no file of it.*

- **Cost:** the compiler's errors.
- **Wanted:** to take the harness as `docs/DESIGN.md` says: `web/e2e/` and `web/test/node.d.ts`.
- **Looked:** the compiler's error. `cdp.ts` needs `budget.ts`, and taking the whole directory takes Prosopon's own
  scenes, which need more.
- **Did:** named the four files in `scripts/web.sh`.
- **Would serve:** the harness in a directory of its own.

### 18. No scene can press inside a frame

*Overtaken: since part 3 each phone is a browser of its own, and no scene presses inside a frame.*

- **Cost:** a way of pressing of our own, for two parts of the work.
- **Wanted:** two people's pages in one window, in the browser scene.
- **Looked:** `web/e2e/cdp.ts`. `clickNode` measures an element against its own frame's corner and presses at that point
  of the window.
- **Did:** found the point in the scene and used `page.pointer`, without the check that the press landed. Letters are
  typed one `press` at a time, because `type` looks in the outer document.
- **Would serve:** `page.inFrame(selector)`, which answers the same acts for a frame.

### 19. A request for `//` ends the file server

*Served by [prosopon#109](https://github.com/fulfilium/prosopon/pull/109): the server answers 400 and goes on. I asked
it for `//?again` to see it.*

- **Cost:** a scene whose server had ended.
- **Wanted:** `serve.mjs` to serve the page.
- **Looked:** a scene that asked for `//?again` by mistake. `new URL("//?again", …)` throws outside the handler's
  `try`, and the process ends.
- **Did:** corrected the address in the scene.
- **Would serve:** the parse inside the `try`, answered with 400.

### 66. A line waits for each letter, and does not say which was refused

*Served in part by [prosopon#197](https://github.com/fulfilium/prosopon/pull/197): a refusal leaves the stream open, so a phone whose letters are refused hears the other person.
Still missing: a line that posts what is new while a letter is on its way, and a refusal that names its letter. "Not sent."
stands at the foot for that reason, and the limit of time stays in `mail.ts`, where `Carrier.post` now asks for one.*

- **Cost:** a limit of time in `mail.ts`, and "Not sent." that can no longer stand under the message that it is about.
- **Wanted:** a message that leaves while an earlier request hangs, and a refusal that names its letter.
- **Looked:** `line.ts`. It posts one letter at a time with no limit. A refusal comes without its things, and closes the stream,
  so a phone whose letters are refused hears nothing until the line opens again.
- **Did:** gives a request up after 5 seconds, and later for a large letter.
- **Would serve:** a line that posts what is new while a letter is under way, a stream that a refusal leaves open, and
  `Line::Refused { things, words }`.

### 68. A page breaks where a write has no time, and a shelf can fail to begin

*Served in part by [prosopon#197](https://github.com/fulfilium/prosopon/pull/197): `Shelf::new` takes an admitted vocabulary and cannot fail, so a talk always begins. Still
missing: a write that is refused and leaves the page as it was. `Room::say` still checks the instant, and `Stands::Broke`
stays for a talk that a write stopped.*

- **Cost:** a check of the press's instant that the library makes again, and a page for a talk that could not begin.
- **Wanted:** an instant past the calendar refused, with the words still in the box.
- **Looked:** `Running::update` ends the page for good when `seal` fails. `Shelf::new` fails where a vocabulary is refused, and
  this one cannot be.
- **Did:** `Room::say` checks first, and `Stands::Broke` shows the library's words. It cannot check the instant that the shelf
  makes a millisecond after the last message, so a message at the end of the year 9999 still ends the page at the next.
- **Would serve:** an act that is refused and leaves the page as it was, and a `Shelf::new` without a `Result` for a vocabulary
  that is always admitted.

### 69. Each answer of a holder costs a copy of the talk

*Served in part by [prosopon#196](https://github.com/fulfilium/prosopon/pull/196) at `a794a69`: the store is no longer copied.
An answer of the device takes 18 ms where it took 25 ms. The build before the page took 5 ms.*

- **Cost:** time. At 1,000 messages the shelf's copy takes 3.6 ms, its letters 1.6 ms, its own writes 1.0 ms and this
  program's reading 0.6 ms (native, release build, middle of nine). One message that comes now makes three steps: it is heard,
  the device took it, the relay took the answer. I have not measured it in a browser.
- **Wanted:** a step that costs what it changes.
- **Looked:** `Paged::update` copied the replica before each answer, so that a failed one left it as it was. Then it reads
  every part and makes every letter again.
- **Did:** the box is no part of the page, so a typed character asks the store for nothing.
- **Would serve:** letters that are made again only for the
  holder that the answer touched.

## What cost some lines

Each of these is small, and was seen at once.

### 22. A stranger's texts have no way in without names

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270): `Dag::from_texts` takes texts alone.*

- **Cost:** three lines, and a comment that promised too much.
- **Wanted:** to open a set of texts.
- **Looked:** `Dag::from_prints` takes pairs of a name and a text.
- **Did:** `Hash::of_bytes` in `Talk::hear`, the one place where a letter is joined.
- **Would serve:** the same for `Dag::from_prints`. Stage 1 of the note is merged in the Prodrome (`74031eb`), and it
  serves the constructor of a page. The crate still asks for a name beside each text.

### 12. A press has no time

*Served by [prosopon#117](https://github.com/fulfilium/prosopon/pull/117): `Go::Press` gives the message the `Moment`
at which the finger came down. The timer is gone, and so is the message that gave the words back.*

- **Cost:** a timer that is no timer, and a message to give the words back.
- **Wanted:** the instant at which "Send" was pressed.
- **Looked:** `Listener`, `Msg`, `Effect`.
- **Did:** asked for a timer of 0 ms, whose answer is the instant, with the words in the ask.
- **Would serve:** an effect `Now { ask }`, or the instant beside each event of a person.

### 38. A stream has a path and nothing else

*Served by [prosopon#123](https://github.com/fulfilium/prosopon/pull/123) for a source: `Sub::Stream` holds the
application's own type, and the text form of `Line` is gone. `Effect::Post` still takes a path, which this page does
not read. The line goes in the body beside the letter.*

- **Cost:** a secret in a text that looks like an address.
- **Wanted:** a subscription that says whose mailbox it reads, and with which secret.
- **Looked:** `prosopon::stream(ask, path)`. An effect takes a typed body, and a source takes a text.
- **Did:** the secret of the talk is a part of a path that looks like an address, and only the page reads it. Nothing
  sends it, and a host that wrote paths into a log would write the secret.
- **Would serve:** a source of the application's own type, as `Parcel` is for a post.

### 8. No main act that is destructive

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): `Tone` is a button's too. "Leave" and
"Stop" are destructive, and the acts in the lines at the foot are quiet, so "Send" is the one strong act on the page
of a talk.*

- **Cost:** pages on which a small act looks like the main one.
- **Wanted:** "Leave" to look different from "Copy the link".
- **Looked:** `components::button`, `components::action_sheet::Tone`.
- **Did:** what a person seldom wants stands in a `Disclosure`, the one quiet control, and the button is inside. On the
  page of a talk, "Show" beside a new message is then as strong as "Send".
- **Would serve:** `Tone` on `button`, as an action of a sheet has it, with one more tone that is quiet.

### 14. The line for "no connection" is not for programs

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): `components::pinned` and `line` take the
words and the acts, and the copy of both here is gone.*

- **Cost:** one line drawn by hand.
- **Wanted:** the one line that a page shows while it is offline.
- **Looked:** `viewtree::gap::kept_line`. It is private to the crate, and the runtime of a `Page` draws it.
- **Did:** drew a `Div` of the same class and foot by hand, with other words.
- **Would serve:** the line as a component that takes its words.

### 33. Two values that an event cannot name

*Served by [prodrome#270](https://github.com/fulfilium/prodrome/pull/270): `PublicKey` is a `Literal`, and
`Datetime::EPOCH` is a value. The wrapper and the `expect` are gone.*

- **Cost:** a wrapper and an `expect`.
- **Wanted:** an event that names a person's root key, at a time that nobody asks for.
- **Looked:** `PublicKey`, which is no `Literal`, and `Datetime`, whose only way in is a constructor that can refuse.
- **Did:** `Root`, a wrapper of `PublicKey` with a `Literal`, and `Datetime::new(1970, 1, 1, …)` with an `expect`.
- **Would serve:** `Literal` for `PublicKey`, as `Hash` has it, and `Datetime::EPOCH`.

### 15. A person's own local time

*Served by [prosopon#117](https://github.com/fulfilium/prosopon/pull/117): `components::instant`. The page passes no
zone. A message written in July at 05:05 in London read 04:05 in December, and reads 05:05 now. What it left open is
entry 48.*

- **Cost:** a time that is an hour off after a change of the clocks.
- **Wanted:** "Wed 23 Dec, 19:04" on the reader's clock.
- **Looked:** the catalogue, for `time`, `zone` and `date`.
- **Did:** the page passes the offset of today, and the program adds it. A message from before a change of the clocks is
  then shown an hour off.
- **Would serve:** a text node for an instant that the host prints in the browser's own zone and language.

### 30. A box for digits

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): `Keyed::Digits` sets `inputmode="numeric"`
on the box for the numbers. No real phone has opened its keyboard for it yet.*

- **Cost:** the wrong keyboard.
- **Wanted:** the phone's keyboard of digits for the numbers.
- **Looked:** `components::field::Kind`.
- **Did:** `Kind::Line`, so the person gets the keyboard of letters.
- **Would serve:** `Kind::Digits`.

### 40. A notice of two lines touches its edge

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): the notice has room above and below its two
lines.*

- **Cost:** a notice that looks tight.
- **Wanted:** "This is too long for one message. Send it in parts." at phone width.
- **Looked:** at the picture, and then at `.toast` in `components.css`. It has a least height and no room above and
  below.
- **Did:** left it.
- **Would serve:** `padding-block` on `.toast`.

### 16. `Kind::Lines` hears two keys in its type and none in truth

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): a field of `Unkeyed::Lines` answers `Typed`
alone, and the arm is gone.*

- **Cost:** an arm for a case that cannot happen.
- **Wanted:** the acts of a field of many lines.
- **Looked:** the comment on `components::field::Heard`: `Enter` and `Escape` never come from `Lines`.
- **Did:** wrote an arm for a case that cannot happen.
- **Would serve:** a function for the fields that hear only `Typed`.

### 17. A page with no surroundings has to name some

*Served by [prosopon#113](https://github.com/fulfilium/prosopon/pull/113): `Input<Never, …>` compiles, and the arm is
`match never {}`.*

- **Cost:** an arm that does nothing.
- **Wanted:** `Input<Never, …>` for a page that has no context.
- **Looked:** `prosopon::Input`. `Never` does not read as members, so it does not compile there.
- **Did:** used `prosopon::Nothing`, and an arm that does nothing.
- **Would serve:** `FromMembers` for `Never`.

### 48. A time is written in another language than the page

- **Cost:** nothing here, and a line in two languages for some readers.
- **Wanted:** a time in the language of the words around it.
- **Looked:** `web/src/prosopon/instant.ts`. It asks the browser for its own language, and the words of this page are
  English. A phone set to German shows "You · Do., 24. Dez., 04:05 · arrived".
- **Did:** kept it. The time is right, and the reader can read it. It stays so on purpose: the library writes a time
  in the reader's own language, and nobody is held up by that.
- **Would serve:** `instant` in the language that the page says it is in (`lang` of the document), with the reader's
  zone and their way of writing the hour.

### 49. Each time on the page makes a formatter of its own

*Served by [prosopon#129](https://github.com/fulfilium/prosopon/pull/129): two formatters, each made once. With it and
entry 31 the talk of 1,000 messages opens in 1.56 s on a slow phone, where it took 1.79 s in the same runs.*

- **Cost:** a third of a second. A talk of 1,000 messages opens in 1.87 s on a slow phone, where it took 1.56 s.
- **Wanted:** a list of times to open as fast as a list of texts.
- **Looked:** `web/src/prosopon/instant.ts`. `toLocaleString` with options makes a formatter for each time that it
  writes.
- **Did:** kept `instant`, because a right time is worth more. In a copy of the built page I kept one
  `Intl.DateTimeFormat` with the year and one without: 1.67 s, where the page as it is took 1.82 s in the same runs.
- **Would serve:** those two formatters in `instant.ts`.

### 50. A message has no place for "arrived"

*Served by [prosopon#146](https://github.com/fulfilium/prosopon/pull/146): `By::Me(Reached::Further("Arrived"))` stands
under the last message that got there with all before it. The chat's line and its CSS are gone. What is still missing:
the word speaks for all above it, so a message that arrived after a lost one cannot say so until the lost one has, and
the talk no longer counts the messages that have not arrived.*

- **Cost:** a line of its own under the talk, which speaks of all my messages and not of each.
- **Wanted:** "arrived" on the message that has arrived.
- **Looked:** `components::talk` ([prosopon#139](https://github.com/fulfilium/prosopon/pull/139)). A `Message` has who, when and the words. A `Mark` can say "Not
  saved yet. Still trying." or a refusal, and neither is true here.
- **Did:** a `Div` around the talk that holds the line, with four lines of CSS. The library's words for an empty talk lose
  their place in the middle by it. The line is `arrived` in `view.rs`: "Everything you wrote has arrived.", or how many have not. It says less than the old
  row, which said it for each message.
- **Would serve:** a place in `Message` for what became of it, and a talk that keeps its newest message in sight for a
  reader who sees it (entry 13).

### 51. The signing shelf reads the whole talk again for each letter

*Served in part by [prosopon#162](https://github.com/fulfilium/prosopon/pull/162): the shelf keeps its proofs and grows
them, and a letter that brings one message into a talk of 1,000 takes 7 ms where it took 39 ms (native, release build,
middle of nine). What is still missing: a reading of what a write added. The chat no longer adds its own message to
the reading by hand: `Folded::read` in `crates/lalia/src/talk.rs` reads the whole talk from the shelf. The times here are
of older pins and were not measured again.*

- **Cost:** time. In a talk of 1,000 messages a letter that brings one takes 45 ms (native, release build, one run),
  where entry 24 had brought it to 5 ms. I have not measured it in a browser or on a phone.
- **Wanted:** what entry 24 gave: only what is new is proven.
- **Looked:** `by` of the signing shelf of that pin. It makes a proof of what is held and one for each holder, at each call.
- **Did:** the chat reads again only when the shelf has something new, and it adds my own message to the reading by hand,
  which takes 9 ms in the same run in place of 49 ms.
- **Would serve:** a shelf that holds its proofs and lets `Proof::grow` add to them.

### 52. A talk asks what "Try again" does where nobody refuses

*Open again: the relay refuses a letter and not one message, so the foot of the talk says "Not sent." once, and no message
is marked. The argument is asked for all the same.*

- **Cost:** a message that is never sent, and a comment that says so.
- **Wanted:** `talk` for messages that nobody judges.
- **Looked:** the last argument of `components::talk`. It makes the program's message from the key of a refused one.
- **Did:** gave it `Msg::TryNow`.
- **Would serve:** an optic whose marks can hold no refusal, and a `talk` over it without that argument.

### 53. A page outside the library does not ask early for its typefaces

*Served by [prosopon#147](https://github.com/fulfilium/prosopon/pull/147): `pageOf` writes the `preload` links from
`tokens.css`, and the three lines are gone.*

- **Cost:** three lines in `index.html` that name the files of a look.
- **Wanted:** the first words of the page in the typefaces of the warm look.
- **Looked:** `web/run.sh`, which writes the `preload` links for the library's own pages, and `outsidePageOf` in the
  flake, which does not. The faces are `font-display: optional`, so a face that comes late is not used on that visit.
- **Did:** wrote the links by hand. Another look has other names.
- **Would serve:** the same step in `outsidePageOf`.

### 54. One letter cannot be heard as two messages

*Served by [prosopon#157](https://github.com/fulfilium/prosopon/pull/157): a delivery is heard, parsed and
answered once, and the second hand-over in `mail.ts` is gone. What is still missing is what it was for: a letter that
says that a message arrived now shows what it brings at once, also a late message that belongs further up. The library
holds the reader's place then, but in a talk shorter than the window that message moves what stands above it. That is
served by [prosopon#250](https://github.com/fulfilium/prosopon/pull/250): the marks show at once, and the messages wait
behind "1 new".*

- **Cost:** at first a delivery that was parsed twice, and sometimes one more small letter. Before prosopon#250, a late message was
  also shown with the answer and no longer waited.
- **Wanted:** the marks of a letter shown at once, and its messages waiting.
- **Looked:** `Hosted::input`, which gives one message for one input, and `Shelf::exchange`, the one way to hear a report,
  which also answers it.
- **Did:** `web/page/mail.ts` handed each delivery over twice. It hands it over once now.
- **Would serve:** an answer that shows what it answers and lets the rest of its message wait, as entry 43 asked.

### 55. A title that is a sentence has no room beside its act

*Served by [prosopon#159](https://github.com/fulfilium/prosopon/pull/159): the act goes under a title that would take
more than two lines beside it. The four titles are the questions again. The longest takes three lines at 390 points.*

- **Cost:** four titles that had to be shortened after the first pictures. "Did you just point your camera at their phone?"
  stood in six lines beside its button.
- **Wanted:** a page that asks one question, with the answer as its act.
- **Looked:** `components::page` with `Body::Acting`. At phone width the act always stands beside the title.
- **Did:** a short title, and the question as the first line under it.
- **Would serve:** an act that goes under the title when the title would wrap more than once.

### 56. A page that can keep nothing says that it cannot forget

*Served by [prosopon#169](https://github.com/fulfilium/prosopon/pull/169): `forget` of such a page starts it again and
answers `Kept`. The line of `web/page/main.ts` is gone.*

- **Cost:** one line of `web/page/main.ts`, and a case that was seen by reading `device.ts`.
- **Wanted:** "Leave" to work in a window that lets the page keep nothing.
- **Looked:** `barred` in `web/src/prosopon/device.ts`. Its `forget` answers why the page is barred, so a program that
  shows a refusal says that nothing was removed, where nothing was kept.
- **Did:** `main.ts` starts the page again in place of asking, when `held.type` is `Barred`.
- **Would serve:** `forget` of a barred device that starts the page again and answers `Kept`.

### 57. A short talk stands at the top of the page

*Served by [prosopon#175](https://github.com/fulfilium/prosopon/pull/175): on a page to write on, a talk shorter than
its page stands at the foot, over the field. The chat writes nothing for it.*

- **Cost:** the look of a new talk. "Say the first word." and the first messages stand at the top, and the box they
  are about is at the foot.
- **Wanted:** the messages over the box, however few they are.
- **Looked:** `components::talk`, `Body::Writing` and `components.css`.
- **Did:** dropped the CSS of the chat that did it, with the rest of the chat's talk, and left the library's layout.
- **Would serve:** a talk in `Body::Writing` that stands at the foot of its room while it is shorter than it.

### 59. With large text the main act's words spill out of its button

*Served by [prosopon#169](https://github.com/fulfilium/prosopon/pull/169): a button's words wrap, and the button grows
with them. We looked at both questions with the browser's text at 24 points.*

- **Cost:** a look. With the browser's text at 24 points, "Yes, open the talk" and "Yes, it has opened" are wider than
  the button that holds them, at 390 points. It was so before this pin too.
- **Wanted:** a button that grows with its words, or words that wrap inside it.
- **Looked:** at the pictures of the four questions.
- **Did:** left it.
- **Would serve:** the main act as wide as its label, also under a title.

### 60. A request that the harness refuses is not refused to a page of another origin

*Served by [prosopon#184](https://github.com/fulfilium/prosopon/pull/184): the refusal names the page's origin, so the page
reads it. The scene refuses with `refuseRequests`, and its own `fetch` is gone.*

- **Cost:** a `fetch` of our own in a scene.
- **Wanted:** a relay that says no, to a page that is served beside it.
- **Looked:** `refuseRequests` of `web/harness/cdp.ts`. Its 403 has no `access-control-allow-origin`, so the browser
  gives the page no answer at all, which is a relay that was not reached.
- **Did:** the scene puts its own `fetch` over the page's, which answers 413.
- **Would serve:** the header on the refusal.

### 61. The head of a writing page hides the top of a fold's ring

*Served by [prosopon#186](https://github.com/fulfilium/prosopon/pull/186) and
[prosopon#187](https://github.com/fulfilium/prosopon/pull/187): with the page at its top, the ring has all its sides,
and is clear of the fold's words and mark. And by [prosopon#188](https://github.com/fulfilium/prosopon/pull/188): in a
talk that is scrolled, Shift+Tab to the fold brings all of it below the head.*

- **Cost:** "Leave this talk" with the keyboard has a ring with no top.
- **Wanted:** a ring round the fold, with all its sides, that touches neither its words nor its mark.
- **Looked:** `components.css`. `.fold:focus-visible` now draws the ring just outside the button. `.writing > .shell-bar`
  is sticky, has a ground of its own and `z-index: 1`, and ends where the fold begins, so it covers what is above the
  fold.
- **Did:** nothing.
- **Would serve:** room between the head of a writing page and its body that is at least as high as the ring, so that no
  control under the head needs a rule of its own.

### 62. The ring of "Try again" covers the reason above it

*Served by [prosopon#186](https://github.com/fulfilium/prosopon/pull/186): the button stands lower, and "Not sent." is
clear of its ring.*

- **Cost:** a person who reaches "Try again" with the keyboard reads "Not sent." through a line. It was so before
  prosopon#184 too.
- **Wanted:** the reason and the button, each clear of the other.
- **Looked:** `components.css`. `.under > .button` has a margin of minus `--pull` above it, which is more than the room
  that `.under > .refused` gives, so the button's box begins over the words of the reason, and the ring a little higher.
- **Did:** nothing.
- **Would serve:** a top margin that leaves room for the ring under the reason.

### 71. The simulator does not give what a page shows while something waits

*Served by [prosopon#201](https://github.com/fulfilium/prosopon/pull/201): `Move::Look` and `Move::Apply`, `System::seen`,
`news` and `rows`, and `laws::holds_still`. The four stories are lists of moves. The fifth, of a refusal, stays on a
phone: this relay refuses only a letter too large.*

- **Cost:** four stories of what waits on a page stay on phones that the test plays itself, with the helpers for that. A
  fifth, of a refusal, stays too: it also asks for a relay that refuses, and this one refuses only a letter too large.
- **Wanted:** what stands on the page, and what is told as new, after a letter that came while the person was reading.
- **Looked:** `System` gives `model(who)`. The page's host has `look` and `news`, and the system calls neither and keeps
  the host to itself.
- **Did:** kept the stories as they were.
- **Would serve:** `System::seen(who)` and `System::news(who)`, and a move `Looks(who, rows)` that says what is in view.

### 72. A run can be drawn, and not made from another run

- **Cost:** 2 lines of `talk.rs`, and the thought that it is sound.
- **Wanted:** a second run inside one load of a page, for the talk that begins when somebody is taken, with an empty store.
- **Looked:** `prosopon_store::run::Run`. It is read from 32 bytes or from their hex, and `name` is private.
- **Did:** hashed the load's run, printed, with the reader's key, and made a `Run` of the digest.
- **Would serve:** `Run::within(self, part: &[u8]) -> Run`, with the law that two parts give two runs. Or a shelf that
  takes the place of another and names its own run.

### 73. No law of the simulator has a person who never comes back

- **Cost:** 40 lines of `tests/talk.rs`.
- **Wanted:** a schedule that finds a device which keeps its place in a mailbox past a letter that it lacks.
- **Looked:** `simulator::laws`: `converges` lets all that is on its way arrive, and `keeps` opens every page again. In
  both, every program is there to send again what a page of a new run lacks.
- **Did:** wrote the law in this program: after a schedule, one person opens again and the other stays away. It found
  such a device within 33 cases in each of 10 runs, and only after hundreds with the simulator's general schedules, so a
  story with chosen moves guards it too.
- **Would serve:** `laws::keeps_alone(world, schedule, who)`: every fact from another that `who`'s page had, it has when
  `who` alone opens again.

### 74. A delivery that answers brings its rows into view with it

*Served by [prosopon#250](https://github.com/fulfilium/prosopon/pull/250): "Arrived" shows at once on its row, and the rows that the same letter brings wait
behind "1 new". The test `a_letter_that_brings_arrived_moves_no_row_in_view` in `crates/lalia/tests/talk.rs` is the run
below, with the moves in which a device now signs.*

- **Cost:** `laws::holds_still` does not hold of the chat. A message dated before one that its reader has in view goes
  in above it, when it arrives with the word that a message of theirs arrived. Two letters that cross are enough.
- **Wanted:** the word "Arrived" at once, and the late message waiting behind "1 new".
- **Looked:** `viewtree` `Runtime::hear`. A reading that takes a key out of `Program::unanswered` is given to the older
  model and shown, with whatever rows it brings. `laws::holds_still` counts the answer to an ask, not to such a key. The
  chat keeps a message in `unanswered` until it arrived, as that method says to: without that, "Arrived" waits for a press
  whenever its message is in view.
- **Did:** nothing. In a test with `people::world::{Relay, met, names::*}` and `simulator::{System, laws}`, this fails at
  its last move:

```rust
let hi = |second| Writes(second, "Hi");
laws::holds_still(System::new(Relay::default()).run(met()), &[
    Act(Ada, hi(0)), Act(Bo, hi(35)), Arrive(Request(Ada, 0)), Arrive(Request(Bo, 0)), Act(Ada, hi(0)),
    Arrive(Frame(Ada)), Arrive(Answer(Ada, 0)), Arrive(Request(Ada, 0)), Look(Bo, 0..1), Arrive(Frame(Bo)),
    Arrive(Frame(Bo)),
]);
```

- **Would serve:** an answering reading that redraws the rows it answers and weighs the rows it brings, as any reading
  does. Its law is `holds_still` as it stands, over a program with `unanswered`.

### 75. `holds_still` can record rows that the page was not told of

*Served by [prosopon#250](https://github.com/fulfilium/prosopon/pull/250): the law records the rows that `Look` named. The test
`rows_that_a_person_was_not_told_of_are_not_held_as_in_view` in `crates/lalia/tests/talk.rs` is the run below, with the
moves in which a device now signs.*

- **Cost:** `holds_still` can fail where no page is at fault.
- **Wanted:** the law to hold a page to the rows that it was told are in view.
- **Looked:** `simulator`. `Move::Look` names the rows that the page draws before the move. A range past the last one
  names none, so rows that waited come in. `laws::holds_still` then reads the same range from the page after the move.
- **Did:** nothing. This fails at its last move, also with no `unanswered`:

```rust
let hi = |second| Writes(second, "Hi");
laws::holds_still(System::new(Relay::default()).run(met()), &[
    Act(Ada, hi(33)), Act(Bo, hi(0)), Act(Bo, hi(0)), Act(Bo, hi(0)), Arrive(Request(Bo, 0)), Arrive(Answer(Bo, 0)),
    Act(Bo, hi(0)), Arrive(Frame(Ada)), Look(Ada, 0..2), Arrive(Request(Bo, 0)), Arrive(Answer(Bo, 0)),
    Arrive(Frame(Ada)), Look(Ada, 2..4), Arrive(Request(Bo, 0)), Arrive(Frame(Ada)),
]);
```

- **Would serve:** a law that records the rows that `Look` named. Its test is the schedule above.

### 76. A device that signs sends more letters after a bad time

- **Cost:** a looser bound in `tests/talk.rs`, and more requests for each person after their line was cut.
- **Wanted:** what two people lack after a bad time in as few letters as before.
- **Looked:** `prosopon_store::shelf::Shelf`. A letter leaves once the device has kept what it holds, signed it and kept
  what it signed. The test drew at most 7 letters in about 400 cases with a key in the page, and up to 10 in about 380
  cases with a key on the device.
- **Did:** raised the bound from 8 letters to 12.
- **Would serve:** a shelf that holds a letter until what is being signed is signed, with the law that a signing device
  sends no more letters than a page with its key.

### 77. A signature that the device refuses stops the line

- **Cost:** read in the source, not seen to happen. If `signer.sign` rejects, `post` of `line.of` rejects, `posting` stays
  true, and no letter leaves for that holder until its stream opens again. The person is told nothing.
- **Wanted:** a refusal to sign to be an answer of the post, as a refusal of the carrier is.
- **Looked:** `web/src/prosopon/line.ts`, `over` and `of`, at this pin.
- **Did:** nothing.
- **Would serve:** `send` answering `Refused` with the device's words, under the law that `post` leaves `posting` false
  whatever `send` does.

### 78. The harness presses once only at a point

- **Cost:** 6 lines in `web/e2e/talk.test.ts`, for the one press that shows that the first press on a new page counts.
- **Wanted:** one raw press on the button that says some words, which fails where the page drops it.
- **Looked:** `web/harness/cdp.ts` at `30f9e285`. `click` and `clickText` press again until the page takes the press, so
  a dropped press never shows. `drag` and `pointer` press once, at a point, and the method that finds the box of an
  element is private.
- **Did:** the scene finds the button, takes the middle of its box, and calls `drag` with that one point.
- **Would serve:** `Page.pressOnce(selector, text)`, which presses once and does not wait for the page to take it.

## How long the way was

I kept no clock for each step, so this is counted from the entries and the commits. From Prosopon's `README.md` to a
page that worked took five readings: the README, `docs/DESIGN.md`, `docs/components.md`, the catalogue, and the code
of two examples, because the nearest one is written in the way that the README calls an experiment (7). There were
four wrong turns on the way: a message that waited for a press and stopped the program with it (10), a new row that
did not appear above a box (11), surroundings that had to be named (17), and a line that existed and was private (14).
From the Prodrome's `README.md` to a message that is written, signed and read under one person's key took the README,
the guide and the note about two owners, and then the sources and the tests, because none of these pages shows an
event of one's own without a disk (21). There was one wrong turn, and it was the largest of all: the trial with the
`Shelf` (1 to 6). The first page with two people on it is the fourth commit after the two that made the repository, 26
minutes after them. That is a program's time, and the number to compare is the steps. What the libraries gave held
from the first day: the set that is joined, its order, the proof of who wrote what, and the drawing of a page from a
model. What would have halved the way is one example that both READMEs name first: a page with one event of its own,
signed by a key, held in memory, read under one root, and joined with a second copy of itself, in about a hundred
lines and with no server. It would have answered 7, 21 and 22 by being read, and shown for 1 to 6 and 23 where a
peer's exchange starts, which I learned only from a trial that I threw away.