#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod editor;
pub mod model;
#[cfg(target_arch = "wasm32")]
mod table;

#[cfg(target_arch = "wasm32")]
mod app {
    use super::{
        dom::*,
        editor::{self, Editor},
        model::Roast,
        table::{self, COLUMNS, WATTS},
    };
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    const KEY: &str = "microwave-roast-log.no2.v1";
    #[derive(Default)]
    struct App {
        roast: Roast,
        editor: Option<Editor>,
        saved: Option<String>,
    }
    thread_local! { static APP: RefCell<App> = RefCell::new(App::default()); }

    fn clock(s: u32) -> String {
        format!("{:02}:{:02}", s / 60, s % 60)
    }

    impl App {
        fn tick(&self) {
            let r = &self.roast;
            let (heat, rest) = r.clocks(now());
            set_text("heat", &clock(heat));
            set_text("rest", &clock(rest));
            let running = r.running_since_ms.is_some();
            let phase = if !running {
                if r.current == 0 {
                    "Ready"
                } else {
                    "Stopped"
                }
            } else if heat < r.rows[r.current].seconds.unwrap_or(0) {
                "Microwave"
            } else {
                "Interval"
            };
            set_text("phase", phase);
            let panel = el("app");
            if panel.attr("data-phase").as_deref() != Some(phase) {
                panel.set_attr("data-phase", phase);
            }
        }
        fn render(&self, follow: bool) {
            let r = &self.roast;
            set_text("temp-unit", &format!("({})", r.units.temp_label()));
            set_text("mass-unit", &format!("({})", r.units.mass_label()));
            el("rows").html(&table::rows(r));
            set_text("step", &format!("{:02}", r.current));
            set_text(
                "advance",
                if r.running_since_ms.is_some() {
                    "End & start step"
                } else {
                    "Start step"
                },
            );
            set_text("row-count", &format!("{} rows", r.rows.len()));
            if r.current > 0 {
                el("finish").remove_attr("disabled")
            } else {
                el("finish").set_attr("disabled", "")
            }
            if r.next().is_some() {
                el("advance").remove_attr("disabled")
            } else {
                el("advance").set_attr("disabled", "")
            }
            if follow {
                let height = el("r0").height() as usize;
                el("log-scroll").set_scroll_top((r.current.saturating_sub(3) * height) as f64);
            }
            self.tick();
        }
        fn persist(&mut self) {
            let serialized = serde_json::to_string(&self.roast).expect("session serialization");
            if let Ok(previous) = load(KEY) {
                if previous != self.saved {
                    set_text(
                        "saved",
                        "Another tab changed this log. Export your edits and reload.",
                    );
                    return;
                }
            }
            if save(KEY, &serialized).is_ok() {
                self.saved = Some(serialized);
                set_text("saved", "Saved in this browser");
            } else {
                set_text(
                    "saved",
                    "Browser storage unavailable. Export JSON to keep this log.",
                );
            }
        }
        fn open(&mut self, edit: Editor) {
            self.editor = Some(edit);
            editor::open(edit, &self.roast);
        }
        fn apply(&mut self, clear: bool) {
            let Some(edit) = self.editor else { return };
            if let Err(e) = editor::apply(edit, &mut self.roast, clear, now()) {
                el("edit-error").text(e);
                return;
            }
            self.editor = None;
            el("dialog").close();
            self.render(matches!(edit, Editor::New));
            self.persist();
            editor::return_focus(edit);
        }
        fn click(&mut self, e: Event) {
            let Some(button) = e.target().closest("[data-act]") else {
                return;
            };
            let action = button.attr("data-act").unwrap_or_default();
            let i = button
                .attr("data-i")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            let r = &mut self.roast;
            el("message").text("");
            match action.as_str() {
                "advance" => {
                    if let Err(e) = r.advance(now()) {
                        el("message").text(e);
                        return;
                    }
                    self.render(true);
                    self.persist();
                }
                "finish" => {
                    r.stop(now());
                    self.render(false);
                    self.persist();
                    self.open(Editor::Finish);
                }
                "toggle" => {
                    r.toggle(i, now());
                    self.render(false);
                    self.persist();
                }
                "more" | "less" => {
                    let old = r.rows[i].seconds.unwrap_or(0);
                    r.edit_seconds(
                        i,
                        Some(if action == "more" {
                            old.saturating_add(1)
                        } else {
                            old.saturating_sub(1)
                        }),
                        now(),
                    );
                    self.render(false);
                    self.persist();
                    el(&format!("c{i}-1")).focus();
                }
                "edit" => {
                    if let Some(j) = button.attr("data-j").and_then(|x| x.parse::<usize>().ok()) {
                        self.open(Editor::Cell(i, COLUMNS[j]));
                    }
                }
                "pick" => {
                    el("custom-watts").set_value("");
                    editor::wheel_pick(i);
                }
                "clear" => self.apply(true),
                "options" => self.open(Editor::Options),
                "new" => self.open(Editor::New),
                "close" => {
                    self.editor = None;
                    el("dialog").close();
                }
                "export" => {
                    let mut doc = serde_json::to_value(&self.roast).unwrap();
                    let turning = r_turns(&self.roast);
                    doc["volume_turning_steps"] = serde_json::json!(turning);
                    let json = serde_json::to_string_pretty(&doc).unwrap();
                    button.set_attr(
                        "href",
                        &format!("data:application/json;charset=utf-8,{}", encode(&json)),
                    );
                }
                _ => {}
            }
        }
    }

    fn r_turns(roast: &Roast) -> Vec<usize> {
        let detected = roast.turning();
        roast
            .rows
            .iter()
            .enumerate()
            .filter(|(i, r)| table::is_turn(r, *i, detected))
            .map(|(i, _)| i)
            .collect()
    }

    #[wasm_bindgen(start)]
    pub fn start() {
        el("app").html(include_str!("shell.html"));
        APP.with_borrow_mut(|app|{
            match load(KEY) {
                Ok(Some(json)) => {
                    match Roast::restore(&json) {
                        Some(r) => {app.roast=r;app.saved=Some(json);set_text("saved","Restored from this browser");}
                        None => {set_text("saved","Could not restore the saved log. Export this session to keep edits.");}
                    }

                }
                Ok(None)=>set_text("saved","New log"),
                Err(_)=>set_text("saved","Browser storage unavailable. Export JSON to keep this log."),
            }
            app.render(true);
        });
        on("click", |event| APP.with_borrow_mut(|a| a.click(event)));
        on("submit", |event| {
            event.prevent();
            APP.with_borrow_mut(|a| a.apply(false));
        });
        on("keydown", |e| {
            if e.target().attr("id").as_deref() != Some("wheel") {
                return;
            }
            let i = editor::wheel_index();
            let picked = match e.key().as_str() {
                "ArrowUp" => i.saturating_sub(1),
                "ArrowDown" => (i + 1).min(WATTS.len()),
                "Home" => 0,
                "End" => WATTS.len(),
                _ => return,
            };
            e.prevent();
            el("custom-watts").set_value("");
            editor::wheel_pick(picked);
        });
        let cb = Closure::wrap(Box::new(|| {
            APP.with_borrow(|a| a.tick());
            if by_id("wheel").is_some() && el("dialog").attr("open").is_some() {
                editor::wheel_sync();
            }
        }) as Box<dyn FnMut()>);
        interval(&cb, 200);
        cb.forget();
    }
}
