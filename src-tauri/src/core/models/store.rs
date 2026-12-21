use std::path::PathBuf;

use crate::core::error::AppResult;
use crate::core::types::{ModelInfo, ModelState};

use super::catalog::catalog;
use super::fs::remove_if_exists;

pub struct ModelStore {
    dir: PathBuf,
}

impl ModelStore {
    pub fn new(dir: PathBuf) -> AppResult<Self> {
        std::fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }

    pub fn path_of(&self, info: &ModelInfo) -> PathBuf {
        self.dir.join(&info.file_name)
    }

    pub fn is_installed(&self, info: &ModelInfo) -> bool {
        std::fs::metadata(self.path_of(info))
            .map(|m| m.is_file() && m.len() == info.size_bytes)
            .unwrap_or(false)
    }

    /// `downloading` stays empty: the caller that tracks downloads fills it in.
    pub fn states(&self) -> Vec<ModelState> {
        catalog()
            .into_iter()
            .map(|info| ModelState { installed: self.is_installed(&info), info, downloading: None })
            .collect()
    }

    pub fn delete(&self, info: &ModelInfo) -> AppResult<()> {
        remove_if_exists(&self.path_of(info))?;
        remove_if_exists(&self.part_path(info))?;
        Ok(())
    }

    pub(super) fn part_path(&self, info: &ModelInfo) -> PathBuf {
        self.dir.join(format!("{}.part", info.file_name))
    }
}
