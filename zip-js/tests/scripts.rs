//! Integration tests for script execution through the public runtime.

use zip_dom::Document;
use zip_js::{JsRuntime, JsValue};

#[test]
fn script_can_use_document_and_console() {
    let mut document = Document::new();
    let body = document.create_element("body");
    let heading = document.create_element("h1");
    document.append_child(document.root(), body);
    document.append_child(body, heading);
    document.set_attribute(heading, "id", "title");
    let text = document.create_text("Zip");
    document.append_child(heading, text);

    let mut runtime = JsRuntime::new();
    let value = runtime
        .evaluate(
            &document,
            "console.log(document.title); document.getElementById('title').tagName",
        )
        .expect("script runs");

    assert_eq!(value, JsValue::String(String::from("H1")));
    assert_eq!(runtime.console_lines().count(), 1);
}
