mod note;
mod vault_info;
mod vault_index;
mod vault_index_entry;
mod note_content;

pub use note::Note;
pub use vault_info::VaultInfo;
pub use vault_index::VaultIndex;
pub use vault_index_entry::{ VaultIndexEntry, VaultIndexEntryType };
pub use note_content::{
    NoteContent, CellWidth, CellFontWeight, CellContent, TableRow,
    TableContent,
};

#[derive(Debug, PartialEq)]
pub enum VaultError {
    /// No default vault or default vault file exists
    NoDefault,

    /// The first line of default vault file is empty
    DefaultFileFirstLineEmpty,

    /// Vault was not found
    DoesNotExist,

    /// No index found for the vault
    NoIndex(String),

    /// No info file found
    NoInfo,

    /// Index for the vault is corrupt
    CorruptIndex,

    /// No local directory was found
    NoLocalDir,

    OSError(String),
}

/// Follows semver
/// Spec versioning is different for note, vault, vault_index,
/// vault_index_entry and vault_info.
#[derive(Debug, Clone)]
pub struct SpecVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl Default for SpecVersion {
    /// Default to the latest supported note spec version (0.1.0)
    fn default() -> Self { Self { major: 0, minor: 1, patch: 0 } }
}

