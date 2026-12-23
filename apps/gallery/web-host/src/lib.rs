//! Gallery WebAssembly host using the same browser bridge as generated NullUI apps.

#[path = "../../../../crates/nullui-cli/assets/hosts/web/src/delivery.rs"]
pub mod delivery;

#[cfg(target_arch = "wasm32")]
#[path = "../../../../crates/nullui-cli/assets/hosts/web/src/web.rs"]
mod web;

#[cfg(target_arch = "wasm32")]
pub use web::NullUIWebHost;
