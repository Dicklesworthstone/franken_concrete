//! The bridge column of `workers/fsim`, solved one hour at a time while a page draws it.
//!
//! The equations, the mesh and the solver are that worker's. This crate reads one of its cases, lets a reader change the
//! size of the section, the temperature the concrete was placed at and how warm the week was, and hands out the fields.

use fconc_fsim_worker::case::{Case, fahrenheit, kelvin};
use fconc_fsim_worker::section::{Problem, Section, Settings, State};
use fconc_fsim_worker::weather::Air;

const INCH: f64 = 0.0254;

/// What a reader may change of a case, and how finely to solve it.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    /// Width and depth of the whole section, in.
    pub size_in: [f64; 2],
    /// Temperature of the concrete when placed, F.
    pub placed_f: f64,
    /// How much warmer the air was than the weather station read, F.
    pub warmer_f: f64,
    /// Cells across the half depth.
    pub cells: usize,
}

impl Change {
    /// The case as it was, on the worker's own grid.
    #[must_use]
    pub fn none(case: &Case) -> Self {
        Self {
            size_in: case.half.map(|half| 2.0 * half / INCH),
            placed_f: fahrenheit(case.placed_k),
            warmer_f: 0.0,
            cells: Settings::default().cells,
        }
    }

    fn check(&self) -> Result<(), String> {
        let within = |name: &str, v: f64, low: f64, high: f64| {
            // Also false for what is no number.
            if (low..=high).contains(&v) { Ok(()) } else { Err(format!("{name} is {v}, outside {low} to {high}")) }
        };
        within("the width in inches", self.size_in[0], 24.0, 240.0)?;
        within("the depth in inches", self.size_in[1], 24.0, 240.0)?;
        within("the placing temperature in F", self.placed_f, 32.0, 110.0)?;
        within("the change of the air in F", self.warmer_f, -40.0, 40.0)?;
        within("the number of cells", self.cells as f64, 4.0, 32.0)
    }
}

/// A column on its way through its first days.
pub struct Column {
    case: Case,
    warmer: f64,
    section: Section,
    now: State,
}

impl Column {
    /// The column as it is placed, from the text of a case file and the name of one of its input sets.
    ///
    /// # Errors
    /// A case that cannot be read, inputs it does not have, a change out of range, or what the solver refuses.
    pub fn new(case: &str, inputs: &str, change: Option<Change>) -> Result<Self, String> {
        let case = Case::read(case)?;
        let named = case.inputs.iter().find(|(name, _)| name == inputs);
        let given = named.ok_or_else(|| format!("{} has no inputs named {inputs}", case.name))?.1;
        let mut problem = Problem { half: case.half, mix: case.mix, inputs: given, placed_k: case.placed_k, air: None };
        let mut settings = Settings::default();
        let mut warmer = 0.0;
        if let Some(change) = change {
            change.check()?;
            problem.half = change.size_in.map(|inches| inches * INCH / 2.0);
            problem.placed_k = kelvin(change.placed_f);
            settings.cells = change.cells;
            warmer = change.warmer_f / 1.8;
        }
        let section = Section::new(&problem, &settings).map_err(|e| e.to_string())?;
        let points: usize = section.lines().iter().map(Vec::len).product();
        let now = State { t_h: 0.0, kelvin: vec![problem.placed_k; points], age_h: vec![0.0; points] };
        Ok(Self { case, warmer, section, now })
    }

    /// Solves one more hour.
    ///
    /// # Errors
    /// The end of the weather record, or what the solver refuses.
    pub fn hour(&mut self) -> Result<(), String> {
        let (weather, warmer) = (&self.case.weather, self.warmer);
        if self.now.t_h + 1.0 > weather.end_h() {
            return Err(format!("the weather record ends {} hours after placement", weather.end_h()));
        }
        let air = |t| {
            let read = weather.at(t);
            Air { kelvin: read.kelvin + warmer, ..read }
        };
        self.now = self.section.hour(Some(&air)).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// The fields now, listed along the depth within each step of the width.
    #[must_use]
    pub fn now(&self) -> &State {
        &self.now
    }

    /// Grid lines across the width and the depth, m from the outer faces to the middle.
    #[must_use]
    pub fn lines(&self) -> &[Vec<f64>; 2] {
        self.section.lines()
    }

    /// Heat released by hydration, kept in the concrete and given to the air, J for the quarter section and layer solved.
    #[must_use]
    pub fn heat(&self) -> [f64; 3] {
        let heat = self.section.heat();
        [heat.released, heat.stored, heat.lost]
    }
}

/// What the page calls. Fields cross as 32-bit numbers, and refusals as thrown strings.
#[cfg(target_arch = "wasm32")]
mod web {
    use super::{Change, fahrenheit};
    use wasm_bindgen::prelude::*;

    /// See [`crate::Column`].
    #[wasm_bindgen]
    pub struct Column {
        inner: super::Column,
    }

