# What was missing

This is the list of places where writing this chat needed a guess, a look into a library's source, a piece written by
hand that looks general, or a way around something. It is kept from the first hour, and part 4 of the work puts it in
the order of cost. The revisions are Prosopon `e96b104` and Prodrome `05eb80f`.

Each entry says what was wanted, where I looked, what I did, and the smallest change that would have served.

## A peer as a keeper of a `Shelf`

`docs/design.md` tells what was tried. Each of these places alone stops it.

### 1. A write of a shelf cannot be signed

- **Wanted:** to seal a message with the person's key.
- **Looked:** `crates/prosopon-store/src/shelf.rs`, `Recorded::print`, `viewtree::replica::Store::object`.
- **Did:** wrote the objects with the Prodrome's own functions, beside no shelf.
- **Would serve:** `Recorded::print` answers the objects of a write, one or more, and the shelf is made with a signer (a
  function from a name to a signature) in place of the actor's name.

### 2. A shelf is read by nobody in particular

- **Wanted:** one reading for each root key.
- **Looked:** `Folded::read(replica)`.
- **Did:** read the `Dag` twice, once for each root, with `Proof::through`.
- **Would serve:** `Folded::read(replica, registrar)`, or a part that holds the root it is read under.

### 3. A shelf has one keeper

- **Wanted:** "kept on this device" and "held by the other person" as two answers about one message.
- **Looked:** `Shelf::join`, `Shelf::frontier`.
- **Did:** kept the other side's last report and the union of its reports in `Talk`.
- **Would serve:** a frontier for each holder, with the holder's name given to `join`. A write then has one gap for
  each holder. The last report must be kept beside the union: the union decides the mark, the last report what to send.

### 4. A shelf does not say what it holds

- **Wanted:** the other side to compute what I lack.
- **Looked:** `Syncing::Send { objects, readings }`.
- **Did:** the message of the note, `{ hold, prints }`.
- **Would serve:** `hold` in `Send`. A keeper that needs nothing of it ignores it.

### 5. After a reload, a shelf forgets which writes are its own

- **Wanted:** an unsent message to be sent after the page was closed and opened.
- **Looked:** `Shelf::new`, `Shelf::own`.
- **Did:** what to send is computed from the other side's report, and not from a list of own writes.
- **Would serve:** the same: own writes are those that my key proves, and the outbox is those above the report.

### 6. A shelf believes the name that arrives beside a text

- **Wanted:** to give a stranger's objects to `join`.
- **Looked:** `Shelf::join`, by a run. One object with a bad name refuses the message with its good objects. An object
  with a false text under a true name is accepted, and the true text is not taken when it arrives later.
- **Did:** computed each name from its text.
- **Would serve:** stage 1 of `design-two-owners.md`, and `join` over texts.

## The page

### 7. Which of the two ways to write a page?

- **Wanted:** to know whether to write a `Page` or a `Program`.
- **Looked:** Prosopon's `README.md` says that `Page` is an experiment and not the way to write a page.
  `docs/components.md` and the nearest example, the recipe box, use it as the way.
- **Did:** wrote a `Program`, as `prosopon-slides` does.
- **Would serve:** one sentence in both documents that says when to take which.

### 8. No main act that is destructive

- **Wanted:** "Leave" to look different from "Copy the link".
- **Looked:** `components::button`, `components::action_sheet::Tone`.
- **Did:** nothing yet. The drawing shows it as any other button.
- **Would serve:** `Tone` on `button`, as an action of a sheet has it.

### 9. A list knows no "mine and theirs"

- **Wanted:** two people's messages in one list, told apart.
- **Looked:** `components::item`, `components::list`. An `Item` draws its own `li`, and the page cannot give it a class.
  `docs/components.md` plans a `conversation(items, row, composer)` with the newest row kept in view, and the catalogue has
  none.
- **Did:** drew the row by hand (`said` in `view.rs`), in the rows of `list`, with twelve lines of CSS.
- **Would serve:** `conversation`, and a side on `Item`, such as `Item::by(Me | Them)`, with its look in `components.css`.

### 10. A reading that waits stops the program, and not only the picture

- **Wanted:** a letter to be joined and answered while the reader reads on.
- **Looked:** `viewtree::program::Runtime::reading`. A message that would move a row in view is held before `update`, so
  its effects are held too, and so is each message after it. We ran it: one late message in a talk, and no later letter
  was read or answered until the person pressed "Show".
- **Did:** the program keeps a list of late messages, draws its own line and its own "Show", and so never moves a row in
  view.
- **Would serve:** hold back the view and not the message: `update` runs, its effects go, and the painter waits. Or a law
  in the documents that a program whose messages must be answered needs its own rule.

### 11. A keyed part below a list makes each new row wait

- **Wanted:** a list that grows at its end, above a box to write in.
- **Looked:** `viewtree::still`. Every keyed node is a row, and the parts of `components::row` and `column` are keyed. A
  new row between the last message and the box is then a row between two in view, and it waits. We ran it with
  `row([field, button])`: the new message waited.
- **Did:** drew the box and the button in a plain `Div` with the class of `row`, and wrote a comment that says why.
- **Would serve:** a layout's parts are not rows. Only the rows of a list are.

### 12. A press has no time

