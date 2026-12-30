# The physics behind the site's machines

This crate (`fconc-motion`) works out how the machines on [franken-concrete.com](https://franken-concrete.com) move: concrete tumbling in a mixer drum, a loaded truck on its springs, a bridge under traffic, a crane's load, a pump's boom, clinker in the kiln, and trees in the wind. Most of it is stepped by [FrankenSim](https://github.com/Dicklesworthstone/frankensim), and the table below says which parts are not.

It is compiled to WebAssembly and runs in the visitor's browser, in a worker. Nothing in it is random except what a seed decides, so the same inputs, steps and seed give the same motion.

## Commands

Run these in `web/`. Both need a FrankenSim checkout beside this repository; the Rust nightly is pinned in `physics/rust-toolchain.toml`.

```sh
bun run physics                          # compile to physics/out/motion.js and motion.wasm
bun src/physics-build.ts <file>          # the same, from a module cargo has already built
bun src/physics-build.ts <file> --slump  # also run the slump test and keep it in physics/out/slump.bin
bun test ./physics/motion.test.ts        # the built module, through the wrapper the page uses
bun physics/panels.ts <folder>           # every panel with a machine, in Chrome: frame times and each simulation's pace
```

The physics is tested in Rust, beside each module. Run this in `web/physics/`; in this repository cargo runs on a remote machine, through `rch`:

```sh
cargo test -j 1 --locked --profile quick --lib -- --nocapture
```

One test, the slump cone, takes minutes and is skipped unless you name it with `--ignored`.

### Building through `rch`

FrankenSim's `fs-matdb` and `fs-material` read tables from `data/matdb` while they compile. `rch` sends the crates to the build machine but not that folder, so a build from `web/physics/` finds an old copy there, or none. Build from a snapshot instead. It holds this crate and the FrankenSim and asupersync packages it needs, tables included, as they were at one commit. It also brings two files that the build script of `fs-la` stops without: FrankenSim's `constellation.lock`, and our own `.cargo/config.toml`, which names the build as a development one.

```sh
bun physics/snapshot.ts <new folder>     # outside the shared projects folder
cd <new folder>
cargo build -j 1 --release --locked --target wasm32-unknown-unknown
cargo test -j 1 --locked --profile quick --lib -- --nocapture
```

Build the module and run the tests from the same snapshot, or a passing test says nothing about the module: FrankenSim changes many times a day. Then give `src/physics-build.ts` the file `target/wasm32-unknown-unknown/release/fconc_motion.wasm` from that folder. It copies the snapshot's `sources.json`, which names the commits, to `physics/out/` beside the module.

### The bridge column

`column/` is a second crate, `fconc-column`. It opens the heat solver of `workers/fsim`, whose temperatures come from FrankenSim's `fs-conduction`, to JavaScript, so that a page can solve a thick column one hour at a time. It has its own lock file because that worker is pinned to one commit of FrankenSim. It builds in a folder that holds what `tools/fsim_job.py` exports for the worker, with `web/physics/column` added:

```sh
cargo test -j 1 --locked --lib
cargo build -j 1 --release --locked --target wasm32-unknown-unknown
```

A page has no clock for `std::time::Instant`, and a module that asks for one stops at once. The worker therefore opens FrankenSim's gate with `CancelGate::new_clock_free()`. The module in use is of December 30, 2026, built from commit `b21f0be5654e` of this repository with that one change.

`bun src/physics-build.ts --column <file>` then makes `out/column.js` and `out/column.wasm` of the module, and `bun test physics` compares it with the solution kept in `data/column.json`. A site that is built with them has two more sliders at the column: how warm the concrete is placed, and how warm the week is. Every change is solved again from the start, in a worker of its own (`client/curing-worker.ts`).

## Who computes what

| Machine | FrankenSim computes | Our own code | Recorded or live |
| --- | --- | --- | --- |
| Mixer drum (`drum.rs`) | The flow of the concrete in a cut square to the drum's axis, as a yield-stress liquid with a free surface (`fs-lbm`). The ratios of the planetary gears (`fs-machine`) | Four rules at the free surface, below. The torque, read from where the load hangs and how its spin changes. The oil motor and pump | Live |
| Truck (`truck.rs`) | The motion of ten rigid bodies with fifteen freedoms (`fs-mbd`) | Springs, dampers, tyres and the lifting axle's air bags | Live |
| Road (`road.rs`) | Nothing | All of it: a surface with the roughness ISO 8608 gives | Live |
| Bridge (`bridge.rs`) | The shape under its own weight and every way it vibrates about that shape (`fs-solid`). The motion of each of those, step by step (`fs-modal`) | How a wheel's load is shared between floor beams, and the force in each member, read from how far its ends moved | Live |
| Crane (`crane.rs`) | The swing, bounce and turn of the load on its rope (`fs-mbd`) | The drives, the rope's spring, the wind's drag, the ground, and the operator | Live |
| Pump boom (`boom.rs`) | The droop and the vibrations of the boom in each pose (`fs-solid`), and their motion (`fs-modal`) | The column of concrete in the pipe, the rams and the joint cylinders | Live |
| Trees (`trees.rs`) | How each stem bends and how fast (`fs-modal`). The gusty wind, and how much of it the trees upwind and around leave for each one (`fs-atmo`) | The drag on each crown | Live |
| Kiln bed (`grains.rs`) | Nothing: FrankenSim has no solver for beds of grains | All of it | Live |
| Slump cone (`slump.rs`) | The sinking cone in three dimensions (`fs-lbm`) | The cone's outline, and the rule for when it has come to rest | Recorded by `--slump`. It runs slower than the clock |

Two parts serve the others: `drive.rs` (ours) moves the crane and the boom with limited speed, acceleration and jerk, and never so that they could not stop before the end of their travel, and `web.rs` is the door to JavaScript. `web/src/client/physics.ts` gives everything that crosses it a name and a unit.

### The four rules in the drum

`fs-lbm` refuses a step when wet concrete moves faster than 0.173 cells in it, when a surface cell fills up with no other beside it to take the rest, or when strain drives one of a cell's nine counts below zero. Splashes in a turning drum do all three. So:

1. A splash too small to fill a cell falls as a point.
2. A nearly full surface cell with no air beside it becomes concrete at once. What it lacks is taken from the concrete around it.
3. No surface cell moves faster than 0.14 cells a step, which is 5.1 m/s. A step takes 1 ms with 64 cells across the drum, and longer in proportion with fewer, so this holds on every grid.
4. A step that is refused all the same is taken again with thin tails drawn in, the surface slowed, and strained cells eased: their nine counts go part of the way to rest, all alike, which leaves mass and speed alone.

All four keep the mass of the concrete. The drum counts how often the last three act, and its test fails if they stop being rare.

## Sources

Sizes and masses are not repeated here. They come from the files that also draw the machines, `mixer-size.ts`, `crane-size.ts`, `pump-boom.ts`, `kiln-dims.ts` and `trees.ts` in `web/src/models/`, and each of those says where its numbers were published.

| For | Source |
| --- | --- |
| Yield stress from slump, and viscosity | Ferraris and de Larrard, [NISTIR 6094](https://doi.org/10.6028/NIST.IR.6094) (1998), equations 18 and 20 |
| Drum motor, 89 cm³ and 420 bar | Danfoss, [Transit Mixer Drives System](https://assets.danfoss.com/documents/latest/89616/AB152886483128en-000301.pdf) |
| Truck tyres | Pezo, Marshek and Hudson, [Texas CTR report 1190-2F](https://library.ctr.utexas.edu/digitized/texasarchive/phase2/1190-2F.pdf) (1989) |
| Walking beams | [FHWA-RD-07-1008-02](https://www.utep.edu/engineering/ctis/_files/docs/reports/2008-2012/3intpave-research-report-fhwa-rd-07-1008-02.pdf) (2010), table 5.5 |
| Front springs | Yin, Song and Liu, [Sensors 19, 1133](https://pmc.ncbi.nlm.nih.gov/articles/PMC6427269/) (2019), table 2 |
| Front dampers | [Chalmers report TME180](https://odr.chalmers.se/bitstreams/7d77919e-58ba-46d4-b899-7e301090ce42/download) (2025), table 2 |
| When a truck tips | Winkler and Ervin, [UMTRI-99-19](https://comt.ca/english/programs/trucking/Stability/UMTRI%20Rollover%20of%20Heavy%20Commercial%20Vehicles%201999.pdf) (1999), pages 3, 11 and 14; a 31 t mixer in [Actuators 14, 533](https://www.mdpi.com/2076-0825/14/11/533) (2025) |
| Air bags | [Firestone engineering manual](https://www.firestoneairide.com/content/dam/fsip/pdfs/airstroke/EMDG_Metric_2022.pdf) (2022), style 233-2 |
| Road roughness | [ISO 8608](https://www.iso.org/standard/71202.html) |
| How alike the two wheel tracks are | Kamash and Robson, [Journal of Sound and Vibration 54](https://doi.org/10.1016/0022-460X(77)90412-6) (1977) |
| A tyre's 250 mm average over the road | Sayers, [Transportation Research Record 1501](https://onlinepubs.trb.org/Onlinepubs/trr/1995/1501/1501-001.pdf) (1995) |
| Bridge damping | [EN 1991-2:2003](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1991.2.2003.pdf), table 6.6 |
| Crane speeds | [Potain MDT 139 data sheet](https://storage.bigge.com/webstorage/crane-charts/MDT139-Data-Sheet-Imperial-ASCE.pdf) |
| Time to reach full slewing speed | Stolzner et al., [TU Munich](https://mediatum.ub.tum.de/doc/1554045/0244077514143.pdf) (2020) |
| Crane rope | [Casar catalogue](https://f.hubspotusercontent10.net/hubfs/20560760/Casar-Crane-Catalog.pdf), Starlift |
| Friction of concrete in a pipe | Morinaga's formula, in [Applied Sciences 14, 3101](https://www.mdpi.com/2076-3417/14/7/3101) (2024) |
| Forces of the column in straights and elbows | Ren et al., [Processes 11, 1483](https://doi.org/10.3390/pr11051483) (2023) |
| Boom damping, a range | Liu et al., [Shock and Vibration](https://doi.org/10.1155/2015/420935) (2015) |
| Tree damping and sway | Moore and Maguire, [Trees 18](https://doi.org/10.1007/s00468-003-0295-6) (2004) |
| Slender stems have stiffer wood | Watt et al., [Annals of Botany 98](https://doi.org/10.1093/aob/mcl161) (2006). How much stiffer is fitted to the sway of measured conifers (`standing` in `trees.ts`) |
| Drag on crowns that fold in the wind | Vollsinger et al., [hardwoods](https://doi.org/10.1139/x05-051) (2005); Rudnicki et al., [conifers](https://doi.org/10.1139/x03-233) (2004) |
| Gusts | Mann, [Probabilistic Engineering Mechanics 13](https://doi.org/10.1016/S0266-8920(97)00036-2) (1998) |
| Roughness of the country upwind | Davenport et al., [revised classification](https://ams.confex.com/ams/AugDavis/webprogram/Paper15611.html) (2000) |
| How grains push and slip | Cundall and Strack, [Géotechnique 29](https://doi.org/10.1680/geot.1979.29.1.47) (1979) |
| How grains resist rolling | Ai et al., [Powder Technology 206](https://doi.org/10.1016/j.powtec.2010.09.030) (2011), model A |
| How springy a knock is, from its damping | Schwager and Pöschel, [Granular Matter 9](https://arxiv.org/abs/cond-mat/0701278) (2007) |

## Assumptions

No source gave these, so they are chosen and marked as assumptions in the code.

- **Drum:** the give of the oil, the motor's slip and efficiency, and the drum's own inertia.
- **Truck:** how the empty weight is spread, the masses of the front and lifting axles, some spring spacings and rubber stops, the grip of a tyre's casing, the hardest braking, how gently a driver makes good what the truck has slipped on its path, and how fast a truck that is put on the road is brought to rest before it sets out.
- **Crane:** the acceleration of the trolley and the hoist, all jerks, damping in the rope, friction in the swivel, and how the operator follows a swing.
- **Boom:** how quickly the joints reach full speed. The damping is a value inside the published range.
- **Trees:** the drag of a crown on its outline up to 5 m/s, and that broadleaves stiffen with slenderness as conifers do.
- **Kiln bed:** how springy a knock is, the friction, and the resistance to rolling. The last two are set together so that the rolling bed leans at the 36 degrees the kiln model uses; that lean is an input, not a finding.

## What is left out

- **Drum:** flow along the drum. The page shows each station the same flow, at its own blade's phase. The truck leans under the mean of them, which is the cut's load over its last whole turn (`lastTurn` in `src/client/labs/mixer-live.ts`).
- **Truck:** sideslip, the wheels' spin, the bend of the chassis, and the free play that springs have between being pressed and being pulled.
- **Bridge:** the truck's own mass, which only presses on the bridge and does not swing with it.
- **Crane:** the give of the jib and mast, and the swing of the load under the hook block.
- **Boom:** sway out of its plane, the give of the truck on its legs, and the swing of the end hose.
- **Kiln bed:** air, dust, heat and sticking. The grains are softer than clinker, which allows longer steps. Their stiffness follows from the depth of the bed, so that at rest the deepest overlap by one to three hundredths of their size.
- **Slump cone:** the lifting of the mould, which is gone at once, and the stones.

## Reading the speed figures

Several tests print steps a second. To keep a cold build inside the build machine's two hours, only the crates that do the stepping are compiled at `opt-level = 3`:

`fconc-motion`, `fs-atmo`, `fs-blake3`, `fs-contact`, `fs-exec`, `fs-fft`, `fs-ga`, `fs-la`, `fs-lbm`, `fs-machine`, `fs-math`, `fs-mbd`, `fs-modal`, `fs-simd`, `fs-solid`, `fs-solver`, `fs-sparse`, `fs-time`

`asupersync` is compiled at 0 and every other dependency at 1. No stepping loop is meant to spend time in those. The browser module uses the same levels and adds whole-program optimisation (`lto = "fat"`), which the tests' `quick` profile leaves out. So the Rust tests' figures are for native code on a build machine. For the browser's speed, use what `motion.test.ts` prints.
