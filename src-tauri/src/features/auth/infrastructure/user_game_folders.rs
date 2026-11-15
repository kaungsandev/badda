use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::core::error::AppError;
use crate::core::ids::UserId;
use crate::core::result::AppResult;

use crate::features::auth::domain::GameFolderStore;

/// Directory, inside the application data directory, that holds every
/// account folder.
const USERS_DIRECTORY: &str = "users";

/// Filesystem adapter for the per-account game folder (ADR 0007).
///
/// A folder is named after the account UUID only: no username, therefore no
/// sanitising and no collision on any OS. Game data is written here by future
/// features; this adapter only creates and removes the container.
pub struct UserGameFolders {
    root: PathBuf,
}

impl UserGameFolders {
    pub fn new(app_data_dir: &Path) -> Self {
        Self {
            root: app_data_dir.join(USERS_DIRECTORY),
        }
    }

    fn path_for(&self, id: &UserId) -> PathBuf {
        self.root.join(id.as_str())
    }
}

impl GameFolderStore for UserGameFolders {
    fn create_for(&self, id: &UserId) -> AppResult<PathBuf> {
        let path = self.path_for(id);

        fs::create_dir_all(&path).map_err(|error| {
            tracing::error!(%error, "account game folder could not be created");
            AppError::GameFolderUnavailable
        })?;

        Ok(path)
    }

    fn remove_for(&self, id: &UserId) -> AppResult<()> {
        match fs::remove_dir_all(self.path_for(id)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => {
                tracing::error!(%error, "account game folder could not be removed");
                Err(AppError::GameFolderUnavailable)
            }
        }
    }
}