    #[wasm_bindgen]
    impl Column {
        /// The case file's text, the name of its inputs, then width and depth [in], the temperature when placed [F], how
        /// much warmer the air was [F], and the cells across the half depth.
        #[wasm_bindgen(constructor)]
        pub fn new(
            case: &str,
            inputs: &str,
            width: f64,
            depth: f64,
            placed: f64,
            warmer: f64,
            cells: usize,
        ) -> Result<Column, String> {
            let change = Change { size_in: [width, depth], placed_f: placed, warmer_f: warmer, cells };
            Ok(Self { inner: super::Column::new(case, inputs, Some(change))? })
        }
        pub fn hour(&mut self) -> Result<(), String> {
            self.inner.hour()
        }
        /// Hours since the concrete was placed.
        pub fn hours(&self) -> f64 {
            self.inner.now().t_h
        }
        /// Temperatures [F].
        pub fn fahrenheit(&self) -> Vec<f32> {
            self.inner.now().kelvin.iter().map(|&k| fahrenheit(k) as f32).collect()
        }
        /// Equivalent ages [h].
        pub fn ages(&self) -> Vec<f32> {
            self.inner.now().age_h.iter().map(|&age| age as f32).collect()
        }
        /// Grid lines across the width, 0, or the depth, 1 [m].
        pub fn lines(&self, axis: usize) -> Vec<f64> {
            self.inner.lines().get(axis).cloned().unwrap_or_default()
        }
        /// Heat released, kept and lost [J].
        pub fn heat(&self) -> Vec<f64> {
            self.inner.heat().to_vec()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_fsim_worker::solve_case;

    const CASE: &str = include_str!("../../../../workers/fsim/cases/austin-column-9.json");

    fn after(hours: usize, change: impl Fn(&mut Change)) -> Column {
        let mut with = Change { cells: 6, ..Change::none(&Case::read(CASE).unwrap()) };
        change(&mut with);
        let mut column = Column::new(CASE, "LOD1", Some(with)).unwrap();
        for _ in 0..hours {
            column.hour().unwrap();
        }
        column
    }
    fn middle(column: &Column) -> f64 {
        fahrenheit(*column.now().kelvin.last().unwrap())
    }

    /// Left as it was, it is the worker's own answer to the last bit.
    #[test]
    fn an_unchanged_column_is_the_workers() {
        let run = solve_case(&Case::read(CASE).unwrap(), "LOD1", &Settings::default(), 4).unwrap();
        // The case's own numbers, as the page sends them, say the same.
        let sent = Change { size_in: [142.0, 90.0], placed_f: 71.0, warmer_f: 0.0, cells: 16 };
        for change in [None, Some(sent)] {
            let mut column = Column::new(CASE, "LOD1", change).unwrap();
            for hour in &run.hours {
                column.hour().unwrap();
                assert_eq!(column.now().t_h, hour.t_h);
                assert_eq!(column.now().kelvin, hour.kelvin);
                assert_eq!(column.now().age_h, hour.age_h);
            }
        }
    }

    #[test]
    fn the_middle_follows_what_was_changed() {
        let as_it_was = middle(&after(48, |_| ()));
        let cooler = middle(&after(48, |c| c.placed_f = 50.0));
        let thinner = middle(&after(48, |c| c.size_in = [48.0, 36.0]));
        let colder = middle(&after(48, |c| {
            c.size_in = [48.0, 36.0];
            c.warmer_f = -30.0;
        }));
        assert!(cooler < as_it_was - 10.0, "{cooler} and {as_it_was}");
        assert!(thinner < as_it_was - 10.0, "{thinner} and {as_it_was}");
        assert!(colder < thinner - 5.0, "{colder} and {thinner}");
    }

    #[test]
    fn the_heat_is_accounted_for() {
        let [released, kept, lost] = after(24, |_| ()).heat();
        assert!(released > 0.0 && lost > 0.0);
        assert!((released - kept - lost).abs() < 1e-3 * released, "{released}, {kept} and {lost}");
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        let with = |change: fn(&mut Change)| {
            let mut c = Change::none(&Case::read(CASE).unwrap());
            change(&mut c);
            Column::new(CASE, "LOD1", Some(c)).err()
        };
        assert!(with(|_| ()).is_none());
        assert!(with(|c| c.size_in[1] = 0.0).unwrap().contains("the depth"));
        assert!(with(|c| c.placed_f = f64::NAN).unwrap().contains("the placing temperature"));
        assert!(with(|c| c.warmer_f = 90.0).unwrap().contains("the change of the air"));
        assert!(with(|c| c.cells = 100).unwrap().contains("cells"));
        assert!(Column::new(CASE, "LOD9", None).err().unwrap().contains("LOD9"));
        assert!(Column::new("{}", "LOD1", None).is_err());
    }

    #[test]
    fn it_stops_where_the_weather_record_does() {
        let mut column = after(0, |c| c.cells = 4);
        column.now.t_h = column.case.weather.end_h().floor();
        assert!(column.hour().unwrap_err().contains("the weather record ends"));
    }
}
