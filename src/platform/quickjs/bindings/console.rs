use rquickjs::Function;

use super::super::QuickjsBindings;

pub(crate) fn console(
  js: &rquickjs::Ctx<'_>,
  bindings: &impl QuickjsBindings,
) -> rquickjs::Result<()> {
  let globals = js.globals();

  globals.set(
    "__console_log__",
    Function::new(js.clone(), {
      let bindings = bindings.clone();
      move |message: String| {
        bindings.console_log(&message);
      }
    })?
    .with_name("__console_log__")?,
  )?;

  globals.set(
    "__console_error__",
    Function::new(js.clone(), {
      let bindings = bindings.clone();
      move |message: String| {
        bindings.console_error(&message);
      }
    })?
    .with_name("__console_error__")?,
  )?;

  js.eval(include_str!("console.js"))
}
