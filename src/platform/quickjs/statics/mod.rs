/// `tsconfig.json` for editing workflow TypeScript under `<spark_home>`.
pub const TS_CONFIG: &str = include_str!("./tsconfig.json");
/// Declarations of the globals scripts get, referenced by [`TS_CONFIG`].
pub const TS_TYPES: &str = include_str!("./tstypes.d.ts");
