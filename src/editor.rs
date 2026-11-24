use crate::dom::*;
use crate::model::{Roast, Row, MAX_ROWS};
use crate::table::{display_number, escape, value, Column, COLUMNS, MARKS, WATTS};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub enum Editor {
    Cell(usize, Column),
    Finish,
    Options,
    New,
}
const APPLY: &str =
    "<button type='button' data-act='close'>Cancel</button><button class='primary'>Apply</button>";

pub fn open(editor: Editor, roast: &Roast) {
    let (title, fields, actions) = match editor {
        Editor::Cell(i, c) => {
            let row = &roast.rows[i];
            let text = c.value(row,roast.units);
            let fields = match c {
                Column::Power => power_field(row),
                Column::Marks => marks_field(roast, i),
                _ => format!(r#"<label>New value<input id="number" type="number" step="{}" inputmode="{}" placeholder="{}" aria-label="New value"></label><small>Current value: {}</small>"#,
                    if matches!(c,Column::Seconds|Column::Interval) {"1"} else {"any"},
                    if matches!(c,Column::Seconds|Column::Interval) {"numeric"} else {"decimal"},
                    text, if text.is_empty() {"Unobserved"} else {&text}),
            };
            let actions = if c == Column::Marks { APPLY.into() } else { format!("<button type='button' data-act='clear'>Clear</button>{APPLY}") };
            (format!("Step {i:02} · {}", c.title(roast.units)), fields, actions)
        }
        Editor::Finish => ("Finish roasting".into(), format!(r#"<button type="submit" class="finish-symbol primary">Finish</button><label>Roasted bean weight ({})<input id="final-mass" type="number" min="0" step="any" inputmode="decimal" value="{}"></label><label>Bean temperature ({})<input id="final-temp" type="number" step="any" inputmode="decimal" value="{}"></label>"#, roast.units.mass_label(),display_number(roast.roasted_mass.map(|x|roast.units.weight(x))),roast.units.temp_label(),display_number(roast.bean_temp.map(|x|roast.units.temperature(x)))), String::new()),
        Editor::Options => ("Log options".into(),format!("<label>Total rows (including step 00)<input id='capacity' type='number' min='{}' max='{MAX_ROWS}' value='{}'></label><small>Rows can be added up to {MAX_ROWS}.</small><label class='check'><input id='use-f' type='checkbox' {}>Temperature in °F</label><label class='check'><input id='use-oz' type='checkbox' {}>Weight in oz</label>",roast.rows.len(),roast.rows.len(),if roast.units.fahrenheit {"checked"} else {""},if roast.units.ounces {"checked"} else {""}), format!("{}{APPLY}",if roast.running_since_ms.is_none() {"<button type='button' data-act='new'>New roast…</button>"} else {""})),
        Editor::New => ("Start a new log?".into(),"Export this log first if you want to keep a copy. A new log replaces the saved session in this browser.".into(),"<button type='button' data-act='close'>Cancel</button><button class='primary'>Create new log</button>".into()),
    };
    el("edit-title").text(&title);
    el("fields").html(&fields);
    el("actions").html(&actions);
    el("edit-error").text("");
    let dialog = el("dialog");
    if dialog.attr("open").is_none() {
        dialog.show();
    }
    match editor {
        Editor::Cell(i, Column::Power) => {
            let choice = roast.rows[i]
                .power
                .and_then(|w| WATTS.iter().position(|&v| v == w))
                .map_or(0, |j| j + 1);
            wheel_pick(choice);
            el("wheel").focus();
        }
        Editor::Cell(_, Column::Marks) => el("turn-mode").focus(),
        Editor::Cell(_, _) => el("number").focus(),
        Editor::Finish => el("final-mass").focus(),
        Editor::Options => el("capacity").focus(),
        Editor::New => {}
    }
}

fn power_field(row: &Row) -> String {
    let mut html = String::from(
        "<div id='wheel' class='wheel' role='listbox' aria-label='Microwave watts' tabindex='0'>",
    );
    for (i, label) in std::iter::once("Unset".into())
        .chain(WATTS.iter().map(|w| format!("{w} W")))
        .enumerate()
    {
        write!(html,"<button type='button' id='wheel-{i}' role='option' tabindex='-1' data-act='pick' data-i='{i}'>{label}</button>").unwrap();
    }
    html.push_str("</div><label>Other wattage (optional)<input id='custom-watts' type='number' min='0' step='1' inputmode='numeric' value='");
    if let Some(w) = row.power.filter(|w| !WATTS.contains(w)) {
        html.push_str(&w.to_string());
    }
    html.push_str("'></label>");
    html
}

pub fn wheel_index() -> usize {
    ((el("wheel").scroll_top() / f64::from(el("wheel-0").height().max(1))).round() as usize)
        .min(WATTS.len())
}
pub fn wheel_pick(index: usize) {
    let wheel = el("wheel");
    wheel.set_scroll_top((index * el("wheel-0").height() as usize) as f64);
    wheel_sync();
}
pub fn wheel_sync() {
    let index = wheel_index();
    el("wheel").set_attr("aria-activedescendant", &format!("wheel-{index}"));
    for i in 0..=WATTS.len() {
        let item = el(&format!("wheel-{i}"));
        let selected = if i == index { "true" } else { "false" };
        if item.attr("aria-selected").as_deref() != Some(selected) {
            item.set_attr("aria-selected", selected);
        }
    }
}

fn marks_field(roast: &Roast, i: usize) -> String {
    let row = &roast.rows[i];
    let mut html = String::from("<label>Volume turning point (VolTN)<select id='turn-mode'>");
    for (mode, label) in [
        (
            None,
            if roast.turning() == Some(i) {
                "Automatic · detected"
            } else {
                "Automatic"
            },
        ),
        (Some(true), "Mark this row"),
        (Some(false), "Exclude this mark"),
    ] {
        write!(
            html,
            "<option value='{}' {}>{label}</option>",
            value(mode),
            if row.turning_override == mode {
                "selected"
            } else {
                ""
            }
        )
        .unwrap();
    }
    html.push_str("</select></label><fieldset><legend>Observations</legend>");
    for (k, name) in MARKS.iter().enumerate() {
        write!(
            html,
            "<label class='check'><input id='mark-{k}' type='checkbox' {}>{name}</label>",
            if row.marks.iter().any(|m| m == name) {
                "checked"
            } else {
                ""
            }
        )
        .unwrap();
    }
    write!(
        html,
        "</fieldset><label>Observation note<textarea id='note' rows='2'>{}</textarea></label>",
        escape(&row.note)
    )
    .unwrap();
    html
}

fn decimal(raw: &str, negative: bool) -> Result<Option<f64>, &'static str> {
    if raw.is_empty() {
        return Ok(None);
    }
    let n: f64 = raw.parse().map_err(|_| "Enter a number.")?;
    if !n.is_finite() || (!negative && n < 0.) {
        return Err("Enter a valid measurement.");
    }
    Ok(Some(n))
}
fn integer(raw: &str) -> Result<Option<u32>, &'static str> {
    if raw.is_empty() {
        Ok(None)
    } else {
        raw.parse()
            .map(Some)
            .map_err(|_| "Enter a non-negative whole number.")
    }
}

