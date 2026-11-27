use std::path::Path;

use super::transform;

#[test]
fn strips_types() {
  let input = include_str!("./fixtures/basic_input.ts");
  let expected = include_str!("./fixtures/basic_output.js");

  assert_eq!(
    transform(input, Path::new("foo.ts")).as_deref(),
    Ok(expected)
  );
}

#[test]
fn removes_type_imports() {
  let input = include_str!("./fixtures/import_input.ts");
  let expected = include_str!("./fixtures/import_output.js");

  assert_eq!(
    transform(input, Path::new("foo.ts")).as_deref(),
    Ok(expected)
  );
}
