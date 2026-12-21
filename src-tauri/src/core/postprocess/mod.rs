//! Clean-up of recognized text: the user's own replacements ("ViteSt" ->
//! "Vitest") and a conservative removal of Russian and English fillers.
//! Both are independent of the UI language.

mod fillers;
mod lexicon;
mod rebuild;
mod replacements;
#[cfg(test)]
mod tests;
mod tidy;
mod words;

pub use fillers::remove_fillers;
pub(crate) use fillers::{remove_fillers_in, FillerContext};
pub use replacements::{apply_replacements, apply_to_segments};
