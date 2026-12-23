# lalia

A small chat between two people. Each person's program holds the whole talk, it works with no network, and nobody in the
middle can read it.

## Try it

With [Nix](https://nixos.org) installed:

```
nix run .
```

Open the address that it prints. It is on your own machine, `127.0.0.1:8788`, and nobody else can open it. The page shows
two phones side by side, Ada's and Bo's. Write on one and read on the other. Take the network away from one of them, write
on both, and give it back.

## What works today

This is the first of four parts: two programs in one browser, joined by a cable that is a function call. A reload starts
a new talk with new keys. Still to come are inviting a person, keeping the talk on the device, and the relay that carries
it between two devices. [`docs/design.md`](docs/design.md) says what a talk means and shows each page to come.

## What it protects, and what it does not

- **Nobody can write in the other person's name.** Each message is signed. Your program shows a message as theirs only
  when their key made the signature.
- **Nobody can lose a message for you without a sign.** Your message says "arrived" when the other person's program has
  said that it holds it. Until then your program sends it again whenever the two meet.
- **What arrived stays with the other person.** They can keep it and show it to anyone. No program can take it back.
- **A signature can be shown to others.** Someone who holds your message can prove to a third person that you wrote it.
- **The time beside a message is what its writer's device said.** A person whose clock is wrong, or who wants to, can
  write a message with another time.

Two more things will be true when the relay is built, and the README says so now because they are part of the design. The
relay will not be able to read or change a message, but it will see when messages pass and how large they are. And there
is no forward secrecy: whoever gets hold of the secret in the invite, and has recorded the sealed messages, can read all
of them, the old ones too.

## The parts of this repository

| | |
|---|---|
| `crates/lalia` | The talk, the letters between two programs, and the page. |
| `web/page` | What the page needs of the browser, and the cable. |
| `web/e2e` | The scene that plays the whole way in a browser. |
| `scripts/check.sh` | Runs what CI runs. |
| [`docs/design.md`](docs/design.md) | What a talk means, and what a person sees. |
| [`docs/what-was-missing.md`](docs/what-was-missing.md) | What the two libraries did not serve. |

It is built on two libraries: [Prosopon](https://github.com/fulfilium/prosopon) draws the pages, and the
[Prodrome](https://github.com/fulfilium/prodrome) keeps the messages. It is the second program built on them, so it also
keeps a list of what they were missing.

Lalia (λαλιά) is Greek for talk.

## Licence

MIT or Apache-2.0, as you prefer.
