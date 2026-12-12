//! WebDriver script execution helpers.
//!
//! WebDriver runs the script as a function body. The generated source wraps
//! the body in a function and applies the arguments array. The result is
//! serialized with `JSON.stringify` in the page, so no V8 handle leaves the
//! page runtime.

use serde_json::Value;
use zip_js::JsValue;

use crate::error::WebDriverError;

/// Returns the source that runs a synchronous script with `args`.
pub fn sync_source(script: &str, args: &[Value]) -> Result<String, WebDriverError> {
    let args = arguments_json(args)?;
    Ok(format!(
        "JSON.stringify((function () {{\n{script}\n}}).apply(undefined, {args}))"
    ))
}

/// Returns the source that runs an asynchronous script with `args`.
///
/// The final argument is a callback. WebDriver waits for that callback; Zip
/// has no event loop yet, so the callback must run during the script. When it
/// does not, the script throws and the command reports a JavaScript error.
pub fn async_source(script: &str, args: &[Value]) -> Result<String, WebDriverError> {
    let args = arguments_json(args)?;
    Ok(format!(
        "(function () {{\n\
         var __zip_called = false;\n\
         var __zip_value;\n\
         var __zip_args = {args};\n\
         __zip_args.push(function (value) {{ __zip_called = true; __zip_value = JSON.stringify(value); }});\n\
         (function () {{\n\
         {script}\n\
         }}).apply(undefined, __zip_args);\n\
         if (!__zip_called) {{ throw new Error('async script did not call its callback'); }}\n\
         return __zip_value;\n\
         }})()"
    ))
}

/// Converts the script result into the WebDriver JSON value.
///
/// The page serializes with `JSON.stringify`, so a string result holds JSON
/// text. `undefined`, `null` and non-finite numbers become `null`.
pub fn result_to_json(value: JsValue) -> Result<Value, WebDriverError> {
    match value {
        JsValue::Undefined | JsValue::Null => Ok(Value::Null),
        JsValue::Boolean(value) => Ok(Value::Bool(value)),
        JsValue::Number(number) => {
            Ok(serde_json::Number::from_f64(number).map_or(Value::Null, Value::Number))
        }
        JsValue::String(text) => serde_json::from_str(&text).map_err(|error| {
            WebDriverError::javascript_error(format!("script returned invalid JSON: {error}"))
        }),
        JsValue::Other => Err(WebDriverError::javascript_error(
            "script returned a value that cannot be serialized",
        )),
    }
}

fn arguments_json(args: &[Value]) -> Result<String, WebDriverError> {
    serde_json::to_string(args).map_err(|error| WebDriverError::invalid_argument(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sync_source_embeds_arguments_and_the_body() {
        let source = sync_source("return 1;", &[Value::from(2), Value::from(3)]).expect("source");

        assert!(source.contains("[2,3]"));
        assert!(source.contains("return 1;"));
        assert!(source.contains("JSON.stringify"));
    }

    #[test]
    fn async_source_adds_a_callback() {
        let source = async_source("return 1;", &[]).expect("source");

        assert!(source.contains("__zip_args.push"));
        assert!(source.contains("__zip_called"));
    }

    #[test]
    fn json_results_are_parsed() {
        assert_eq!(
            result_to_json(JsValue::Number(5.0)).expect("value"),
            json!(5.0)
        );
        assert_eq!(
            result_to_json(JsValue::String(String::from(r#"[1,"a"]"#))).expect("value"),
            json!([1, "a"])
        );
        assert_eq!(
            result_to_json(JsValue::Undefined).expect("value"),
            Value::Null
        );
    }

    #[test]
    fn invalid_json_is_a_javascript_error() {
        let error =
            result_to_json(JsValue::String(String::from("not json"))).expect_err("must fail");

        assert_eq!(error.error, "javascript error");
    }
}
