use crate::error::IntoPyResult;
use kaspa_database::prelude::StoreError;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::*;
use thiserror::Error as ThisError;

/// Errors raised while opening or reading a kaspad consensus database.
///
/// rusty-kaspa has no single error type covering both opening a database
/// and reading its stores, so this enum plays the role of the native error
/// for `py_error_map!`.
#[derive(ThisError, Debug)]
pub enum NativeError {
    #[error("key {0} not found in store")]
    KeyNotFound(String),

    #[error(transparent)]
    Store(StoreError),

    #[error("{0}")]
    Open(String),

    #[error("{0}")]
    OpenFdBudget(String),

    #[error(
        "database version {found} does not match version {expected} supported by this SDK release"
    )]
    VersionMismatch { found: u32, expected: u32 },

    #[error("{0}")]
    NotInitialized(String),

    #[error("consensus storage is closed")]
    Closed,

    #[error("consensus storage is not a secondary connection")]
    NotSecondary,
}

impl From<StoreError> for NativeError {
    fn from(err: StoreError) -> Self {
        match err {
            StoreError::KeyNotFound(key) => NativeError::KeyNotFound(key.to_string()),
            err => NativeError::Store(err),
        }
    }
}

pub struct Error(NativeError);

impl From<NativeError> for Error {
    fn from(err: NativeError) -> Self {
        Error(err)
    }
}

impl<T> IntoPyResult<T> for std::result::Result<T, NativeError> {
    fn into_py_result(self) -> PyResult<T> {
        self.map_err(|e| PyErr::from(Error(e)))
    }
}

impl<T> IntoPyResult<T> for std::result::Result<T, StoreError> {
    fn into_py_result(self) -> PyResult<T> {
        self.map_err(|e| PyErr::from(Error(e.into())))
    }
}

crate::py_error_map! {
NativeError::KeyNotFound(_) => PyConsensusStorageKeyNotFoundError, "ConsensusStorageKeyNotFoundError";
NativeError::Store(_) => PyConsensusStorageStoreError, "ConsensusStorageStoreError";
(NativeError::Open(_) | NativeError::OpenFdBudget(_)) => PyConsensusStorageOpenError, "ConsensusStorageOpenError";
NativeError::VersionMismatch { .. } => PyConsensusStorageVersionMismatchError, "ConsensusStorageVersionMismatchError";
NativeError::NotInitialized(_) => PyConsensusStorageNotInitializedError, "ConsensusStorageNotInitializedError";
NativeError::Closed => PyConsensusStorageClosedError, "ConsensusStorageClosedError";
NativeError::NotSecondary => PyConsensusStorageNotSecondaryError, "ConsensusStorageNotSecondaryError";
}
