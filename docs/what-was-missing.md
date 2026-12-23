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
- **Looked:** `components::item`, `components::list`.
- **Did:** an item in a box of the page's own class.
- **Would serve:** a side on `Item` (`Item::said_by(Me | Them)`), with its look in `components.css`.
