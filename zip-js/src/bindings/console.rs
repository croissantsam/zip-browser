//! The `console` binding.

use core::ffi::c_void;

use crate::console::ConsoleLines;

/// Installs `console.log`, `console.warn` and `console.error`.
///
/// `lines` must point to the buffer owned by the runtime. The pointer stays
/// valid until the isolate is dropped.
pub(crate) fn install(scope: &mut v8::PinScope, lines: *mut ConsoleLines) {
    let console: v8::Local<v8::Object> = v8::Object::new(scope);
    let external = v8::External::new(scope, lines.cast::<c_void>());
    let data: v8::Local<v8::Value> = external.into();

    install_line_writer(scope, console, "log", data);
    install_line_writer(scope, console, "warn", data);
    install_line_writer(scope, console, "error", data);

    let global = scope.get_current_context().global(scope);
    if let Some(key) = v8::String::new(scope, "console") {
        let _ = global.set(scope, key.into(), console.into());
    }
}

/// Adds one function that writes to the same bounded buffer.
fn install_line_writer(
    scope: &mut v8::PinScope,
    console: v8::Local<v8::Object>,
    name: &str,
    data: v8::Local<v8::Value>,
) {
    let Some(function) = v8::Function::builder(write_line).data(data).build(scope) else {
        return;
    };
    let Some(key) = v8::String::new(scope, name) else {
        return;
    };
    let _ = console.set(scope, key.into(), function.into());
}

/// Joins the arguments with spaces and appends the line.
fn write_line(
    scope: &mut v8::PinScope,
    arguments: v8::FunctionCallbackArguments,
    _return_value: v8::ReturnValue<v8::Value>,
) {
    let Ok(external) = v8::Local::<v8::External>::try_from(arguments.data()) else {
        return;
    };
    let pointer = external.value() as *mut ConsoleLines;
    if pointer.is_null() {
        return;
    }

    // Convert arguments first. Conversion can run JavaScript that re-enters
    // `console.log`, so no Rust mutable reference may be held across it.
    let mut line = String::new();
    for index in 0..arguments.length() {
        if index > 0 {
            line.push(' ');
        }
        line.push_str(&arguments.get(index).to_rust_string_lossy(scope));
    }

    // SAFETY: the runtime owns this allocation for the whole isolate lifetime,
    // and no reference to it is alive during the conversion loop above.
    let lines = unsafe { &mut *pointer };
    lines.push(line);
}
