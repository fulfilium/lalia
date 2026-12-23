// The cable between two programs in one browser: a letter is handed over by a function call. A person can be away from
// the network, and a letter to somebody who is away is lost, as any transport may lose one.

export namespace cable {
  export type Who = "ada" | "bo"
  // What a program hears.
  export type Ear = { readonly opened: () => void; readonly lost: () => void; readonly arrived: (letter: string) => void }
  // One person's end of the cable. `post` tells whether the letter left.
  export type End = { readonly listen: (ear: Ear) => () => void; readonly post: (letter: string) => boolean }
  type Side = { reach: "Here" | "Away"; readonly ears: Set<Ear> }

  const other = { ada: "bo", bo: "ada" } as const satisfies Record<Who, Who>

  export const make = (): { readonly end: (who: Who) => End; readonly move: (who: Who, reach: Side["reach"]) => void } => {
    const sides: Readonly<Record<Who, Side>> = { ada: { reach: "Here", ears: new Set() }, bo: { reach: "Here", ears: new Set() } }
    const told = (ear: Ear, reach: Side["reach"]): void => (reach === "Here" ? ear.opened() : ear.lost())
    return {
      end: who => ({
        listen: ear => {
          sides[who].ears.add(ear)
          setTimeout(() => told(ear, sides[who].reach))
          return () => void sides[who].ears.delete(ear)
        },
        post: letter => {
          if (sides[who].reach === "Away") return false
          const to = sides[other[who]]
          setTimeout(() => to.reach === "Here" && to.ears.forEach(ear => ear.arrived(letter)))
          return true
        },
      }),
      move: (who, reach) => {
        sides[who].reach = reach
        sides[who].ears.forEach(ear => told(ear, reach))
      },
    }
  }
}
export default cable
