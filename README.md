# lalia

A small chat between two people. Each person's program holds the whole talk, and it works with no network. When the relay
is built, it will carry sealed messages, and nobody in the middle will be able to read them. Today there is no middle:
both phones are on one page of your own machine.

## Try it

With [Nix](https://nixos.org) installed:

```
nix run .
```

Open the address that it prints. It is on your own machine, `127.0.0.1:8788`, and nobody else can open it. The page shows
two phones side by side, Ada's and Bo's.

1. On Ada's phone, press "Invite someone". A code appears.
2. Press "Camera" over Bo's phone. It reads the code on Ada's, and Bo's phone shows a code back.
3. Press "Camera" over Ada's phone, and then "Yes, open the talk".
4. Write on one and read on the other. Take the network away from one of them, write on both, and give it back.

## What works today

Two of four parts: two people meet, and write to each other, in one browser. The two programs are joined by a cable that
is a function call. A reload keeps the talk. Still to come is the relay that carries it between two devices.
[`docs/design.md`](docs/design.md) says what a talk means and shows each page.

## What it protects, and what it does not

- **Nobody can write in the other person's name.** Each message is signed. Your program shows a message as theirs only
  when their key made the signature.
- **Nobody can lose a message for you without a sign.** Your message says "arrived" when the other person's program has
  said that it holds it. Until then your program sends it again whenever the two meet.
- **Nobody can stand between you two without a sign.** When you are in one room, each camera reads the other phone, and
  that is enough. When you are not, the invite could be changed on its way. So the person who invited types the numbers
  that the other reads aloud, and the other says whether the talk opened. Both talks stay shut until then.
- **This depends on two true answers.** The page asks the person who invited whether their own camera read the code. It
  asks the person who answered whether the talk opened on the other phone. Someone who says yes without having looked or
  called can end up in a talk with a stranger.
- **Whoever sees the invite can read the talk.** They cannot write in your name or in the other person's. They
  can make your program say "arrived" too early. It tells you when another phone has opened the invite and has reached
  yours.
- **Whoever holds your unlocked phone holds the talk.** The messages and your secret are in the browser's storage, and
  this program does not lock them. "Leave this talk" removes them from your phone.
- **The browser can throw the talk away.** Clearing the site's data removes it. Some browsers do that by themselves when
  a page was not opened for some time. There is room for some thousands of messages. The other person's copy is not
  touched, but a phone that lost its talk needs a new invite.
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
| `crates/lalia` | The talk, the invite, the letters between two programs, and the page. |
| `web/page` | What the page needs of the browser, what the device keeps, and the cable. |
| `web/e2e` | The scenes that play the whole way in a browser. |
| `scripts/check.sh` | Runs what CI runs. |
| [`docs/design.md`](docs/design.md) | What a talk means, and what a person sees. |
| [`docs/what-was-missing.md`](docs/what-was-missing.md) | What the two libraries did not serve. |

It is built on two libraries: [Prosopon](https://github.com/fulfilium/prosopon) draws the pages, and the
[Prodrome](https://github.com/fulfilium/prodrome) keeps the messages. It is the second program built on them, so it also
keeps a list of what they were missing.

Lalia (λαλιά) is Greek for talk.

## Licence

MIT or Apache-2.0, as you prefer.
