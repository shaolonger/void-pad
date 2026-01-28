//! Storage Layer - Phase 2 Implementation
//!
//! This module implements the vault file format, chunk management,
//! catalog, and crash safety mechanisms as specified in:
//! - docs/architecture/05-deliverables-summary.md §4.2
//! - docs/architecture/02-data-architecture.md §2

pub mod vault;
pub mod chunk;
pub mod catalog;
pub mod entry;
pub mod journal;
pub mod duress;

// Re-exports for convenience
pub use vault::{Vault, VaultHeader, VaultFlags};
pub use chunk::{Chunk, ChunkConfig, ChunkSize};
pub use catalog::{Catalog, Entry, Folder, Tag, EntryType};
pub use entry::EntryOperations;
pub use journal::{Journal, WriteAheadLog};
pub use duress::{DuressConfig, DuressRegion, DuressRegionSize, derive_duress_key};
