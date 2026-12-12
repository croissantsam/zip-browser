//! One V8 isolate and its context.

use std::sync::OnceLock;

use zip_dom::Document;

use crate::bindings;
use crate::console::ConsoleLines;
use crate::value::{JsError, JsValue};

/// Initializes the V8 platform once per process, before the first isolate.
static V8_INIT: OnceLock<()> = OnceLock::new();

fn initialize_v8() {
    V8_INIT.get_or_init(|| {
        let platform = v8::new_default_platform(0, false).make_shared();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
    });
}

/// The JavaScript runtime of one page.
///
/// The runtime owns one isolate and one context. It is not `Send`: the page
/// uses it on the thread that owns the page.
pub struct JsRuntime {
    // Globals drop before the isolate that owns them. Binding storage drops
    // after the isolate, so V8 cannot call into freed memory during teardown.
    context: v8::Global<v8::Context>,
    document_object: Option<v8::Global<v8::Object>>,
    isolate: v8::OwnedIsolate,
    console: Box<ConsoleLines>,
    document: Box<bindings::document::DocumentSlot>,
}

impl JsRuntime {
    /// Creates an isolate and its context.
    pub fn new() -> Self {
        initialize_v8();

        let mut isolate = v8::Isolate::new(v8::CreateParams::default());
        let console = Box::new(ConsoleLines::new());
        let document = Box::new(bindings::document::DocumentSlot::new());
        let console_pointer = &*console as *const ConsoleLines as *mut ConsoleLines;
        let document_pointer = &*document as *const bindings::document::DocumentSlot as *mut _;

        let (context, document_object) = {
            v8::scope!(let scope, &mut isolate);
            let context = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, context);

            bindings::console::install(scope, console_pointer);
            let document_object = bindings::document::install(scope, document_pointer);

            (v8::Global::new(scope, context), document_object)
        };

        // SAFETY: the isolate was entered by `Isolate::new`. The runtime
        // enters it only for the duration of one call.
        unsafe { isolate.exit() };

        Self {
            context,
            document_object,
            console,
            document,
            isolate,
        }
    }

    /// Compiles and runs one script in the page's context.
    ///
    /// The script sees `document` as it is at the start of the call. The
    /// binding is read-only; scripts cannot mutate the DOM yet.
    pub fn evaluate(&mut self, document: &Document, source: &str) -> Result<JsValue, JsError> {
        let title = document.title();
        self.document.set(document);

        let _entry = IsolateEntry::new(&mut self.isolate);
        let result = {
            v8::scope_with_context!(let scope, &mut self.isolate, &self.context);
            if let Some(object) = &self.document_object {
                let object = v8::Local::new(scope, object);
                bindings::document::set_title(scope, object, &title);
            }
            run_script(scope, source)
        };
        self.document.clear();
        result
    }

    /// Returns the retained `console` output, oldest first.
    pub fn console_lines(&self) -> impl Iterator<Item = &str> {
        self.console.lines()
    }
}

impl Default for JsRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for JsRuntime {
    fn drop(&mut self) {
        // `OwnedIsolate` must be current when it drops. The runtime keeps the
        // isolate exited between calls, so enter it for the field drop, which
        // exits it again and restores the previous isolate.
        // SAFETY: only this thread touches the isolate, and no scope is open.
        unsafe { self.isolate.enter() };
    }
}

/// Enters the isolate for one call and exits it on drop, including on panic.
struct IsolateEntry {
    isolate: *mut v8::OwnedIsolate,
}

impl IsolateEntry {
    fn new(isolate: &mut v8::OwnedIsolate) -> Self {
        // SAFETY: the runtime is not entered elsewhere on this thread.
        unsafe { isolate.enter() };
        Self { isolate }
    }
}

impl Drop for IsolateEntry {
    fn drop(&mut self) {
        // SAFETY: `new` entered this isolate and no other isolate is entered
        // before the guard drops. All scopes have dropped by then.
        unsafe { (*self.isolate).exit() };
    }
}

