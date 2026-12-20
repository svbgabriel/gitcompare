//! Persistência dos repositórios no `localStorage`.

use gloo_storage::{LocalStorage, Storage, errors::StorageError};

use crate::github::Repository;

const KEY: &str = "@Gitcompare:repositories";

/// Retorna erro se houver dados ilegíveis, para não serem sobrescritos.
pub fn load() -> Result<Vec<Repository>, StorageError> {
    match LocalStorage::get::<Vec<Repository>>(KEY) {
        Ok(mut repositories) => {
            let mut seen = std::collections::HashSet::new();
            repositories.retain(|repository| seen.insert(repository.id));
            Ok(repositories)
        }
        Err(StorageError::KeyNotFound(_)) => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

pub fn save(repositories: &[Repository]) -> Result<(), StorageError> {
    LocalStorage::set(KEY, repositories)
}
