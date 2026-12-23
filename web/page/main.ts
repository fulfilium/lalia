// The page: two phones side by side, or the one that `?who=` names, which the page around it gives what it needs.

import cable from "./cable"
import init from "./lalia.js"
import one from "./one"
import two from "./two"

const isWho = (who: string | null): who is cable.Who => who === "ada" || who === "bo"

await init({ module_or_path: new URL("./lalia_bg.wasm", import.meta.url) })
const who = new URLSearchParams(location.search).get("who")
const root = document.getElementById("root")
if (isWho(who) && parent.given !== undefined) one.show(who, parent.given(who))
else if (root !== null) two.show(root)