- **Wanted:** the instant at which "Send" was pressed.
- **Looked:** `Listener`, `Msg`, `Effect`.
- **Did:** asked for a timer of 0 ms, whose answer is the instant, with the words in the ask.
- **Would serve:** an effect `Now { ask }`, or the instant beside each event of a person.

### 13. "At the bottom" means within one screen of it

- **Wanted:** to follow the talk only for a reader who sees its last message.
- **Looked:** `scroll.of(box).now()`. It says `bottom` for a reader who is less than a screen above the end, and such a
  reader would be moved.
- **Did:** measured the distance in `web/page/one.ts` and told it to the program as a source of the page's own.
- **Would serve:** a source `End` in `prosopon::Sub` whose answer is whether the end is in view, or a scroll effect that
  follows the end only then.

### 14. The line for "no connection" is not for programs

- **Wanted:** the one line that a page shows while it is offline.
- **Looked:** `viewtree::gap::kept_line`. It is private to the crate, and the runtime of a `Page` draws it.
- **Did:** drew a `Div` of the same class and foot by hand, with other words.
- **Would serve:** the line as a component that takes its words.

### 15. A person's own local time

- **Wanted:** "Wed 23 Dec, 19:04" on the reader's clock.
- **Looked:** the catalogue, for `time`, `zone` and `date`.
- **Did:** the page passes the offset of today, and the program adds it. A message from before a change of the clocks is
  then shown an hour off.
- **Would serve:** a text node for an instant that the host prints in the browser's own zone and language.

### 16. `Kind::Lines` hears two keys in its type and none in truth

- **Wanted:** the acts of a field of many lines.
- **Looked:** the comment on `components::field::Heard`: `Enter` and `Escape` never come from `Lines`.
- **Did:** wrote an arm for a case that cannot happen.
- **Would serve:** a function for the fields that hear only `Typed`.

### 17. A page with no surroundings has to name some

- **Wanted:** `Input<Never, …>` for a page that has no context.
- **Looked:** `prosopon::Input`. `Never` does not read as members, so it does not compile there.
- **Did:** used `prosopon::Nothing`, and an arm that does nothing.
- **Would serve:** `FromMembers` for `Never`.

### 18. No scene can press inside a frame

- **Wanted:** two people's pages in one window, in the browser scene.
- **Looked:** `web/e2e/cdp.ts`. `clickNode` measures an element against its own frame's corner and presses at that point
  of the window.
- **Did:** found the point in the scene and used `page.pointer`, without the check that the press landed. Letters are typed
  one `press` at a time, because `type` looks in the outer document.
- **Would serve:** `page.inFrame(selector)`, which answers the same acts for a frame.

### 19. A request for `//` ends the file server

- **Wanted:** `serve.mjs` to serve the page.
- **Looked:** a scene that asked for `//?again` by mistake. `new URL("//?again", …)` throws outside the handler's `try`, and
  the process ends.
- **Did:** corrected the address in the scene.
- **Would serve:** the parse inside the `try`, answered with 400.

### 20. The list of files for a scene outside the repository is one short

- **Wanted:** to take the harness as `docs/DESIGN.md` says: `web/e2e/` and `web/test/node.d.ts`.
- **Looked:** the compiler's error. `cdp.ts` needs `budget.ts`, and taking the whole directory takes Prosopon's own scenes,
  which need more.
- **Did:** named the four files in `scripts/scene.sh`.
- **Would serve:** the harness in a directory of its own.

## The store

### 21. How to declare my own event in Rust

- **Wanted:** one event with one text, in a store that is held in memory, signed by a key and read under a root.
- **Looked:** section 5 of `guide-a-store-you-can-share-later.md` shows how to sign in Rust, for a todo in a store on
  disk. Section 4 shows a schema that is declared as text. An event as a Rust type I found only in
  `core/tests/schemas/` and `schema/headed.rs`, and the objects without a store in `change.rs` and `event.rs`.
- **Did:** wrote the `Body` of the event (30 lines for one event with one field), and made the objects with
  `mk_change`, `seal_hash` and `canonical_envelope`.
- **Would serve:** one more example in the guide: declare an event as a Rust type, write it, sign it, and read it under one
  root, with nothing on disk.

### 22. A stranger's texts have no way in without names

- **Wanted:** to open a set of texts.
- **Looked:** `Dag::from_prints` takes pairs of a name and a text.
- **Did:** `Hash::of_bytes` in `Talk::hear`, the one place where a letter is joined.
- **Would serve:** stage 1 of the note, in the crate as well as on the page.

### 23. The exchange is not in the library

- **Wanted:** `tell` and `hear`.
- **Looked:** the note says that the parts of it which the library must define are `hold` and `lack`.
- **Did:** wrote them over `Dag::tips` and `Dag::closure`.
- **Would serve:** a type `Exchange` over a set of prints with `tell`, `hear` and `reached`, with its laws. It names nothing
  of a chat.

### 24. A talk is read again from its texts after each change

- **Wanted:** to add two objects to a `Dag` that I hold.
- **Looked:** `Dag`. The store's replica can append and is not a value that a program's model can clone.
- **Did:** built the `Dag` again from every text. With 1,000 messages one more took 38 ms in the test build, and `hold` was
  67 KB.
- **Would serve:** `Dag::with(objects)`, which shares what it had, and stage 2 of the note for the size of `hold`.
