use crate::model::{Roast, Row, Units};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Power,
    Seconds,
    Volume,
    Interval,
    Temp,
    Mass,
    Marks,
}
pub const COLUMNS: [Column; 7] = [
    Column::Power,
    Column::Seconds,
    Column::Volume,
    Column::Interval,
    Column::Temp,
    Column::Mass,
    Column::Marks,
];
pub const MARKS: &[&str] = &[
    "Uneven brown overall",
    "Single crack",
    "First crack started",
    "First crack peak",
    "Silent",
    "Second crack starting",
    "Second crack",
];
pub const WATTS: &[u32] = &[
    0, 100, 150, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200,
];

impl Column {
    pub fn title(self, units: Units) -> &'static str {
        match self {
            Self::Power => "Microwave power (W)",
            Self::Seconds => "Microwave time (s)",
            Self::Volume => "Bean volume (ml)",
            Self::Interval => "Interval (s)",
            Self::Temp => {
                if units.fahrenheit {
                    "Temperature (°F)"
                } else {
                    "Temperature (°C)"
                }
            }
            Self::Mass => {
                if units.ounces {
                    "Total mass (oz)"
                } else {
                    "Total mass (g)"
                }
            }
            Self::Marks => "Observation marks",
        }
    }

    pub fn value(self, row: &Row, units: Units) -> String {
        match self {
            Self::Power => value(row.power),
            Self::Seconds => value(row.seconds),
            Self::Volume => value(row.volume),
            Self::Interval => value(row.interval),
            Self::Temp => display_number(row.temp.map(|v| units.temperature(v))),
            Self::Mass => display_number(row.mass.map(|v| units.weight(v))),
            Self::Marks => String::new(),
        }
    }
}

pub fn display_number(n: Option<f64>) -> String {
    n.map(|v| {
        format!("{v:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    })
    .unwrap_or_default()
}
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn value<T: ToString>(v: Option<T>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}
pub fn is_turn(row: &Row, i: usize, detected: Option<usize>) -> bool {
    !row.invalid && row.turning_override.unwrap_or(detected == Some(i))
}

pub fn rows(r: &Roast) -> String {
    let mut html = String::new();
    let turning = r.turning();
    let next = r.next();
    let highlighted = if r.current == 0 {
        next
    } else {
        r.running_since_ms.map(|_| r.current)
    };
    let following = if r.current == 0 {
        next.and_then(|j| (j + 1..r.rows.len()).find(|&k| !r.rows[k].invalid))
    } else {
        next
    };
    for (i, row) in r.rows.iter().enumerate() {
        let progress = if row.invalid {
            "disabled"
        } else if row.skipped {
            "skipped"
        } else if i == r.current && r.running_since_ms.is_some() {
            "running"
        } else if i < r.current || (i == r.current && i != 0) {
            "completed"
        } else {
            "pending"
        };
        let class = if row.invalid {
            "invalid"
        } else if highlighted == Some(i) {
            "active"
        } else if following == Some(i) {
            "next"
        } else {
            ""
        };
        let validity = if row.invalid { "invalid" } else { "valid" };
        write!(html, r#"<tr id="r{i}" class="{class}" data-progress="{progress}"><th scope="row"><button data-act="toggle" data-i="{i}" aria-label="Step {i}, {validity}, {progress}, toggle validity" aria-pressed="{}" title="Toggle row validity"><i aria-hidden="true"></i>{i:02}</button></th>"#, !row.invalid).unwrap();
        for (j, col) in COLUMNS.into_iter().enumerate() {
            let display = if col == Column::Marks {
                let mut marks = Vec::new();
                if is_turn(row, i, turning) {
                    marks.push("VolTN".into());
                }
                marks.extend(row.marks.iter().map(|s| escape(s)));
                if !row.note.is_empty() {
                    marks.push(escape(&row.note));
                }
                marks.join(" · ")
            } else {
                col.value(row, r.units)
            };
            let display = if display.is_empty() {
                "<span class=blank>—</span>"
            } else {
                &display
            };
            write!(html, r#"<td><div class="cell"><button id="c{i}-{j}" class="edit" data-act="edit" data-i="{i}" data-j="{j}" aria-label="Step {i}, {}">{display}</button>"#, col.title(r.units)).unwrap();
            if col == Column::Seconds {
                write!(html, r#"<span class="spin"><button aria-label="Increase step {i} microwave time" data-act="more" data-i="{i}">▴</button><button aria-label="Decrease step {i} microwave time" data-act="less" data-i="{i}">▾</button></span>"#).unwrap();
            }
            html.push_str("</div></td>");
        }
        html.push_str("</tr>");
    }
    html
}
