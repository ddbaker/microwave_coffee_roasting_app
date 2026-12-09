use serde::{Deserialize, Serialize};

pub const MAX_ROWS: usize = 100;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Row {
    pub invalid: bool,
    // A skipped plan must stay out of totals even if later enabled.
    #[serde(default)]
    pub skipped: bool,
    pub power: Option<u32>,
    pub seconds: Option<u32>,
    pub volume: Option<f64>,
    pub interval: Option<u32>,
    pub temp: Option<f64>,
    pub mass: Option<f64>,
    pub marks: Vec<String>,
    pub note: String,
    // None follows the measured trend. A manual decision survives later edits.
    pub turning_override: Option<bool>,
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Units {
    pub fahrenheit: bool,
    pub ounces: bool,
}

impl Units {
    pub fn temp_label(self) -> &'static str {
        if self.fahrenheit {
            "°F"
        } else {
            "°C"
        }
    }
    pub fn mass_label(self) -> &'static str {
        if self.ounces {
            "oz"
        } else {
            "g"
        }
    }
    pub fn temperature(self, c: f64) -> f64 {
        if self.fahrenheit {
            c * 1.8 + 32.
        } else {
            c
        }
    }
    pub fn celsius(self, display: f64) -> f64 {
        if self.fahrenheit {
            (display - 32.) / 1.8
        } else {
            display
        }
    }
    pub fn weight(self, g: f64) -> f64 {
        if self.ounces {
            g / 28.349523125
        } else {
            g
        }
    }
    pub fn grams(self, display: f64) -> f64 {
        if self.ounces {
            display * 28.349523125
        } else {
            display
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Roast {
    pub version: u8,
    #[serde(default)]
    pub units: Units,
    pub rows: Vec<Row>,
    pub current: usize,
    pub running_since_ms: Option<f64>,
    pub stopped: (u32, u32),
    pub roasted_mass: Option<f64>,
    pub bean_temp: Option<f64>,
}

impl Default for Roast {
    fn default() -> Self {
        let mut rows = vec![Row::default(); 40];
        rows[0].power = Some(0);
        rows[0].seconds = Some(0);
        rows[0].interval = Some(0);
        for (index, row) in rows.iter_mut().enumerate().take(15).skip(1) {
            let (power, seconds) = match index {
                1..=4 => (300, 60),
                5 | 7 => (800, 30),
                _ => (600, 40),
            };
            row.power = Some(power);
            row.seconds = Some(seconds);
        }
        Self {
            version: 1,
            units: Units::default(),
            rows,
            current: 0,
            running_since_ms: None,
            stopped: (0, 0),
            roasted_mass: None,
            bean_temp: None,
        }
    }
}

impl Roast {
    pub fn next(&self) -> Option<usize> {
        (self.current + 1..self.rows.len()).find(|&i| !self.rows[i].invalid)
    }

    pub fn clocks(&self, now: f64) -> (u32, u32) {
        let Some(start) = self.running_since_ms else {
            return self.stopped;
        };
        let elapsed = ((now - start).max(0.0) / 1000.0) as u32;
        let heat = elapsed.min(self.rows[self.current].seconds.unwrap_or(0));
        (heat, elapsed - heat)
    }

    /// Completed rows contain actual times. Only the running row needs live clocks.
    pub fn totals(&self, live: (u32, u32)) -> (u64, u64, u128) {
        let mut heat = 0;
        let mut elapsed = 0;
        let mut energy = 0;
        for (i, row) in self.rows.iter().enumerate().take(self.current + 1).skip(1) {
            if row.invalid || row.skipped {
                continue;
            }
            let (seconds, interval) = if i == self.current && self.running_since_ms.is_some() {
                live
            } else {
                (
                    row.seconds.unwrap_or_default(),
                    row.interval.unwrap_or_default(),
                )
            };
            heat += u64::from(seconds);
            elapsed += u64::from(seconds) + u64::from(interval);
            energy += u128::from(row.power.unwrap_or_default()) * u128::from(seconds);
        }
        (heat, elapsed, energy)
    }

    pub fn edit_seconds(&mut self, index: usize, value: Option<u32>, now: f64) {
        if index == self.current && self.running_since_ms.is_some() {
            let (heat, interval) = self.clocks(now);
            let old = self.rows[index].seconds.unwrap_or(0);
            let new = value.unwrap_or(0);
            // Additional notes ex-2 uses the interval counter as the new
            // irradiation reading when it lies below the increased target.
            if heat == old && new > old && new > interval {
                self.running_since_ms = Some(now - f64::from(interval) * 1000.0);
            }
        }
        self.rows[index].seconds = value;
    }

    fn plan(&self, index: usize) -> (Option<u32>, Option<u32>) {
        let previous = self.rows[..index].iter().rfind(|row| !row.invalid);
        let row = &self.rows[index];
        (
            row.power.or_else(|| previous.and_then(|p| p.power)),
            row.seconds.or_else(|| previous.and_then(|p| p.seconds)),
        )
    }

    pub fn stop(&mut self, now: f64) {
        if self.running_since_ms.is_some() {
            self.stopped = self.clocks(now);
            self.rows[self.current].interval = Some(self.stopped.1);
            // Ending during irradiation records the actual time spent in this row.
            self.rows[self.current].seconds = Some(self.stopped.0);
            self.running_since_ms = None;
        }
    }

    pub fn advance(&mut self, now: f64) -> Result<(), &'static str> {
        let next = self
            .next()
            .ok_or("No more valid rows. Add rows or finish this roast.")?;
        // Inherit the planned settings before committing an early stop.
        let (power, seconds) = self.plan(next);
        if seconds.unwrap_or(0) == 0 || power.unwrap_or(0) == 0 {
            return Err("Set power and microwave seconds in the next step.");
        }
        self.stop(now);
        self.rows[next].power = power;
        self.rows[next].seconds = seconds;
        for row in &mut self.rows[self.current + 1..next] {
            row.skipped = true;
        }
        self.current = next;
        self.running_since_ms = Some(now);
        self.stopped = (0, 0);
        if let Some(upcoming) = self.next() {
            (self.rows[upcoming].power, self.rows[upcoming].seconds) = self.plan(upcoming);
        }
        Ok(())
    }

    pub fn toggle(&mut self, index: usize, now: f64) {
        if index == self.current && !self.rows[index].invalid {
            self.stop(now);
        }
        self.rows[index].invalid = !self.rows[index].invalid;
    }

    pub fn turning(&self) -> Option<usize> {
        let mut last = None;
        let mut shrank = false;
        for (i, row) in self.rows.iter().enumerate() {
            if row.invalid {
                continue;
            }
            let Some(volume) = row.volume else { continue };
            if let Some(prior) = last {
                if volume > prior && shrank {
                    return Some(i);
                }
                if volume < prior {
                    shrank = true;
                }
            }
            last = Some(volume);
        }
        None
    }

    pub fn restore(json: &str) -> Option<Self> {
        let roast: Self = serde_json::from_str(json).ok()?;
        (roast.version == 1
            && (2..=MAX_ROWS).contains(&roast.rows.len())
            && roast.current < roast.rows.len()
            && (roast.running_since_ms.is_none()
                || (roast.current > 0 && !roast.rows[roast.current].invalid)))
            .then_some(roast)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_follow_seconds_interval_stop_and_resume() {
        let mut r = Roast::default();
        assert_eq!(r.totals(r.clocks(0.)), (0, 0, 0));
        r.advance(0.).unwrap();
        for t in 0..=60u64 {
            assert_eq!(
                r.totals(r.clocks(t as f64 * 1000.)),
                (t, t, 300 * u128::from(t))
            );
        }
        assert_eq!(r.totals(r.clocks(84000.)), (60, 84, 18000));
        r.rows[2].power = Some(600);
        r.advance(84000.).unwrap();
        r.stop(99000.);
        let mut r = Roast::restore(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(r.totals(r.clocks(200000.)), (75, 99, 27000));
        r.advance(200000.).unwrap();
        assert_eq!(r.totals(r.clocks(201000.)), (76, 100, 27300));
    }

    #[test]
    fn corrections_and_skipped_plans_survive_edits() {
        let mut r = Roast::default();
        r.toggle(1, 0.);
        r.advance(0.).unwrap();
        r.toggle(1, 0.);
        r.edit_seconds(2, Some(20), 25000.);
        assert_eq!(r.totals(r.clocks(25000.)), (20, 25, 6000));
        r.edit_seconds(2, Some(30), 46000.);
        assert_eq!(r.totals(r.clocks(46000.)), (26, 26, 7800));
        r.stop(47000.);
        r.rows[2].power = Some(600);
        r.rows[2].seconds = Some(15);
        r.rows[2].interval = Some(27);
        assert_eq!(r.totals(r.clocks(48000.)), (15, 42, 9000));
        r.toggle(2, 48000.);
        assert_eq!(r.totals(r.clocks(49000.)), (0, 0, 0));
        r.toggle(2, 49000.);
        assert_eq!(r.totals(r.clocks(50000.)), (15, 42, 9000));
    }

    #[test]
    fn counters_follow_time_map_then_rebase_as_in_additional_notes() {
        let mut r = Roast::default();
        r.advance(1000.).unwrap();
        assert_eq!(r.clocks(53000.), (52, 0));
        assert_eq!(r.clocks(77000.), (60, 16));
        r.advance(85000.).unwrap();
        assert_eq!(r.rows[1].interval, Some(24));
        assert_eq!(r.clocks(87000.), (2, 0));
        r.edit_seconds(2, Some(20), 110000.);
        assert_eq!(r.clocks(110000.), (20, 5));
        r.edit_seconds(2, Some(30), 131000.);
        assert_eq!(r.clocks(131000.), (26, 0));
        assert_eq!(r.clocks(137000.), (30, 2));
    }

    #[test]
    fn blank_fields_inherit_skip_invalid_finish_and_resume() {
        let mut r = Roast::default();
        r.current = 13;
        r.rows[15].seconds = Some(30);
        r.advance(0.).unwrap();
        assert_eq!(r.rows[15].power, Some(600));
        assert_eq!(r.rows[15].seconds, Some(30));
        r.toggle(15, 1.);
        r.advance(69000.).unwrap();
        assert_eq!(r.current, 16);
        assert_eq!(r.rows[14].interval, Some(29));
        r.stop(112000.);
        assert_eq!(r.clocks(300000.), (40, 3));
        r.advance(311000.).unwrap();
        assert_eq!((r.current, r.clocks(312000.)), (17, (1, 0)));
    }

    #[test]
    fn alternate_units_round_trip_in_metric_storage() {
        let u = Units {
            fahrenheit: true,
            ounces: true,
        };
        assert_eq!(u.temp_label(), "°F");
        assert_eq!(u.mass_label(), "oz");
        assert!((u.celsius(u.temperature(26.7)) - 26.7).abs() < 0.000001);
        assert!((u.grams(u.weight(454.3)) - 454.3).abs() < 0.000001);
    }

    #[test]
    fn historical_edits_and_validity_change_turning_point() {
        let mut r = Roast::default();
        for (row, v) in r.rows.iter_mut().zip([300., 275., 275., 287.5, 300.]) {
            row.volume = Some(v);
        }
        assert_eq!(r.turning(), Some(3));
        r.toggle(3, 0.);
        assert_eq!(r.turning(), Some(4));
        r.rows[0].volume = Some(260.);
        assert_eq!(r.turning(), None);
        r.rows[2].note = "単ハゼ ☕".into();
        assert_eq!(
            Roast::restore(&serde_json::to_string(&r).unwrap())
                .unwrap()
                .rows[2]
                .note,
            "単ハゼ ☕"
        );
    }
}
