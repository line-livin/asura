#[cfg(feature = "asura")]
pub use crate::asura::asura::run;

#[cfg(not(feature = "asura"))]
pub fn run() {
    eprintln!("Feature 'asura' is not enabled");
}