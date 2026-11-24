//! Narrow browser bindings. wasm-bindgen generates the JavaScript bridge.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub type Element;
    #[wasm_bindgen(method, setter, js_name = innerHTML)]
    pub fn html(this: &Element, value: &str);
    #[wasm_bindgen(method, setter, js_name = textContent)]
    pub fn text(this: &Element, value: &str);
    #[wasm_bindgen(method, getter, js_name = textContent)]
    pub fn content(this: &Element) -> String;
    #[wasm_bindgen(method, getter)]
    pub fn value(this: &Element) -> String;
    #[wasm_bindgen(method, setter, js_name = value)]
    pub fn set_value(this: &Element, value: &str);
    #[wasm_bindgen(method, getter)]
    pub fn checked(this: &Element) -> bool;
    #[wasm_bindgen(method, getter, js_name = scrollTop)]
    pub fn scroll_top(this: &Element) -> f64;
    #[wasm_bindgen(method, setter, js_name = scrollTop)]
    pub fn set_scroll_top(this: &Element, position: f64);
    #[wasm_bindgen(method, getter, js_name = offsetHeight)]
    pub fn height(this: &Element) -> i32;
    #[wasm_bindgen(method, js_name = getAttribute)]
    pub fn attr(this: &Element, name: &str) -> Option<String>;
    #[wasm_bindgen(method, js_name = setAttribute)]
    pub fn set_attr(this: &Element, name: &str, value: &str);
    #[wasm_bindgen(method, js_name = removeAttribute)]
    pub fn remove_attr(this: &Element, name: &str);
    #[wasm_bindgen(method)]
    pub fn closest(this: &Element, selector: &str) -> Option<Element>;
    #[wasm_bindgen(method)]
    pub fn focus(this: &Element);
    #[wasm_bindgen(method, js_name = showModal)]
    pub fn show(this: &Element);
    #[wasm_bindgen(method)]
    pub fn close(this: &Element);
    pub type Event;
    #[wasm_bindgen(method, getter)]
    pub fn target(this: &Event) -> Element;
    #[wasm_bindgen(method, getter)]
    pub fn key(this: &Event) -> String;
    #[wasm_bindgen(method, js_name = preventDefault)]
    pub fn prevent(this: &Event);

    #[wasm_bindgen(js_namespace = document, js_name = getElementById)]
    pub fn by_id(id: &str) -> Option<Element>;
    #[wasm_bindgen(js_namespace = document, js_name = addEventListener)]
    pub fn listen(event: &str, callback: &Closure<dyn FnMut(Event)>);
    #[wasm_bindgen(js_namespace = window, js_name = setInterval)]
    pub fn interval(callback: &Closure<dyn FnMut()>, millis: u32) -> i32;
    #[wasm_bindgen(js_namespace = Date, js_name = now)]
    pub fn now() -> f64;
    #[wasm_bindgen(catch, js_namespace = localStorage, js_name = getItem)]
    pub fn load(key: &str) -> Result<Option<String>, JsValue>;
    #[wasm_bindgen(catch, js_namespace = localStorage, js_name = setItem)]
    pub fn save(key: &str, value: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = encodeURIComponent)]
    pub fn encode(s: &str) -> String;
}

pub fn el(id: &str) -> Element {
    by_id(id).unwrap_or_else(|| panic!("Missing UI element: {id}"))
}
pub fn set_text(id: &str, value: &str) {
    let node = el(id);
    if node.content() != value {
        node.text(value);
    }
}
pub fn on(name: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::wrap(Box::new(f) as Box<dyn FnMut(Event)>);
    listen(name, &cb);
    cb.forget();
}
