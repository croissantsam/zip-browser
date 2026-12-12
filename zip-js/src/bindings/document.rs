//! A read-only `document` binding.
//!
//! The document can change between evaluations, so the binding holds a slot
//! with the current pointer instead of a fixed pointer. Callbacks only run
//! while an evaluation has the slot set, and the slot is cleared before the
//! evaluation returns. A function saved for a later evaluation therefore sees
//! no document, not a dangling one.

use core::cell::Cell;
use core::ffi::c_void;
use core::ptr;

use zip_dom::Document;

/// The document visible to one evaluation.
pub(crate) struct DocumentSlot {
    current: Cell<*const Document>,
}

impl DocumentSlot {
    pub(crate) fn new() -> Self {
        Self {
            current: Cell::new(ptr::null()),
        }
    }

    /// Makes `document` visible to script callbacks.
    pub(crate) fn set(&self, document: &Document) {
        self.current.set(document);
    }

    /// Hides the document again.
    pub(crate) fn clear(&self) {
        self.current.set(ptr::null());
    }

    fn get(&self) -> Option<&Document> {
        let pointer = self.current.get();
        if pointer.is_null() {
            return None;
        }
        // SAFETY: `set` receives a document that outlives the evaluation, and
        // `clear` runs before that document can move or drop.
        Some(unsafe { &*pointer })
    }
}

/// Installs the `document` global and returns its handle.
///
/// `slot` must point to storage owned by the runtime. The pointer stays valid
/// until the isolate is dropped.
pub(crate) fn install(
    scope: &mut v8::PinScope,
    slot: *mut DocumentSlot,
) -> Option<v8::Global<v8::Object>> {
    let document = v8::Object::new(scope);
    let external = v8::External::new(scope, slot.cast::<c_void>());
    let function = v8::Function::builder(get_element_by_id)
        .data(external.into())
        .build(scope)?;
    let key = v8::String::new(scope, "getElementById")?;
    document.set(scope, key.into(), function.into());

    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "document")?;
    global.set(scope, key.into(), document.into());

    Some(v8::Global::new(scope, document))
}

/// Updates the `title` property before a script runs.
pub(crate) fn set_title(scope: &v8::PinScope, document: v8::Local<v8::Object>, title: &str) {
    let Some(key) = v8::String::new(scope, "title") else {
        return;
    };
    let Some(value) = v8::String::new(scope, title) else {
        return;
    };
    let _ = document.set(scope, key.into(), value.into());
}

/// Returns a snapshot element for `document.getElementById(id)`.
fn get_element_by_id(
    scope: &mut v8::PinScope,
    arguments: v8::FunctionCallbackArguments,
    mut return_value: v8::ReturnValue<v8::Value>,
) {
    return_value.set(v8::null(scope).into());
    if arguments.length() == 0 {
        return;
    }

    // Read the argument before touching the DOM; argument conversion can run
    // JavaScript.
    let id = arguments.get(0).to_rust_string_lossy(scope);

    let Ok(external) = v8::Local::<v8::External>::try_from(arguments.data()) else {
        return;
    };
    let pointer = external.value() as *const DocumentSlot;
    if pointer.is_null() {
        return;
    }
    // SAFETY: the runtime owns the slot for the whole isolate lifetime.
    let slot = unsafe { &*pointer };
    let Some(document) = slot.get() else {
        return;
    };
    let Some(node) = document.get_element_by_id(&id) else {
        return;
    };
    let Some(name) = document.tag_name(node) else {
        return;
    };

    let element = v8::Object::new(scope);
    set_property(scope, element, "id", &id);
    set_property(scope, element, "tagName", &name.to_ascii_uppercase());
    set_property(scope, element, "textContent", &document.text_content(node));
    return_value.set(element.into());
}

fn set_property(scope: &v8::PinScope, object: v8::Local<v8::Object>, name: &str, value: &str) {
    let Some(key) = v8::String::new(scope, name) else {
        return;
    };
    let Some(value) = v8::String::new(scope, value) else {
        return;
    };
    let _ = object.set(scope, key.into(), value.into());
}
