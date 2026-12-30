# lalia

A small chat between two people. Each person's program holds the whole talk, and it works with no network. Between the
two stands a relay that carries sealed messages, and it cannot read them.

## Try it

With [Nix](https://nixos.org) installed:

```
nix run github:fulfilium/lalia
```

In a clone of this repository, `nix run .` does the same. If Nix answers that an experimental feature is disabled, add
`--extra-experimental-features 'nix-command flakes'` after `nix`. The first time, Nix asks whether it may use this
project's cache. Say yes, and on x86-64 Linux it downloads the program. Otherwise it compiles it, which takes some minutes. Then
it prints the address of the page.

It serves the page on `127.0.0.1:8788` and the relay on `127.0.0.1:8789`. Both are on your own machine, and nobody else can
open them. Two browser windows are two people when the browser keeps them apart, so the second one is a private window:

1. In the first window, open the address and press "Invite someone". Under "They are somewhere else", copy the link.
2. Open the link in a private window. Under "They are somewhere else", it shows numbers.
3. Type the numbers in the first window. The talk opens there. Then say in the private window that it has opened.
4. Write in one and read in the other.

With two phones in one room, each camera reads the other's screen in place of steps 1 to 3. Nothing here is served to a
phone yet: where a page and a relay run for others is not decided.

## What works today

Four of four parts: two people meet, write to each other over a relay, and each keeps the whole talk.
[`docs/design.md`](docs/design.md) says what a talk means and shows each page.

## What it protects, and what it does not

- **Nobody can write in the other person's name.** Each message is signed. Your program shows a message as theirs only
  when their key made the signature.
- **The relay cannot read or change a message.** It sees sealed texts of a few sizes. It does see when they pass, how large
  they are within those sizes, which two mailboxes belong to one address on the network, and that address. It can also keep
  a message back, or lose it.
- **Nobody can lose a message for you without a sign.** The page says "Arrived" under a message when the other
  person's program has signed that it holds that one and all that you wrote before it. Until then your program sends it
  again each time that one of the two connects.
- **Nobody can stand between you two without a sign.** When you are in one room, each camera reads the other phone, and
  that is enough. When you are not, the invite could be changed on its way. So the person who invited types the numbers
  that the other reads aloud, and the other says whether the talk opened. Each talk stays shut until its own person has
  done that.
- **This depends on two true answers.** The page asks the person who invited whether their own camera read the code. It
  asks the person who answered whether the talk opened on the other phone. Someone who says yes without having looked or
  called can end up in a talk with a stranger.
- **Whoever sees the invite can read the talk,** as long as it lasts. They cannot write in your name or in the other
  person's, and they cannot make the page say that a message arrived. They can fill the talk with rubbish, so that it
  gets slow or stops. Your program tells you when another phone has opened the invite and has reached yours.
- **There is no forward secrecy.** One secret, the one in the invite, seals every message. Whoever gets hold of it and has
  recorded the sealed messages can read all of them, the old ones too.
- **Whoever serves the page can change the program.** The page that you open is the program, so you trust the place that it
  comes from. Today that is your own machine. A changed page can also sign in your name while it is open.
- **Whoever holds your unlocked phone holds the talk.** The messages and the invite's secret are in the browser's storage,
  and this program does not lock them. The browser keeps the key that signs what you write, and lets no script read it.
  Whoever holds the phone, or runs a script in the page, can still have it sign. "Leave this talk" removes all of these
  from your phone.
- **A key that was in a page is not moved.** A talk that an earlier version of this page kept is not opened: you are a
  new device, and need a new invite. What that version kept, its secrets included, stays in the browser until you clear the
  site's data.
- **The browser can throw the talk away.** Clearing the site's data removes it. Some browsers do that by themselves when
  a page was not opened for some time, or when space runs low. This program asks the browser not to, and the browser
  decides. The other person's copy is not touched, but a phone that lost its talk needs a new invite.
- **What arrived stays with the other person.** They can keep it and show it to anyone. No program can take it back.
- **A signature can be shown to others.** Someone who holds your message can prove to a third person that you wrote it.
- **The time beside a message is what its writer's device said.** A person whose clock is wrong, or who wants to, can
  write a message with another time.

## The parts of this repository

| | |
|---|---|
| `crates/lalia` | The talk, the invite, and the page. `tests/people/world.rs` puts the chat on Prosopon's `simulator`, where a test says what happens as a list of moves. |
| `relay/relay.mjs` | The relay, in one file. |
| `web/page` | What the page needs of the browser, what the device keeps, and the envelope. |
| `web/test`, `web/e2e` | The laws of the envelope, and the scenes that play the whole way in two browsers. |
| `nix run .#check` | Runs what CI runs, part by part: `.github/workflows/ci.yml` lists the parts. |
| [`docs/design.md`](docs/design.md) | What a talk means, and what a person sees. |
| [`docs/what-was-missing.md`](docs/what-was-missing.md) | What the two libraries did not serve. |

It is built on two libraries: [Prosopon](https://github.com/fulfilium/prosopon) draws the pages, and the
[Prodrome](https://github.com/fulfilium/prodrome) keeps the messages. It is the second program built on them, so it also
keeps a list of what they were missing.

Lalia (λαλιά) is Greek for talk.

## Licence

MIT or Apache-2.0, as you prefer.
