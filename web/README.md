# franken-concrete.com

The project's website. Every figure on it is a real answer from `fconc`: the build runs the engine to draw each one, and the page runs the same engine again, compiled to WebAssembly, when a visitor moves something.

## Commands

You need [Bun](https://bun.sh), and Google Chrome for the browser test and the pictures.

```sh
bun install
bun run wasm     # compile crates/ to engine/dist/fconc.wasm (Rust 1.95 with the wasm32-wasip1 target)
bun run dev      # build into out/ and serve it at http://localhost:8863
bun run test     # types, every documented command in the browser build, and the numbers in the copy
bun run smoke    # use the built site in Chrome and WebKit, about a minute
bun run smoke https://franken-concrete.com
bun run art      # render the pictures and share cards into media/, then build again
bun run deploy   # wasm, art, build, test, then wrangler deploy
```

Run `bun run wasm` again whenever `crates/` or `registries/` changes. The counts on the page (commands, refusals, tests, lines, forecasts) are read from the repository at build time. The numbers written into sentences are checked by `src/copy.test.ts`.

## Where things are

| Path | What it is |
| --- | --- |
| `src/home.ts` | The home page, in reading order |
| `src/boards.ts` | The parts that aren't live figures: the six reasons, the timeline, the map of commands, the refusal atlas, the recorded session, what comes next |
| `src/about.ts` | One plain sentence for every command. The build stops if a command has none |
| `src/terminal.ts` | The terminal page |
| `src/figures/*.ts` | One file per figure: its state, the question it asks the engine, and how the answer is drawn |
| `src/scenarios/` | The morning at the top of the page as `dispatch economics` input, and the 96 repairs the rescue tries on it |
| `src/client/labs/` | The 3D scenes: Pittsburgh's bridges, the country's cement plants, and a cubic yard taken apart |
| `src/client/highlights.ts` | Turns any answer into words and tables for the terminal's Readable view |
| `data/` | The public records behind those figures, and `make.py`, which builds them from the originals |
| `src/tables.ts` | Answers worked out ahead of time, such as the 49 mornings of the heat map, cached in `engine/dist/tables.json` |
| `src/client/world.ts`, `scene.ts`, `yard.ts` | The model of the plant, the live view of it, and where each truck stands at a given minute |
| `src/client/engine.ts`, `engine.worker.ts`, `wasi.ts` | The line from the page to the engine |
| `src/data.ts` | What the page reads from `registries/`, `fixtures/` and `crates/` |
| `src/cards.ts`, `src/art/` | The share cards' words, and the studio that renders every picture in Chrome |
| `src/styles/` | The stylesheet, joined in the order of the file names |
| `src/build.ts`, `check.ts`, `smoke.ts` | The build, the static check and the browser test |
| `engine/` | The small crate and script that produce the WebAssembly build |
| `worker.js`, `wrangler.jsonc` | The Cloudflare Worker: `www` goes to the apex, and the engine gets its content type |

## Adding a figure

Add `src/figures/<name>.ts` exporting `figure({ state, run, say, view, shot })`, then place it in `src/home.ts` with `figure({ name, todo, controls })`. The build draws it with the engine's answer to its starting state, so it is on the page before any script loads. Add its name to `FIGURES` in `src/smoke.ts` so the browser test works its controls.

A 3D figure uses `lab({ name, todo, controls, source, alt })` instead, returns what the scene needs from `scene`, and has a file in `src/client/labs/` listed in `LABS` in `src/client/figure.ts`. Run `bun run art` afterwards: the picture that stands in until the scene loads is a photograph of the scene itself. `bun src/art/shoot.ts card:load lab:bridges` redraws only the ones named.

## Public records

| Figure | Records |
| --- | --- |
| Bridges | FHWA National Bridge Inventory; US Census roads and rivers; USGS elevation; FEMA and Oak Ridge building outlines |
| Cement plants | USGS Minerals Yearbook 2023, table 5; EPA Greenhouse Gas Reporting Program, subpart H, 2023 |
| Cement prices | USGS Minerals Yearbook 2023, table 11 |
| Forecasts | The repository's own registered forecasts, and USGS Mineral Industry Surveys |

## What the page may claim

Everything on the page is something the engine does, said plainly and with its number. Sell what runs. Real places appear with what the record says about them: a bridge has a federal rating, and a plant has a range that follows from two tables and the gas figure on the slider. Leave out words like compliant, certified and guaranteed, and any saving the engine didn't work out. What comes next has its own section at the end.