/// Runs a script inside a scope that catches JavaScript exceptions.
fn run_script(scope: &mut v8::PinScope, source: &str) -> Result<JsValue, JsError> {
    v8::tc_scope!(let scope, scope);

    let Some(source) = v8::String::new(scope, source) else {
        return Err(JsError::new("script exceeds the V8 string limit"));
    };

    let Some(script) = v8::Script::compile(scope, source, None) else {
        let mut error = JsError::new("script compilation failed");
        if let Some(message) = scope.message() {
            let text = message.get(scope).to_rust_string_lossy(scope);
            error = JsError::with_line(text, message.get_line_number(scope));
        } else if let Some(exception) = scope.exception() {
            error = JsError::new(exception.to_rust_string_lossy(scope));
        }
        return Err(error);
    };

    let Some(value) = script.run(scope) else {
        let mut error = JsError::new("script execution failed");
        if let Some(message) = scope.message() {
            let text = message.get(scope).to_rust_string_lossy(scope);
            error = JsError::with_line(text, message.get_line_number(scope));
        } else if let Some(exception) = scope.exception() {
            error = JsError::new(exception.to_rust_string_lossy(scope));
        }
        return Err(error);
    };

    Ok(to_js_value(scope, value))
}

/// Converts a primitive. Objects stay inside the isolate.
fn to_js_value(scope: &v8::PinScope, value: v8::Local<v8::Value>) -> JsValue {
    if value.is_undefined() {
        JsValue::Undefined
    } else if value.is_null() {
        JsValue::Null
    } else if value.is_boolean() {
        JsValue::Boolean(value.boolean_value(scope))
    } else if value.is_number() {
        value
            .number_value(scope)
            .map_or(JsValue::Other, JsValue::Number)
    } else if value.is_string() {
        JsValue::String(value.to_rust_string_lossy(scope))
    } else {
        JsValue::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip_dom::Document;

    fn sample_document() -> Document {
        let mut document = Document::new();
        let body = document.create_element("body");
        let paragraph = document.create_element("p");
        document.append_child(document.root(), body);
        document.append_child(body, paragraph);
        document.set_attribute(paragraph, "id", "greeting");
        let text = document.create_text("Hello");
        document.append_child(paragraph, text);
        document
    }

    #[test]
    fn evaluates_a_primitive() {
        let mut runtime = JsRuntime::new();
        let document = Document::new();

        let value = runtime.evaluate(&document, "6 * 7").expect("script runs");

        assert_eq!(value, JsValue::Number(42.0));
    }

    #[test]
    fn isolates_do_not_share_globals() {
        let document = Document::new();
        let mut first = JsRuntime::new();
        let mut second = JsRuntime::new();

        first
            .evaluate(&document, "var shared = 1;")
            .expect("first script");
        let value = second
            .evaluate(&document, "typeof shared")
            .expect("second script");

        assert_eq!(value, JsValue::String(String::from("undefined")));
    }

    #[test]
    fn isolates_can_be_dropped_out_of_creation_order() {
        let first = JsRuntime::new();
        let second = JsRuntime::new();

        drop(first);
        drop(second);
    }

    #[test]
    fn reports_a_syntax_error() {
        let mut runtime = JsRuntime::new();
        let document = Document::new();

        let error = runtime
            .evaluate(&document, "let = ;")
            .expect_err("script must fail");

        assert!(!error.message().is_empty());
        assert_eq!(error.line(), Some(1));
    }

    #[test]
    fn document_binding_reads_the_current_document() {
        let mut runtime = JsRuntime::new();
        let document = sample_document();

        let value = runtime
            .evaluate(&document, "document.getElementById('greeting').textContent")
            .expect("script runs");

        assert_eq!(value, JsValue::String(String::from("Hello")));
    }

    #[test]
    fn document_binding_is_cleared_between_evaluations() {
        let mut runtime = JsRuntime::new();
        let document = sample_document();

        runtime
            .evaluate(&document, "var lookup = document.getElementById;")
            .expect("first script");
        let value = runtime
            .evaluate(&Document::new(), "lookup('greeting')")
            .expect("second script");

        assert_eq!(value, JsValue::Null);
    }

    #[test]
    fn console_output_is_retained() {
        let mut runtime = JsRuntime::new();
        let document = Document::new();

        runtime
            .evaluate(&document, "console.log('a', 2); console.warn('b');")
            .expect("script runs");

        let lines: Vec<&str> = runtime.console_lines().collect();
        assert_eq!(lines, ["a 2", "b"]);
    }
}
