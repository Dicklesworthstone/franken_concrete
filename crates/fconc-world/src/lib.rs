//! One ready-mix dispatch day, played by a dispatcher and scored in dollars (plan §44.9 and §44.10).
//!
//! [`day::Day`] is everything a dispatcher's choices cannot change: orders, traffic, pours, plant stops. It comes from
//! a seed. [`play::Game`] plays it: it stops whenever the dispatcher could do something, shows what has been revealed
//! so far ([`play::Seen`]), and takes [`play::Action`]s. [`score`] turns the event log into cents, and [`compare`]
//! sets two dispatchers against each other on the same days. [`ceiling`] says how much anybody could earn at most, and
//! [`alarm`] catches a dispatcher that times its loads by draws it cannot know. [`load`] says what happens to each
//! load's concrete on its way, from published measurements, and [`weather`] reads what a weather station measured.
//!
//! Time is in whole seconds since midnight, distance in metres, concrete in half cubic yards, money in cents.
//! `reference/day.py` is a second implementation of the same rules, and `tests/reference.rs` requires equal logs;
//! `reference/load.py` and `tests/loads.rs` do the same for the concrete, and `reference/weather.py` and
//! `tests/weather.rs` for the weather.
//!
//! Everything about the day is a toy: the costs are assumptions, and no result is evidence about a real plant. With
//! [`ground`] its plants, sites and roads are real, and nothing else.
//!
//! The day waits while a dispatcher thinks, or it does not: with [`think`] each answer takes seconds, and the world goes
//! on.
//!
//! [`own`] is about a supplied day: a file says what there is to do and the seed draws only how long it takes. `fconc
//! gym day` reads such a file.
//!
//! [`fleet`] plays the same days with fewer and with more trucks; `fconc gym fleet` reads what it found.
//!
//! [`haul`] is not about a day. It works out the least that goods must travel between two sides whose totals are
//! known, and proves it; `fconc twin haul` asks it about US cement.
//!
//! Neither is [`kiln_line`]: it works out the heat that a kiln line takes, and `fconc kiln line` asks it. Nor is
//! [`mill_hours`]: it finds the hours in which a mill costs least, for `fconc mill hours` and `fconc mill year`. Nor is
//! [`kiln_year`]: it plays a cement plant's year with one overhaul of its kiln, for `fconc kiln year`, and [`kiln_stock`]
//! plays the days from today's stock on, for `fconc kiln stock`. [`mill_bill`] finds what a mill's year costs on a tariff
//! with charges for the highest load, for `fconc mill bill`. [`kiln_carbon`] adds up the CO2 of a plant's kilns as EPA's
//! rule has it, for `fconc kiln carbon`.
#![forbid(unsafe_code)]

pub mod alarm;
pub mod ceiling;
pub mod compare;
pub mod day;
pub mod draws;
pub mod fleet;
pub mod ground;
pub mod haul;
pub mod kiln_carbon;
pub mod kiln_line;
pub mod kiln_stock;
pub mod kiln_year;
pub mod load;
pub mod mill_bill;
pub mod mill_hours;
pub mod own;
pub mod play;
pub mod policy;
pub mod score;
pub mod slump;
pub mod think;
pub mod weather;
