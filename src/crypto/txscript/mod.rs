pub mod builder;
// `OpZkPrecompile` is deprecated upstream, mirroring the WASM SDK's `Opcodes`
// enum; the Python enum keeps the variant, so its conversions still name it.
#[allow(deprecated)]
pub mod opcodes;
