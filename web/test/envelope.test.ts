// The laws of the envelope: what one direction seals it opens, nothing else opens, and a size tells little.

import assert from "node:assert/strict"
import { test } from "node:test"
import envelope from "../page/envelope"

const SHARED = "0123456789abcdef".repeat(4)
const letters = ["", "good night", "é🌙\n", "x".repeat(1024 - 32), "x".repeat(1024 - 31), "x".repeat((256 << 10) - 32)]

test("what a direction seals, it opens, and the relay sees one of nine sizes", async () => {
  const [mine, theirs] = [await envelope.of(SHARED, "Inviter"), await envelope.of(SHARED, "Inviter")]
  const sizes = []
  for (const letter of letters) {
    const sealed = await mine.seal(letter)
    assert.ok(sealed !== undefined)
    assert.equal(await theirs.open(sealed), letter)
    sizes.push(sealed.length)
  }
  assert.deepEqual(sizes, [1, 1, 1, 1, 2, 256].map(size => size << 10))
  assert.equal(await mine.seal("x".repeat((256 << 10) - 31)), undefined)
})

test("another direction, another secret, a changed byte or a piece opens nothing", async () => {
  const mine = await envelope.of(SHARED, "Inviter")
  const others = [await envelope.of(SHARED, "Answerer"), await envelope.of("0".repeat(64), "Inviter")]
  const sealed = await mine.seal("good night")
  assert.ok(sealed !== undefined)
  assert.equal(new Set([mine, ...others].map(({ mailbox }) => mailbox)).size, 3)
  for (const other of others) assert.equal(await other.open(sealed), undefined)
  for (const at of [0, 11, 12, 500, 1023]) assert.equal(await mine.open(sealed.map((byte, n) => (n === at ? byte ^ 1 : byte))), undefined)
  for (const length of [0, 5, 12, 27, 1023]) assert.equal(await mine.open(sealed.slice(0, length)), undefined)
})

test("one letter sealed twice is two texts, and a mailbox does not show the secret", async () => {
  const mine = await envelope.of(SHARED, "Inviter")
  const [one, two] = [await mine.seal("good night"), await mine.seal("good night")]
  assert.notDeepEqual(one, two)
  assert.match(mine.mailbox, /^[0-9a-f]{32}$/)
  assert.ok(!SHARED.includes(mine.mailbox))
})