pub fn apply(editor: Editor, roast: &mut Roast, clear: bool, now: f64) -> Result<(), &'static str> {
    match editor {
        Editor::Cell(i, Column::Power) => {
            let custom = el("custom-watts").value();
            roast.rows[i].power = if clear {
                None
            } else if !custom.is_empty() {
                integer(&custom)?
            } else {
                wheel_index().checked_sub(1).map(|j| WATTS[j])
            };
        }
        Editor::Cell(i, Column::Marks) => {
            let row = &mut roast.rows[i];
            row.turning_override = el("turn-mode").value().parse().ok();
            row.marks = MARKS
                .iter()
                .enumerate()
                .filter(|(k, _)| el(&format!("mark-{k}")).checked())
                .map(|(_, m)| (*m).into())
                .collect();
            row.note = el("note").value();
        }
        Editor::Cell(i, column) => {
            let input = el("number").value();
            if !clear && input.is_empty() {
                return Ok(());
            }
            let text = if clear { "" } else { &input };
            match column {
                Column::Seconds => roast.edit_seconds(i, integer(text)?, now),
                Column::Volume => roast.rows[i].volume = decimal(text, false)?,
                Column::Interval => roast.rows[i].interval = integer(text)?,
                Column::Temp => {
                    roast.rows[i].temp = decimal(text, true)?.map(|v| roast.units.celsius(v))
                }
                Column::Mass => {
                    roast.rows[i].mass = decimal(text, false)?.map(|v| roast.units.grams(v))
                }
                _ => unreachable!(),
            }
        }
        Editor::Options => {
            let size = el("capacity")
                .value()
                .parse()
                .map_err(|_| "Enter a row count.")?;
            if !(roast.rows.len()..=MAX_ROWS).contains(&size) {
                return Err("Choose a count from the current size to 100.");
            }
            roast.rows.resize_with(size, Row::default);
            roast.units.fahrenheit = el("use-f").checked();
            roast.units.ounces = el("use-oz").checked();
        }
        Editor::Finish => {
            let weight = decimal(&el("final-mass").value(), false)?;
            let temp = decimal(&el("final-temp").value(), true)?;
            if el("final-mass").value()
                != display_number(roast.roasted_mass.map(|v| roast.units.weight(v)))
            {
                roast.roasted_mass = weight.map(|x| roast.units.grams(x));
            }
            if el("final-temp").value()
                != display_number(roast.bean_temp.map(|v| roast.units.temperature(v)))
            {
                roast.bean_temp = temp.map(|x| roast.units.celsius(x));
            }
        }
        Editor::New => *roast = Roast::default(),
    }
    Ok(())
}

pub fn return_focus(editor: Editor) {
    if let Editor::Cell(i, column) = editor {
        if let Some(j) = COLUMNS.iter().position(|&c| c == column) {
            el(&format!("c{i}-{j}")).focus();
        }
    }
}
