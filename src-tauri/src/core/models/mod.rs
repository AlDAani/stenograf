//! Model catalog, local files and downloads. A model counts as installed when
//! `<dir>/<file_name>` exists with the catalog size: the download verified its
//! SHA-256 before renaming the `.part` file to that name.

mod catalog;
mod download;
mod fs;
mod store;

#[cfg(test)]
mod tests;

pub use catalog::{catalog, find, SELF_SWITCHING_MODEL};
pub use store::ModelStore;
