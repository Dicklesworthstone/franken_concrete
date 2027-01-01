# franken-concrete.com

The project's website. Every figure on it is a real answer from `fconc`: the build runs the engine to draw each one, and the page runs the same engine again, compiled to WebAssembly, when a visitor moves something. The 3D scenes are built from published dimensions and public records.

## Commands

You need [Bun](https://bun.sh), and Google Chrome for the browser test and the pictures. The browser test also takes Playwright's WebKit and Firefox where they are installed. `bun run art` also needs ImageMagick, and `bun run trees` needs `cwebp`.

```sh
bun install
bun run wasm     # compile crates/ to engine/dist/fconc.wasm (Rust 1.95 with the wasm32-wasip1 target)
bun run physics  # compile physics/ to physics/out, see physics/README.md
bun run dev      # build into out/ and serve it at http://127.0.0.1:8863
bun run test     # types, every documented command in the browser build, and the numbers in the copy
bun run smoke    # use the built site in Chrome, WebKit and Firefox, three to four minutes
bun run smoke https://franken-concrete.com
bun run art      # photograph the scenes into media/, for the stills, the chapters and the share cards
bun run trees    # paint the bark and leaves of every species into media/trees
bun run deploy   # wasm, art, build, test, then src/publish.ts
```

`bun run wasm` compiles the last commit, never a file that is still being edited, and `--commit <commit>` picks another. It lays the sources out in a folder of their own and lets cargo build there, which `rch` hands to a build machine. When the queue is long, take the steps one at a time:

```sh
bun engine/build.ts --sources <new folder> --commit <commit>
cd <new folder> && cargo build -j 1 --release --locked --target wasm32-wasip1
bun engine/build.ts --from <new folder>     # back in web/: shrinks the module and notes the commit in engine/dist
```

Build again whenever `crates/` or `registries/` changes. The site offers only the commands the compiled engine knows, so a new one appears by itself after that. The counts on the page (commands, refusals, tests, lines, forecasts) are read from the repository at build time. The numbers written into sentences are checked by `src/copy.test.ts`.

`PART="WebKit figures" bun run smoke` runs only the parts whose names begin that way, so that several can run side by side, and `TELL=1` names each part as it starts and ends. A page with every scene on it holds 4 to 6 GB on a large Mac, so the test opens at most six in Chrome and WebKit and two in Firefox. `OUT_DIR` sends a build to another folder, and the check, the smoke test and `publish.ts` take it from there, so what goes online is what was tested. `ONLY=bridges,cubic` builds a front page with just those panels on it. `LIKE` names an older build, and every file that hasn't changed since is cloned from it, which on a Mac's disk takes no room.

## Where things are

| Path | What it is |
| --- | --- |
| `src/home.ts` | The front page and the six chapters, in reading order. A section marked `front` stands on both, and every other one has a card on the front page |
| `src/boards.ts` | The parts that aren't live figures: the six reasons, the timeline, the map of commands, the refusal atlas, the recorded session, what comes next |
| `src/about.ts` | One plain sentence for every command. The build stops if a command has none |
| `src/terminal.ts` | The terminal page |
| `src/figures/*.ts` | One file per figure: its state, the question it asks the engine, and how the answer is drawn |
| `src/machines/*.ts` | The same for the scenes with a machine in them |
| `src/panels/*.ts` | The words, controls and sources around each 3D scene |
| `src/scenarios/` | The morning at the top of the page as `dispatch economics` input, the 96 repairs the rescue tries on it, and the reader of a day that `gym play` played (`fleet.ts`) |
| `src/client/labs/` | The 3D scenes. `opening.ts` is the one behind the headline, and `stage.ts` is the room they are all built in |
| `src/client/direct.ts`, `routes.ts` | Where the opening's camera goes, and where each truck stands at a given minute |
| `src/models/` | What stands in the scenes: trucks, plant, pump, crane, bridges, kiln, press, people and trees. The `*-size.ts` and `*-dims.ts` files hold the dimensions and where each came from |
| `src/client/highlights.ts` | Turns any answer into words and tables for the terminal's Readable view |
| `data/`, `src/records.ts` | The public records behind the figures, `make.py`, which builds them from the originals, and their addresses |
| `media/air/`, `media/grounds/`, `media/near/`, `media/streets/`, `media/rises.bin` | San Antonio from the air, the same more than four times as fine for every square that trucks pass (`fleet-middle.ts` fetches the tiles round the place that a reader flies to), the country and all that lies round it from space, the land round the cement plants more than five times as fine (`country-near.ts` fetches the 25 or so tiles round the plant that a reader flies to), what stands along the city's streets (a file to each square kilometre that a truck can pass), and how high its roads and bridges lie. `make.py` makes them all |
| `src/results.ts` | The forecasts whose answer has come out, from `archive/forecasts/settlements/`. The build has the engine score each one again and stops if it doesn't get the archive's number |
| `src/own.ts`, `src/own/fconc.mjs` | What people and agents take home: a script that fetches the page's engine, checks its digest and runs it in Node 20 or newer, and `llms.txt`, which lists every command with its inputs. `src/own.test.ts` holds the answers at home to the ones on the page |
| `src/tables.ts` | Answers worked out ahead of time, such as the 49 mornings of the heat map and a mill's year on a tariff, cached in `engine/dist/tables.json`. A figure with `ahead: true` shows only such answers, and its panel says so |
| `src/client/engine.ts`, `engine.worker.ts`, `wasi.ts` | The line from the page to the engine |
| `src/data.ts` | What the page reads from `registries/`, `fixtures/` and `crates/` |
| `src/cards.ts`, `src/art/` | The share cards' words, and the scripts that photograph the scenes and paint the leaves |
| `src/styles/` | The styles, in the order of the file names: one sheet for every page, and a second with those of the page's own figures |
| `src/build.ts`, `check.ts`, `smoke.ts` | The build, the static check and the browser test |
| `src/sums.ts` | What the build wrote, kept beside the folder as `out.sums`. `check.ts` and `publish.ts` compare every file with it, since a disk once kept the wrong half of one |
| `src/publish.ts` | Puts `out/` online with `wrangler deploy` and keeps the scripts of the last seven days there. A page fetches its scripts while its reader scrolls, so one that was open during a release still needs the old ones |
| `src/look.ts`, `studio.ts`, `jank.ts` | Photograph one scene, photograph one model, and measure how smoothly a page runs |
| `engine/` | The small crate and script that produce the WebAssembly build |
| `physics/` | The crate that moves the machines, built on FrankenSim. It has its own README |
| `worker.js`, `wrangler.jsonc` | The Cloudflare Worker: `www` goes to the apex, and the engine gets its content type and goes out as the build packed it |

## How the 3D stays smooth

The page's own thread builds nothing in 3D and draws nothing in 3D, so scrolling never waits for a scene.

- `client/stages.ts` hands each canvas to one worker, `drawer.ts`, which builds and draws every scene with a single WebGL context. The two ends talk through `link.ts`. A browser without such workers runs the same code on the page.
- In Firefox on a computer every scene has a worker of its own and draws straight on the canvas that the page shows (`page.alone`). Copying each picture from the shared context took Firefox 28 to 34 ms, and now takes none. Such a canvas goes blank when the graphics card is lost or the scene is far away, so `stage.ts` shows the still picture until there is a new one (`veil` and `reveal`).
- A scene asks for its next picture only while fewer than two still wait for the graphics card (`behind` in `stage.ts`). A worker is not held back otherwise: on a weak card pictures queued up until they came five seconds late in Firefox and half a second late in Chrome, and in Firefox several pages at once kept each other from starting.
- A scene far from the screen gives its shapes, its pictures and its shadow map back to the graphics card. A shadow map alone is up to 128 MB. Scenes that share a context share their pictures, and those stay while another scene near the screen shows them (`shownBy` in `stage.ts`).
- A shape that is finished is handed to `still()` (`models/still.ts`). On its way to the graphics card its directions, colors, dirt and gloss are packed into a third of their size, and numbers that another shape has already are kept once: the same mixer truck stands in eight places on the page. All eleven scenes keep 440 MB of shapes instead of 745, and no picture differs by more than a trace. Whoever changes such a shape afterwards gets a complaint in the console, and the browser test fails on it.
- A driver sets aside a few hundred megabytes for every graphics context to draw with. Where each scene has its own, only four keep it (`AWAKE` in `stages.ts`). The one unseen for longest gives it up, and gets a new one in small steps when the reader is within three screens.
- A figure sends its scene the whole state on every click. Tables the scene has already are named and not copied again, so an answer must never be changed in place: make a new one.
- `client/leaves.ts` starts one or two more workers (`grower.ts`) that grow the trees and unpack their leaves. Each ends after five seconds without work, because it keeps the memory of all it made: about 1 GB on a computer.
- A scene begins two screens before the reader gets to it (`ahead` in `client/home.ts`). Only one is built at a time, the one in view first (`turn` in `client/stages.ts`), and its trees are ordered first of all, since a helper grows them while the rest is built. A chapter page has the worker and its context ready before the first scene asks.
- A scene is built a few milliseconds at a time (`models/slowly.ts`), and the graphics card gets each part ready before it is shown (`prepare` in `stage.ts`). A click may start such a job in the middle of a picture, so its first step waits its turn too.
- Before a scene is shown it draws every kind of thing once, very small and a few at a time (`rehearse` in `stage.ts`), because the first drawing of a material makes the graphics card set it up. How many it takes at once depends on how long its own drawing takes on the card, measured from one fence to the next. Measured from when it was asked, the pictures of a scene next door count too, and the crossing took 12 seconds to open beside busy bridges instead of 5.
- What a scene draws aside, such as the pictures of the trees for their cards, has its shaders and leaves ready first (`draft` in `stage.ts`). Drawn without that, the first visit to a plant stopped for 70 ms.
- Scenes ask for their pictures with `nextFrame`, so that a job in `slowly.ts` stops while a picture is due. Short steps alone are not enough: their messages kept the worker busy, and pictures of the scene on screen came up to half a second late while the next one was built.
- A large picture, such as the photograph of San Antonio, goes to the graphics card in strips (`strips` in `stage.ts`), and a shape of more than half a megabyte in bites (`rooms` and `fill`). Sent whole they hold up everything else for a tenth of a second. A picture that brings its own smaller copies needs all of them sent, or it is empty from afar: that once took the leaves off every distant tree.
- The page's own thread never loads Three.js, since the worker that draws has it already. A figure or a machine's panel that needs a model's numbers takes them from a file without vectors, such as `models/tower-dims.ts`. `src/lean.test.ts` follows the imports.
- What a job does between two `yield`s should stay under 20 ms. To find a step that doesn't, record a trace of the drawing worker while a scene opens and look for its longest tasks. Whatever asks the graphics card for an answer, such as its limits, belongs in `press`, where the card has nothing to do yet.
- Trees, cars and trucks out of view are left out one by one before every picture (`models/culled.ts`, `models/sieve.ts`). The camera and the sun have lists of their own: a tree behind the camera is only drawn for the shadow it throws into view, and one whose shadow falls where nothing shows it only for the picture. A plain body throws the shadow of a detailed car. Still parts that share a material are drawn together (`models/gather.ts`).
- A graphics card that can't keep up gets fewer pixels and keeps every part. When it has time again, the scene goes back to more. A computer whose processor is busy, or a phone that saves its battery with half the pictures, keeps all of them, because fewer would not help it. A drawing time that goes up can mean either, so a step down for that reason alone has to prove itself: if the next 45 pictures aren't drawn quicker, the scene takes it back. The picture is drawn smaller and stretched onto its canvas, which keeps its size: Firefox smeared the edges of a canvas that had just been resized. The `tired` part of `src/smoke.ts` slows the processor and then the card, gives the card its speed back, and looks at all of it.
- A browser may take the graphics card away and give it back, for instance when a laptop wakes up. Shapes and pictures then come back by themselves, but whatever was drawn into a texture is empty: reflections, light from the sky, pictures of trees. A scene that draws such a thing once says how to draw it again with `r.regained(...)` in `stage.ts`. Without that Pittsburgh stayed black for good. A scene that loses the card while it is being built waits for it and then prepares everything again (`start` in `stage.ts`), and its still picture stays until then. The `lost` part of `src/smoke.ts` takes the card away from every scene and compares, and then does it once more while the next scene is being built.
- A phone starts on the half-size leaf pictures. The full ones come when a tree is first seen from close by (`late` in `models/trees.ts`).
- A mixer truck comes at four levels: `full` (253,000 triangles), `middle` (161,000), `near` (29,000) for a phone that comes close, and `light` (14,000) for one far off. `near` leaves off the small parts but keeps every curve round. The levels are in `models/pump-parts.ts`.
- A lab may report its readings as often as it likes. `client/labs.ts` passes on one every 120 ms, the first at once, so a gauge beside the scene and a label in it show the same moment.
- Until a scene is ready its place holds a photograph of its first moment, taken by `art/still.ts` with the same camera. The scene fades in over it, so nothing jumps. Behind the headline there are three: for phones, for windows up to 2.2 times as wide as high, and for wider ones. Take the photograph again after changing how a scene opens.
- Sections far below are laid out one per frame. Their lists and text fields wait in templates until then (`client/later.ts`), because a browser measures every field on the page for autofill and would lay out all those sections to do it. `client/place.ts` brings a reader back to the same spot after a reload.
- A reader turns a scene by dragging, and comes closer with two fingers, a trackpad pinch, or Ctrl or ⌘ and the wheel (`client/closer.ts`). One notch of a wheel says 100 where a pinch says 3, so a notch is cut to 24 and glides. Safari tells of a trackpad pinch with events of its own.
- A new width changes every height: a phone turned on its side has a page ten screens shorter. `client/seat.ts` remembers what stands a third of the way down the screen and brings it back when the browser loses it. While a window's edge is dragged, sections far from the screen keep their old height until it comes to rest (`client/chrome.ts`).
- On a phone held sideways the scene keeps to the left, as high as the window, while its controls and readings pass on the right.
- On one column a scene's controls stand below it. The scene opens at its full height, scrolls away until 38% of the screen is left, and stays there under the bar until the last reading has passed (`.place` in `styles/4-labs.css`). Its canvas never changes size. It moves down inside its frame as the frame moves up, tied to the scroll by the styles, or by a few lines in `client/home.ts` where a browser can't do that. Half of what is cut off goes from the foot of the picture; a view whose subject stands low says less with `--foot`. The `stays` part of `src/smoke.ts` checks that every scene can be seen from its first and last control.

A control that is used before its figure is listening counts as soon as it is (`takeOver` in `client/controls.ts`). An answer never moves the control that asked for it: a panel starts with the room that most of its answers need (`--says` in `styles/4-labs.css`) and keeps that of the longest one so far (`steady` in `client/controls.ts`). `src/smoke.ts` measures where every button and slider stands before and after its answer.

`bun src/jank.ts out` scrolls through a build the way an impatient reader does. It lists slow frames, long stops with the function that caused them, layout shifts, and any canvas that went blank or jumped. `--firefox --window` does it in a Firefox window, since a hidden one composes the page on the processor. `--phone --slow 4` does it on a phone with a processor four times slower, and `--resize` changes the window's size on the way. It takes an address too. Look for no frame over 50 ms while scrolling, no layout shift and no blank canvas.

## How a page loads

- The build writes into every page with figures which scripts each of its scenes and figures needs (`partsOf` in `src/build.ts`, read by `client/parts.ts`). A scene asks for all of them at once. A browser left to itself finds them one after the other, in seven rounds.
- Whatever doesn't arrive is asked for again: files through `bring` and `cached` in `client/sure.ts`, workers through `hired`, and the page's own scripts and styles through `mend`, which stands in the head of every page. Fetch the scripts of a part before importing it. Safari never asks again for a script that another one imports, and a worker whose script got lost says nothing of the reason.
- The drawing worker once had 15 seconds to answer before the page drew for itself, and a slow line or one lost request used them up. From then on every scene was built between the pictures of a page that somebody was scrolling. Now it has a minute, and when its script gets lost another worker is hired.
- A graphics card that is only just starting may refuse the drawing worker and have a context for it a moment later. The worker asks up to six times within six seconds before it leaves the drawing to the page (`client/drawer.ts`). It once gave up at the first no: now and then a scene in a browser just started stuttered or never came up.
- The engine is 13 MB, and the build packs it to 2.9 (`pack` in `src/build.ts`). `worker.js` sends it like that to every browser that takes brotli. It comes when a pointer reaches a figure, or when a figure has stood in the middle of the screen for a second, unless the reader saves data. Opening a page never fetches it.
- Until the engine is there, the four switches at the top of the front page answer from the sixteen mornings it played when the site was built (`broken` in `src/tables.ts`). The panel says "Stored answer", and then the engine plays the same morning itself.

The `tunnel` part of `src/smoke.ts` loses every script, stylesheet and engine file once, and `ahead` holds the engine back.

## Adding a figure

Add `src/figures/<name>.ts` exporting `figure({ state, run, say, view, shot })`, then place it in a chapter's `sections` in `src/home.ts` with `figure({ name, todo, controls })`. The build draws it with the engine's answer to its starting state, so it is on the page before any script loads. Add its name to `FIGURES` in `src/smoke.ts` so the browser test works its controls. Take the picture for its card with `bun src/art/peeks.ts <section>`, off a build made with `ART=1`.

A figure's own styles go into `src/styles/5-<name>.css`, and only the pages that have the figure load them. What two figures share belongs in `3-figures.css`. Only the tiles under a drawing are containers, so an `@container` rule on anything else never applies: use the width of the screen. Look at 320 pixels as well as at 390.

Copy can link to any section as `#margin`, on whichever page it stands. The build turns that into the address of the page that has the section, and stops if none has.

A 3D figure returns what the scene needs from `scene`, and has a panel in `src/panels/<name>.ts` that calls `lab({ name, todo, controls, source, alt })` and a scene in `src/client/labs/<name>.ts`. The build finds the scene by its name. A scene with a machine in it has `src/machines/<name>.ts` in place of the figure and calls `machineLab`. Add either one to `LABS` in `src/smoke.ts`, and a machine to `MACHINES` as well.

Five scenes live by the compiled physics: `plant`, `pour`, `crossing`, `mixer` and `kiln`. Their sections in `src/home.ts` start with `moves &&`, so the page leaves them out until `physics/out/motion.wasm` exists, and the sections number themselves. When it does, take their photos with `bun src/art/still.ts plant pour crossing mixer kiln`; the check fails while one is missing.

A figure can name the command it `needs`. The page, the tests and the smoke run leave it out until the compiled engine knows that command. `LATER` in `src/smoke.ts` lists the figures that came to be this way, and what each one says first.

A scene with a clock moves one of its figure's controls as it plays. Such a figure has `follow`, which gives the engine's answer back out of what the scene was handed, so the readings beside the scene keep up with the clock without asking the engine again.

Then photograph its first moment with `bun src/art/still.ts <name>`, and build again. `bun src/look.ts <name> out.png '{"view":"room"}'` shows any state of it without the rest of the page. `bun src/art/shoot.ts kiln card:load` redraws only the chapter pictures and cards named.

## Public records

| Figure | Records |
| --- | --- |
| Bridges | FHWA National Bridge Inventory; PennDOT bridge positions; US Census roads and rivers; USGS elevation and lidar; FEMA and Oak Ridge building outlines |
| Cement plants | USGS Minerals Yearbook 2023, table 5; EPA Greenhouse Gas Reporting Program, subpart H, 2023; NOAA relief, US Census and Natural Earth for the land |
| Ready-mix yards on the cement map | `archive/twin/readymix.json`: EPA Facility Registry Service, the places with a ready-mix permit in force or a report. `data/make.py yards` keeps their positions |
| Least haul of cement | `archive/twin/haul.json`: USGS Mineral Industry Surveys and Minerals Yearbook, January to August 2026; MSHA mine positions; Census county populations, and the towns that customs districts are named for |
| A change in demand, or a stopped kiln | `archive/twin/shock.json`: USGS Mineral Industry Surveys and Minerals Yearbook, 2004 to August 2026; MSHA mine positions. For the map, `data/make.py regions`: US Census boundary files of 2023 and the centers of population of 2020 |
| Two years of cement, month by month | `archive/twin/run.json`: USGS Mineral Industry Surveys and Minerals Yearbook; freight from the U.S. Departments of Agriculture and of Transportation |
| The price of cement at the mill | `archive/twin/price.json`: USGS Minerals Yearbooks for 2004 to 2023, table 11, and table 5 for how full the kilns were |
| What the kilns burned | `archive/twin/energy.json`: USGS Minerals Yearbooks for 2003 to 2023; EPA Greenhouse Gas Reporting Program, and 40 CFR 98 for the heat and carbon of each fuel |
| A district's silos | `archive/twin/stock.json`: USGS Minerals Yearbooks for the stock at each year's end, and Mineral Industry Surveys for the months between |
| Fly ash and the plants that close | `archive/twin/closings.json`: EPA's NEEDS, eGRID and CAMPD; EIA Form 923 |
| How many trucks to own | `archive/twin/fleet.json`: simulated days; USGS Mineral Industry Surveys for the seasons, and the National Ready Mixed Concrete Association's survey for the costs |
| Heat inside a footing | `archive/twin/pour.json`: thermometers in bridge pours, from reports of Iowa State University, the University of Texas at Austin, Auburn University and North Carolina State University |
| How fast a slab dries | `archive/twin/weather.json` and the hours in `archive/twin/weather/`: NOAA, Global Historical Climatology Network hourly, 2023 |
| Winning bids by item and size | `archive/twin/bids.json`: Caltrans, Contract Cost Data, 1993 to December 2026 |
| Two kilns by the hour | `archive/twin/stops.json`: the hourly filings of Catskill and Glens Falls to EPA's Clean Air Markets Division, 2002 to 2018 |
| A day in San Antonio | `archive/twin/ground.json`: US Census streets, centers of population and homes built since 2020; EPA Facility Registry Service for the seven plants. For the look of it: USGS and USDA aerial photographs, USGS elevation and the laser surveys of 2017 and 2018, which also give the heights of the freeways and bridges, FEMA and Oak Ridge building outlines. For the cars: the Texas Department of Transportation's annual average daily traffic, and the hourly travel factors that the Texas A&M Transportation Institute made from its counting stations. `data/traffic.py` has the addresses |
| Which weeks a kiln stands | `archive/twin/kiln_year.json`: the hourly filings of Catskill, New York, to EPA's Clean Air Markets Division, 2003 to 2008; USGS Mineral Industry Surveys for the seasons of 18 regions |
| Whether the stock lasts | The same table; `fixtures/kiln_stock/in_the_overhaul.json` for the plant, which is made up. A test holds `src/scenarios/lasting.ts` to that file |
| When to grind | `archive/twin/power.json`: California ISO, day-ahead prices by the hour. `src/scenarios/grind.ts` has eight of its days, and a test compares them |
| A mill's year on a tariff | `fixtures/mill/bill.json`: City of Riverside, California, Schedule TOU, rates of 2027; the mill is made up. A test holds `src/scenarios/tariff.ts` to that file |
| Where a kiln's heat goes | `archive/twin/kiln_line.json`: heat contents from USGS Bulletin 2131 and from Hanein, Glasser and Bannerman; four kiln lines from three published studies |
| Lime from slag | The three feeds worked out in [US patent 5,421,880](https://patents.google.com/patent/US5421880A/en); 40 CFR 98.83 for the CO₂ |
| Where ships land cement | `archive/twin/docks.json`: NOAA's ship positions of 2023; the Corps of Engineers' navigation facilities; USGS's monthly imports by customs district |
| Where the money of a yard goes | `archive/twin/cost.json`: US Census Bureau, Economic Census 2022; USGS Minerals Yearbook |
| Which federal rules apply on a day | `registries/regulatory_instruments.toml` through `reg status`: twelve rules, laws and standards, each with the document and the words behind it. A test holds every strip to the engine's answer on the day before it turns |
| A plant's CO2 by EPA's rule | `fixtures/kiln_carbon/average_dry_kiln.json`: a kiln with the fuels of US dry kilns in 2023 (USGS Minerals Yearbook), its lime and raw material assumed; 40 CFR 98; EPA 430-F-21-004 for the plants it lies among. A test holds the page to the engine's recorded answer |
| What each load left over | `fixtures/recon/plan_loads.json`, `plan_billing.json` and `plan_costs.json`, which are made up. A test holds the page to the engine's recorded answers |
| Who owned which plant | `archive/twin/owners.json`: MSHA's history of controllers and operators; USGS Minerals Yearbook |
| A target strength, and day 28 from an early break | `archive/twin/strength.json` and `early.json`: weekly cylinder breaks of the Tennessee Department of Transportation |
| Inside a bridge column | `data/column.json`: thermometers, weather and mix from the University of Texas at Austin, FHWA/TX-12/5-4563-01-1; the heat solved by FrankenSim in `workers/fsim` |
| The interchange round that column | USGS laser survey of central Texas, 2017; USDA photographs of 2010 and the state's of 2020 and 2021, from the Texas Geographic Information Office; building outlines by Oak Ridge National Laboratory and FEMA |
| Cement traded for ash or slag | `archive/twin/mix.json`: strengths published by I-C. Yeh and in 41 studies |
| Cold concrete, setting and salt | `archive/twin/ripe.json`, `setting.json` and `salt.json`: tests published by the people each table names |
| Water at the site, a short pour, a low break | The National Ready Mixed Concrete Association's CIP 26, CIP 8, and CIP 9 and 10. The loads and the cases are ours |
| Axle limits | 23 U.S.C. 127, and the table in the Federal Highway Administration's Bridge Formula Weights |
| Cement prices | USGS Minerals Yearbook 2023, table 11 |
| Cylinder tests | ACI 318's two acceptance rules, worked out by `fconc`; [NRMCA's CIP 35](https://www.nrmca.org/wp-content/uploads/2021/01/35pr.pdf) for the scatter between cylinders |
| Forecasts | The repository's own registered forecasts, and USGS Mineral Industry Surveys. For the settled ones, Statistics Canada, table 16-10-0048 |

`src/records.ts` and `data/make.py` name the address of each set.

## How the haul is drawn

`twin haul` finds the shortest way to move the country’s cement and proves that no plan beats it. It prints what each origin ships and what one more tonne there would save, and leaves out who supplies which county. `src/client/labs/haul-plan.ts` works that out from the proof: a county is supplied only by origins whose distance and saving add up to the least, and where several do, the tonnes that each one ships settle the shares. `src/copy.test.ts` holds the result to the engine’s answer, to the tonne for every origin and to the printed tenth of a kilometre for the mean.

Each light in the scene is 1,000 tonnes. All fly at one speed and leave evenly over the cycle, so the number in the air at any moment is the haul itself.

### By rail

The third view shows what really went by train, from `twin rail`: tons between two regions out of the Surface Transportation Board’s public sample of waybills. It appears once the compiled engine knows that command. The Board names regions and no routes, so `data/make.py rails` finds the shortest way over the main lines of the North American Rail Network between the cities that the two regions are called by, and `src/client/labs/haul-rails.ts` runs a train of 2,500 tonnes along it for every 2,500 tonnes that were billed. A load that stays in its region lights up its city. `src/copy.test.ts` walks every way from end to end and holds its length to the billed miles.

## How the day in San Antonio is drawn

`gym play --ground san-antonio` answers with a log: which truck was sent where, and the second at which it loaded, left, arrived, poured, washed and came home. Every truck in the scene goes by that log.

- `src/scenarios/fleet.ts` turns the log into one row a load, and adds up the money by the engine's rules, so the total can be read at any minute.
- `src/client/labs/fleet-net.ts` finds each truck's way over the county's streets. Trucks drive on the side of a divided road that goes their way, so the way home is not the way out. To go against the traffic counts as 25 times the distance, and a truck would do it only where the map leaves no other way. The engine's own table knows no one-way streets. Its times hold here, and 98 of 100 ways are within 6 % of its distances. `fleet-day.ts` says what every truck is doing at any second, and which place it has in a yard or a queue.
- `fleet-yards.ts` holds what was read off the aerial photographs by eye: where each yard lies, which way it faces, the drive to its street and the bare ground at its gate. The engine starts at the plant's registered address, up to a quarter of a mile from the yard. The scene starts at the gate, so the way it draws can differ from the engine's in the first streets. Its time does not.
- `fleet-rail.ts` turns a way into a drive: in its lane, slower in a bend, with the time a loaded truck needs to get going and to stop. The drive takes as long as the engine says.
- `fleet-land.ts` is the map and the light. The sun stands where it does over San Antonio on October 15, and how much light comes from it and from the sky follows the clear-sky formulas of the Illuminating Engineering Society. The eye is let adapt, so a street at sunrise looks about half as bright as at noon.
- `fleet-flow.ts` puts the city's own traffic on the roads. Each street has its vehicles a day from the state's counts (`data/traffic.py`), each hour its share of them, and a road's speed makes cars to a kilometre out of that. A mark stands for 20 of them. Streets are strung together into courses of up to 110 km, and the graphics card moves the marks along these by the scene's clock.
- `fleet-cars.ts` drives the cars round the truck that the camera rides with, out to 520 m, or 240 m on a phone. As many come along each street as the counts have there at that hour. They follow one another by the Intelligent Driver Model (Treiber, Hennecke and Helbing, Physical Review E 62, 2000), stop at red, wait where a busier road crosses, and turn off. A mixer's times are the engine's, so it waits for nobody and the cars make way for it. `fleet-others.ts` draws them, with their lamps after dark.
- `fleet-homes.ts` puts cars on the drives of the houses along the way. How many a household has, how many go to work and when they leave is the American Community Survey's count for Bexar County (`data/traffic.py`). One car of each household is taken to be in the garage, and a day at work to last eight and a half hours.
- `fleet-round.ts` builds the half mile round a plant from the laser survey: ground, roofs, raised freeways and trees. The survey counts a tree from 2.5 m on; the brush below that is read off the photograph (`data/bushes.py`). So are the parked cars (`data/parked.py`): 1,561 of them, each where it stood on June 7, 2022, turned the way it stood and in its own colour. Its make and which end is the front are made up. `src/models/cars-far.ts` draws them in some 200 triangles each. The photograph on the ground has neither them nor what was driving, nor the shadows of that day (`data/shades.py`): where each fell follows from how high the walls are and from the hour, and the ground below gets back the sunlight that it lacks. A large flat roof has the steps that the survey measured on it, and the boxes that stand there (`data/tops.py`); that they are coolers is our guess. Which front a building gets goes by what FEMA's record says it is used for: a home, a school, a store or a hall. The plant's own stone yard stands where the model of the batch plant has it.
- `fleet-ride.ts` builds the streets round the truck that the camera rides with, out of `media/streets`. Squares are fetched as the truck comes near and dropped behind it. The one nearest the truck is built first. They come in over the map by a blend, and the map goes once all of them are up. When the camera leaves for somewhere far off they stay until it is 240 m away. Trees grow on a square when their pictures are drawn, and no street waits for them. Far off they are cards (`src/models/tree-cards.ts`) with a second picture that says how deep the leaves lie, so the sun shades a card the way it shades the full tree. Car parks and yards are where the photograph is neither green in the infrared nor brown, round buildings that aren't homes (`data/paved.py`): asphalt where it is dark, and concrete where it is light.
- `fleet-sward.ts` is the bunchgrass on open ground round that truck. A clump takes its colour from the aerial photograph at its own place and is there again when the truck comes back. Streets, yards, sites and gardens have none, and it is short beside a road. Which grass it is and where each clump stands is made up. Phones do without it.
- `fleet-rise.ts` gives the roads their heights, out of `media/rises.bin`: 8,523 freeways, ramps, main roads and streets that leave the drawn ground, every ten metres, and where they are on a bridge. The ground of a square is graded to them, with banks and cuttings at one in two and a half, and bridges get a slab, girders, rails, abutments and piers. A truck takes the height of its own road, so it stays on a flyover that crosses another street and under one that crosses it. Whatever stands higher than the truck, between it and the camera, opens round it.
- A trip from one truck to another rises until both are in sight and comes down again (`flight` in `labs/stage.ts`). Between two trucks on the same ground the street stays.
- `fleet-site.ts` is the building site at the end of the ride, and the nearest other one.

`src/fleet.test.ts` holds all 2,100 ways from a plant to a neighborhood to the engine's own table, within two metres, and checks the drives and the lots. It also sees that no truck drives against the traffic. `src/client/labs/fleet-flow.test.ts` holds the traffic to the institute's total for the county, and every car to the right side of its freeway. `src/client/labs/fleet-cars.test.ts` rides along five times and sees that the cars are as many as counted, come from out of sight, and stay out of each other and of the mixer. `src/rise.test.ts` checks the heights of the roads, the ground under them and the trucks on them. `src/squares.test.ts` reads every square along the streets and sees that all five of its parts are whole. `src/copy.test.ts` holds the books to the cent.

These things are not on record, so we chose them, and the caption under the scene says so: the plants' equipment and the bay a truck parks in; the species of the trees; the piers, girders and rails of the bridges and how far apart the piers stand; roof shapes, garages, driveways, street markings and cracks along the ride; which crossings have a light, and the make and paint of the cars; and on a site the levelled lot, the gravel track, the forms, cables, pump and crew. A building whose height nobody measured gets a usual one for its size, and a small one on a side street is drawn as a house. The engine says which neighborhood an order is for, how large it is, and how much of it is placed. A lot is set back far enough for a truck and the pump, and a second order for the same neighborhood gets the next lot along the street.

The steps `san-antonio`, `rounds`, `drives` and `rises` of `data/make.py` write the map, the half mile round each plant, the squares along the streets (2,209 of them, 15 MB) and the heights of the roads (278 kB). The first lines of that file have the command; put the names of the steps after the folder for the downloads.

`rises` reads 5.8 million points of the USGS's laser survey of 2017 within five metres of the roads' middles, 540,000 of them on bridge decks. Often it has more than one surface at a place: a flyover, the freeway under it and the ground. The road is the one that can be driven on to from place to place without climbing more than 7.5 %. Roads that meet are brought to one height, and no freeway, ramp or main road is left steeper than 8.5 %. Outside the survey, on the county's rim, roads lie on the ground as it is drawn. The National Bridge Inventory, which the step doesn't read, has 754 road bridges of twenty metres or more on the roads surveyed. At 745 of them there is a bridge here within 120 m, and at 741 within 60 m.

The engine's street table joins roads that cross on the map, also where one passes over the other. A truck that is sent over such a joint holds its level and doesn't jump.

## How the truck on the scales is drawn

`load limits` judges a truck from its wheel scales and the taped distances between its axles. The scene's truck is this page's own: a mixer with a pusher axle, and a booster axle that swings down behind the drum.

- `src/scenarios/axles.ts` is the balance. From the concrete aboard and the load on the two lifting axles it works out what the steer and drive axles carry, writes the engine's input, and finds the most the truck may carry for the map beside the scene. Each axle is taped once, to a hundredth of a foot. Spans rounded one by one give a set that can't all be true, and the engine turns it down.
- `src/models/booster.ts` is the axle with its arms and cylinders. It sits 427 inches behind the steer axle and presses up to 13,000 lb, as Construction Equipment describes such trucks (June 22, 2016), and the arms follow US patents 6,938,716 and 7,175,189. The pressure in the cylinders comes from their bore and their lever.
- `src/models/wheel-scale.ts` is the scale under each wheel, in the sizes of the Haenni WL 101's manual, and its error is the one the manual gives.
- `src/client/labs/mixer-road.ts` is the country round it, which the mixer truck also drives through. The place is ours: rolling fields with a wood behind them, of the trees that grow together in the Carolina Piedmont, oaks and gums left standing in the field, and redcedars along the fence. It comes round again every 571 m, tree for tree. The scales lie in a lay-by of that road. `verge()` in `src/client/labs/bridge.ts` draws what trucks have made of its open side: crushed stone along the slab, wider where they cut the corner, two ruts, and trodden earth. How wide each is was our choice.
- `src/models/tree-shade.ts` works out the shade of those trees once for the scene's sun. It follows the rays through each crown down to the slope and paints the land with it, since the live shadows reach only as far as the truck. `src/shade.test.ts` checks the lengths on level ground and on a slope.
- `src/client/labs/city-trees.ts` is Pittsburgh's woods. From afar they are single round crowns and a sheet painted with more of them. Round a bridge that a reader flies to, `near()` grows real trees in three rings, whole ones nearest and tufts with a tenth of the leaves farthest away, and sinks the sheet into the ground there. `RINGS` says how far each ring reaches on phones and on computers. No tree is grown between the camera and the bridge.
- `src/client/labs/over-roofs.ts` is the camera's way from one bridge of Pittsburgh to another. It looks ahead over the whole flight, rises in time over any tower or hill that stands in it, and takes longer where that is steep. Counted over all 42,642 flights between two views, the plain way passes through something on 3,762 of them on a computer and on 4,808 on a phone, and this one on none. `crossing-way.ts` is the way out of the Smithfield Street Bridge, under the arch of its gateway.
- `src/client/labs/quarry.ts` cuts the pit behind the cement works into its hill: seven faces, benches, the haul road of about one in ten with its hairpins, and the bank of rock along the drop that 30 CFR 56.9300 asks for. Rubble shows its blocks, walls part in buttresses with seams of shale between their beds, and the road is dark where the trucks' own ways run, which `quarry-trucks.ts` hands over. The pit itself is invented.
- `src/client/labs/quarry-trucks.ts` runs three 100-ton trucks on that road, from the excavator to the crusher and back, slowing for bends and waiting their turn. The trucks have the measures of the Cat 777G and the excavator those of the Cat 395 (links in `src/models/haul-truck.ts` and `src/models/excavator.ts`); a bucket goes into the truck about every 20 s, nine to a load. `quarry-trucks.test.ts` follows a whole round: no truck jumps, leaves the rock, climbs more than 14 % or touches another, and every cylinder of the excavator stays within its stroke. The round is worked out by the page and not by FrankenSim.
- `src/client/labs/hayfield.ts` lays the hayfield across the road from the cement works: swaths of a 3 m mower, two rounds along the fence first, bales of 5 by 5 ft as far apart as 2 tons an acre makes them, and fence posts every 14 ft. Where the field lies and which way it was cut is ours.
- `gaining()` in `src/client/labs/mixer-live.ts` is the driver's right foot on that road. FrankenSim's truck pulls away as hard as its tires grip, so the page asks it for no more speed than an engine of 425 hp gives a truck of that weight, the one in [Kenworth's own 10.5-yard mixer](https://www.kenworth.com/about-us/news/woc-advance-1). A truck that a scene starts on the move is brought up to speed unseen and rolls for three seconds before it is shown, so the axles read true from the first moment.
- `src/client/labs/bridge.ts` lets the body settle on its springs, in steps of 1/240 s with the rates that `physics/src/truck.rs` has from the literature. The page works that out itself, without FrankenSim.

`src/copy.test.ts` holds the limits to the federal table, where an exact half goes down, and the map to the engine a quarter yard either side of its edge. The truck's weights, its balance and how far its body is set back are ours, because we found no maker that publishes them with the booster down, and the caption says so.

## How the cars are drawn

`src/models/cars.ts` draws the sedans, crossovers, pickups and vans at kerbs, on car parks and in open lanes, in the outside sizes, wheelbases and tyres of common American models. No maker's shape is copied. A body is one skin round the car with its wheel arches cut out as true arcs. Wheels are parts of their own: they turn by the way the car has gone over their radius, and the front ones steer by the bend it drives, which `src/cars.test.ts` checks. There are three versions, for beside the camera, along a street and small in the distance. To see one alone: `bun src/studio.ts cars out.png "40 12 7 0 0.8 0 34" --option "near pickup"`.

## How the people are drawn

- `src/models/standing.ts` is a body posed by where its hips, hands and feet are, in clothes stretched over it. `who: 0` to `who: 5` are six people with their own height, face, hair and clothes; `tall` scales the whole person, so it is only for those whose hands are free. `walking()` gives the legs of a stride after the distance gone. The boot bends at the ball and rolls on its heel, and `standing.test.ts` keeps the lowest point of 24 phases within 12 mm of the ground.
- `src/models/face.ts` sculpts their heads. The sizes are the means of the NIOSH head-and-face survey of US respirator users (Anthrotech, 2004, table 8: 2,544 men and 1,453 women), and `src/face.test.ts` measures the finished heads against that table. How a cheek runs between two landmarks is ours. All men share one shape and all women another. It is sculpted once in each worker, and a person's skin, hair and beard are painted on it, so nobody may move its points.
- Gloves are knit, with palms and fingertips dipped in rubber, and their cuffs follow the forearm into the sleeve. Glasses are one dark lens wrapped round the face.
- `src/models/person.ts` sits one of the same six down at the controls of the trucks, the crane, the wheel loader and the batch plant. The body behind the glass is the light one, and the head is the full one unless `far` is set.

## How the machines are lettered

- `src/models/lettering.ts` draws words as flat strips, a strip for each stroke, so they stay sharp up close. The silos use it, and so do the trucks' doors and license plates.
- `unit` in `MixerOptions` is the number painted on a truck's hood, and its plate follows from it. Leave it out where one truck is drawn many times, or the whole fleet has the same number.
- Strokes are thinner than the grain of a coarse truck, so they carry `userData.thin` and are joined on after the small parts have been merged away.

## How the batch plant is drawn

- `src/models/plant-kit.ts` holds its paints. Up close, `weathered()` adds rust that starts at chips and runs of wetted cement, each paint with its own share of both.
- Phones, and scenes that show the plant from far off, draw it with `coarsely` from `src/models/plant-draw.ts`: small parts are left out and every plain color goes into one mesh. That mesh still shows its age, because `plainPaint(true)` fades the paint, runs rain down what stands upright and splashes the lowest part. How strongly it runs comes from the paint's own `runs`.

## How the ground is drawn

- `land()` in `src/models/scenery.ts` is the open ground in every outdoor scene. Its grass takes the picture of blades twice, turned and at another size, and fades to the average color once a blade is smaller than a pixel, so no pattern shows on a far slope. Where `worn` or the tracks let another kind of ground through, `STONES` draws crushed stone rolled into its own dust. Its wide patches follow bent coordinates, which hides the rows of the noise picture. Its grain must not: bent grain curls like fur. `rolled()` packs a yard dark and smooth in the lanes that machines use and lets pale dust settle beside them. Rain stands in the low places unless a scene asks for `dry`, as the cement works does: from far off under a low sun, puddles look like litter.
- The same file's `CAST` is a concrete drive: bays sawn across every 15 ft, two dirty wheel tracks, and gravel that tires have carried over its edge.
- `soil()` in `src/models/building-earth.ts` is dug earth. Its relief is noise, since the pebble picture has pebbles of one size and makes earth look like leather. Over its last 1.8 m it thins out into crumbs, so the ground round it has to reach that far under it.
- `src/client/labs/pour-lot.ts` is the building site's own earth: clay under the building, crushed stone under the crane and in the yard, the tracks of four trucks, and the mud their tires carry into the street. Its heights stay above zero, because the street's asphalt lies there under the whole lot and shows through any hollow.
- `src/client/labs/roofing.ts` covers the town's flat roofs with felt in rolls, sheet in strips, or gravel in tar, with patches, seams, and the dirt that standing rain leaves. All of them are one shape. How a roof is covered is ours.
- `rolledMaterial()` in `src/models/plant-stone.ts` is the yard round the batch plant and the stockpiles. `slabMaterial()` in `src/models/plant-site.ts` is the plant's own slab, with broom streaks, wheel tracks, and rinse water that stands in the low places inside a damp, ragged edge.
- `src/models/treads.ts` presses the wheel loader's tires into that yard: 24 lugs a side in the size and slant of its own tread, set down as far apart as the wheel's turning puts them along the way it steers. How many rounds are still to be seen, and how faint the older ones are, is ours.
- `concrete("slab")` in `src/models/cubic.ts` is a yard slab: broomed in passes as wide as the broom's head, with tooled edges and dirt in the joints. The face `trowelled` is for the 4 inch top of a test cylinder and looks like cloth on anything larger.
- `wornRoad()` in `src/models/bridge-mesh.ts` wears the bridge's roadway in the paving's shader, laid out in meters from the middle of each carriageway: two polished wheel paths a lane, spotted oil between them, cracks sealed with tar, and saw-cut patches. Where each crack and patch lies is ours.
- `driven()` in `src/client/labs/pour-city.ts` does the same for the streets of the pour scene's town. It repeats part of the town's plan: the back streets at z = -62 and 105 and the 134 m from one cross street to the next are written into its shader, so change them there too.
- `aged()` in `src/models/scenery.ts` is the two-lane county road of the opening, the batch plant and the mixer's drive: gray asphalt with its stones showing, oil between the wheels, sealed cracks, a ragged edge, and a gravel shoulder that frays into the grass. `wornPaint()` beside it chips the lines on every road. The mixer's road comes round again every 1000/9 m, so any frequency along it has to be a multiple of 0.009, or a seam runs across the lane.
- `hinterland()` in `src/client/labs/hinterland.ts` plants the hills. With an `eye`, phones get their trees beyond 800 m where they show from there: closely along the skyline, and none behind the hill. Move `eye` when the scene's camera for phones moves.
- `haze()` takes the sky's color at the horizon. Its `dim` has to be the sky's own `dome`, or the farthest trees stand out pale against the sky.
- `src/models/bridge-column.ts` is column 9 of ramp WBSB in Austin after its plan: 142 by 90 inches, a recess in each wide face, 84 bars, and forms of ribbed steel. `Inside` paints FrankenSim's cross-section on every cut and blends between the hours that the record keeps. A site built with `physics/out/column.wasm` also solves the same pour placed warmer or colder, or in a warmer or colder week: `client/curing.ts` asks a worker of its own, which hands back the section hour by hour.
- `src/client/labs/column-place.ts` builds the interchange round it from the survey: every deck as a band with its measured height, width and fall, SH 71 on the ground under them, and the ramps' columns where its laser reached their sides, about twenty of them, with the rest at the same distances. Cars within 62 m of the camera change to the finer model.
- `src/client/labs/masonry.ts` is the test lab's painted block wall, worked out in the shader: units of 16 by 8 in half over half, 3/8 in joints tooled hollow, and paint that has nearly filled the pores. Each block has a tilt and a tone of its own, so light along the wall shows them all. The lab's floor in `breaks-bay.ts` is troweled concrete, dark where the blades burnished it. Where the scuffs and spills lie is ours.
- `src/models/hidden.ts` darkens what stands close together. It takes a machine's larger parts as boxes (`blocksOf`) and works out by Lambert's sum along their edges which share of the light from all around each box hides from a point. The lab uses it for the floor and two walls (`openInSteps`, a picture with 5 cm to a dot) and, through `near` in `bakingFree`, for the shelf, the tank and the bench. People and the barrow are stood in for by a few boxes in `breaks.ts`, so move those when they move.
- `src/models/under.ts` lays the dark ground under the trucks, the parked cars, the loader, the pump, the batch plant, the kiln line, the buildings of the cement works and its tankers. How much of the sky each hides was counted once, from every triangle of the full model, and stands in `under-made.ts` and `under-works.ts` as a letter to a dot. It takes from the sky's light alone: in full sun it is faint, in the machine's own shadow strong. When one of them changes its shape, a test fails and names the command that counts it again (`bun src/art/under.ts mixer`).
- A plant on the cement map is two pictures in one paint (`lineWork` in `country-marks.ts`). From afar its kiln is a stroke of fire with a glow, which is what makes 90 plants readable at once. Within some 130 units of the camera that gives way to a steel shell, hottest at the burner, with the burner's light on the piers and silos. The plants' shadows are drawn from their own triangles and the scene's sun into the fine ground (`country-near.ts`), so they are there only where that ground is.
- `bun src/look.ts <lab> <out.png> --soft --after 45` photographs a scene without the graphics card. The first picture takes most of a minute.

## What the page may claim

Everything on the page is something the engine does, said plainly and with its number. Sell what runs. Real places appear with what the record says about them: a bridge has a federal rating, and a plant has a range that follows from two tables and the gas figure on the slider. Leave out words like compliant, certified and guaranteed, and any saving the engine didn't work out. A motion is called FrankenSim's only where FrankenSim steps it. What comes next has its own section at the end.
