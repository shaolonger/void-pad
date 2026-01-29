//! Catalog and Indexing
//!
//! Implements the catalog structure for organizing vault entries:
//! - Entry metadata (type, size, timestamps)
//! - Folder hierarchy
//! - Tags for organization
//! - Blind indexing for encrypted search
//!
//! Uses `rkyv` for zero-copy serialization.
//!
//! Reference: 02-data-architecture.md §2 - Storage & Indexing

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Entry type identifier (0x01-0x10)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum EntryType {
    /// Text note (Markdown)
    TextNote = 0x01,
    
    /// Rich text document
    RichText = 0x02,
    
    /// Image file
    Image = 0x03,
    
    /// Audio file
    Audio = 0x04,
    
    /// Video file
    Video = 0x05,
    
    /// PDF document
    Pdf = 0x06,
    
    /// Generic binary file
    Generic = 0x07,
    
    /// Folder (container)
    Folder = 0x08,
    
    /// Contact information
    Contact = 0x09,
    
    /// Password/credential
    Credential = 0x0A,
    
    /// Code snippet
    Code = 0x0B,
    
    /// Bookmark/link
    Bookmark = 0x0C,
    
    /// Task/todo item
    Task = 0x0D,
    
    /// Calendar event
    Event = 0x0E,
    
    /// Voice memo
    VoiceMemo = 0x0F,
    
    /// Scanned document (with OCR)
    Scan = 0x10,
}

impl EntryType {
    /// Get content type hint
    pub fn content_type(&self) -> &'static str {
        match self {
            Self::TextNote => "text/markdown",
            Self::RichText => "text/html",
            Self::Image => "image/*",
            Self::Audio => "audio/*",
            Self::Video => "video/*",
            Self::Pdf => "application/pdf",
            Self::Generic => "application/octet-stream",
            Self::Folder => "inode/directory",
            Self::Contact => "text/vcard",
            Self::Credential => "application/x-credential",
            Self::Code => "text/plain",
            Self::Bookmark => "text/uri-list",
            Self::Task => "text/x-todo",
            Self::Event => "text/calendar",
            Self::VoiceMemo => "audio/opus",
            Self::Scan => "image/scan",
        }
    }
    
    /// Get recommended size limit in bytes
    pub fn size_limit(&self) -> usize {
        match self {
            Self::TextNote | Self::Code | Self::Bookmark => 10 * 1024 * 1024, // 10 MB
            Self::RichText | Self::Contact | Self::Task | Self::Event => 5 * 1024 * 1024, // 5 MB
            Self::Image | Self::Audio | Self::VoiceMemo => 50 * 1024 * 1024, // 50 MB
            Self::Video => (4 * 1024 * 1024 * 1024_u64) as usize, // 4 GB
            Self::Pdf | Self::Scan => 100 * 1024 * 1024, // 100 MB
            Self::Generic => (4 * 1024 * 1024 * 1024_u64) as usize, // 4 GB
            Self::Folder => 0, // No content
            Self::Credential => 1024 * 1024, // 1 MB
        }
    }
    
    /// Check if entry type supports OCR
    pub fn supports_ocr(&self) -> bool {
        matches!(self, Self::Image | Self::Pdf | Self::Scan)
    }
    
    /// From raw byte value
    pub fn from_u8(value: u8) -> Result<Self> {
        match value {
            0x01 => Ok(Self::TextNote),
            0x02 => Ok(Self::RichText),
            0x03 => Ok(Self::Image),
            0x04 => Ok(Self::Audio),
            0x05 => Ok(Self::Video),
            0x06 => Ok(Self::Pdf),
            0x07 => Ok(Self::Generic),
            0x08 => Ok(Self::Folder),
            0x09 => Ok(Self::Contact),
            0x0A => Ok(Self::Credential),
            0x0B => Ok(Self::Code),
            0x0C => Ok(Self::Bookmark),
            0x0D => Ok(Self::Task),
            0x0E => Ok(Self::Event),
            0x0F => Ok(Self::VoiceMemo),
            0x10 => Ok(Self::Scan),
            _ => Err(Error::InvalidEntryType(value)),
        }
    }
}

/// Entry metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Unique entry ID
    pub id: uuid::Uuid,
    
    /// Entry type
    pub entry_type: EntryType,
    
    /// Entry name/title
    pub name: String,
    
    /// Parent folder ID (None for root)
    pub parent_id: Option<uuid::Uuid>,
    
    /// Entry size in bytes
    pub size: u64,
    
    /// Creation timestamp (Unix epoch seconds)
    pub created_at: i64,
    
    /// Last modification timestamp
    pub modified_at: i64,
    
    /// Last access timestamp
    pub accessed_at: i64,
    
    /// Associated tags
    pub tags: Vec<String>,
    
    /// Offset in vault file
    pub offset: u64,
    
    /// Number of chunks
    pub chunk_count: u32,
    
    /// Optional OCR text (encrypted separately)
    pub ocr_text: Option<String>,
    
    /// Custom metadata (key-value pairs)
    pub metadata: HashMap<String, String>,
    
    /// Favorite flag
    pub is_favorite: bool,
    
    /// Archived flag
    pub is_archived: bool,
}

impl Entry {
    /// Create a new entry
    pub fn new(name: String, entry_type: EntryType) -> Self {
        let now = chrono::Utc::now().timestamp();
        
        Self {
            id: uuid::Uuid::new_v4(),
            entry_type,
            name,
            parent_id: None,
            size: 0,
            created_at: now,
            modified_at: now,
            accessed_at: now,
            tags: Vec::new(),
            offset: 0,
            chunk_count: 0,
            ocr_text: None,
            metadata: HashMap::new(),
            is_favorite: false,
            is_archived: false,
        }
    }
    
    /// Update modification timestamp
    pub fn touch(&mut self) {
        self.modified_at = chrono::Utc::now().timestamp();
    }
    
    /// Update access timestamp
    pub fn access(&mut self) {
        self.accessed_at = chrono::Utc::now().timestamp();
    }
    
    /// Add a tag
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
    }
    
    /// Remove a tag
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
    }
    
    /// Check if entry has a specific tag
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

/// Folder structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Folder {
    /// Folder ID
    pub id: uuid::Uuid,
    
    /// Folder name
    pub name: String,
    
    /// Parent folder ID (None for root)
    pub parent_id: Option<uuid::Uuid>,
    
    /// Creation timestamp
    pub created_at: i64,
    
    /// Child entry IDs
    pub children: Vec<uuid::Uuid>,
}

impl Folder {
    /// Create a new folder
    pub fn new(name: String, parent_id: Option<uuid::Uuid>) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            name,
            parent_id,
            created_at: chrono::Utc::now().timestamp(),
            children: Vec::new(),
        }
    }
    
    /// Add a child entry
    pub fn add_child(&mut self, child_id: uuid::Uuid) {
        if !self.children.contains(&child_id) {
            self.children.push(child_id);
        }
    }
    
    /// Remove a child entry
    pub fn remove_child(&mut self, child_id: &uuid::Uuid) {
        self.children.retain(|id| id != child_id);
    }
}

/// Tag information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    /// Tag name
    pub name: String,
    
    /// Number of entries with this tag
    pub count: u32,
    
    /// Tag color (hex RGB)
    pub color: Option<String>,
}

impl Tag {
    /// Create a new tag
    pub fn new(name: String) -> Self {
        Self {
            name,
            count: 0,
            color: None,
        }
    }
}

/// Catalog containing all entries and metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    /// All entries indexed by ID
    pub entries: HashMap<uuid::Uuid, Entry>,
    
    /// All folders indexed by ID
    pub folders: HashMap<uuid::Uuid, Folder>,
    
    /// All tags indexed by name
    pub tags: HashMap<String, Tag>,
    
    /// Root folder IDs
    pub root_folders: Vec<uuid::Uuid>,
    
    /// Blind search index (token hash -> entry IDs)
    #[serde(skip)]
    pub search_index: HashMap<Vec<u8>, HashSet<uuid::Uuid>>,
}

impl Catalog {
    /// Create a new empty catalog
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            folders: HashMap::new(),
            tags: HashMap::new(),
            root_folders: Vec::new(),
            search_index: HashMap::new(),
        }
    }
    
    /// Add an entry to the catalog
    pub fn add_entry(&mut self, entry: Entry) {
        // Update tags
        for tag in &entry.tags {
            self.tags.entry(tag.clone())
                .or_insert_with(|| Tag::new(tag.clone()))
                .count += 1;
        }
        
        // Add to parent folder
        if let Some(parent_id) = entry.parent_id {
            if let Some(folder) = self.folders.get_mut(&parent_id) {
                folder.add_child(entry.id);
            }
        } else {
            self.root_folders.push(entry.id);
        }
        
        self.entries.insert(entry.id, entry);
    }
    
    /// Remove an entry from the catalog
    pub fn remove_entry(&mut self, id: &uuid::Uuid) -> Option<Entry> {
        if let Some(entry) = self.entries.remove(id) {
            // Update tags
            for tag in &entry.tags {
                if let Some(tag_info) = self.tags.get_mut(tag) {
                    tag_info.count = tag_info.count.saturating_sub(1);
                    if tag_info.count == 0 {
                        self.tags.remove(tag);
                    }
                }
            }
            
            // Remove from parent folder
            if let Some(parent_id) = entry.parent_id {
                if let Some(folder) = self.folders.get_mut(&parent_id) {
                    folder.remove_child(&entry.id);
                }
            } else {
                self.root_folders.retain(|root_id| root_id != id);
            }
            
            Some(entry)
        } else {
            None
        }
    }
    
    /// Get an entry by ID
    pub fn get_entry(&self, id: &uuid::Uuid) -> Option<&Entry> {
        self.entries.get(id)
    }
    
    /// Get a mutable entry by ID
    pub fn get_entry_mut(&mut self, id: &uuid::Uuid) -> Option<&mut Entry> {
        self.entries.get_mut(id)
    }
    
    /// Add a folder
    pub fn add_folder(&mut self, folder: Folder) {
        if folder.parent_id.is_none() {
            self.root_folders.push(folder.id);
        }
        self.folders.insert(folder.id, folder);
    }
    
    /// Get entries by tag
    pub fn get_entries_by_tag(&self, tag: &str) -> Vec<&Entry> {
        self.entries.values()
            .filter(|e| e.has_tag(tag))
            .collect()
    }
    
    /// Get all entries in a folder
    pub fn get_folder_entries(&self, folder_id: &uuid::Uuid) -> Vec<&Entry> {
        self.entries.values()
            .filter(|e| e.parent_id.as_ref() == Some(folder_id))
            .collect()
    }
    
    /// Build blind search index from entries
    pub fn build_search_index(&mut self, index_key: &[u8; 32]) {
        self.search_index.clear();
        
        // Collect entries to index (to avoid borrow checker issues)
        let entries_to_index: Vec<_> = self.entries.values()
            .map(|e| (e.id, e.name.clone(), e.tags.clone(), e.ocr_text.clone()))
            .collect();
        
        for (entry_id, name, tags, ocr_text) in entries_to_index {
            // Index entry name
            self.index_text(&name, entry_id, index_key);
            
            // Index tags
            for tag in &tags {
                self.index_text(tag, entry_id, index_key);
            }
            
            // Index OCR text if available
            if let Some(ref ocr_text) = ocr_text {
                self.index_text(ocr_text, entry_id, index_key);
            }
        }
    }
    
    /// Index text for an entry (blind indexing)
    fn index_text(&mut self, text: &str, entry_id: uuid::Uuid, key: &[u8; 32]) {
        // Normalize and tokenize
        let normalized = text.to_lowercase();
        
        for word in normalized.split_whitespace() {
            if word.len() < 2 {
                continue;
            }
            
            // Create blind index token (HMAC of word)
            let token = self.blind_index_token(word, key);
            
            self.search_index.entry(token)
                .or_insert_with(HashSet::new)
                .insert(entry_id);
        }
    }
    
    /// Create blind index token using HMAC
    fn blind_index_token(&self, word: &str, key: &[u8; 32]) -> Vec<u8> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        
        let mut mac = Hmac::<Sha256>::new_from_slice(key)
            .expect("HMAC can take key of any size");
        mac.update(word.as_bytes());
        
        mac.finalize().into_bytes().to_vec()
    }
    
    /// Search entries by query
    pub fn search(&self, query: &str, index_key: &[u8; 32]) -> Vec<uuid::Uuid> {
        let mut results = HashSet::new();
        
        let normalized = query.to_lowercase();
        for word in normalized.split_whitespace() {
            if word.len() < 2 {
                continue;
            }
            
            let token = self.blind_index_token(word, index_key);
            
            if let Some(entry_ids) = self.search_index.get(&token) {
                if results.is_empty() {
                    results = entry_ids.clone();
                } else {
                    results = results.intersection(entry_ids).copied().collect();
                }
            } else {
                // No results for this word
                return Vec::new();
            }
        }
        
        results.into_iter().collect()
    }
    
    /// Serialize catalog to bytes (encrypted)
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        serde_json::to_vec(self)
            .map_err(|e| Error::SerializationError(e.to_string()))
    }
    
    /// Deserialize catalog from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        serde_json::from_slice(data)
            .map_err(|e| Error::SerializationError(e.to_string()))
    }
}

impl Default for Catalog {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_entry_type_limits() {
        assert_eq!(EntryType::TextNote.size_limit(), 10 * 1024 * 1024);
        assert_eq!(EntryType::Video.size_limit(), 4 * 1024 * 1024 * 1024);
    }
    
    #[test]
    fn test_entry_creation() {
        let entry = Entry::new("Test Note".to_string(), EntryType::TextNote);
        assert_eq!(entry.entry_type, EntryType::TextNote);
        assert_eq!(entry.name, "Test Note");
        assert!(entry.tags.is_empty());
    }
    
    #[test]
    fn test_entry_tags() {
        let mut entry = Entry::new("Test".to_string(), EntryType::TextNote);
        
        entry.add_tag("important".to_string());
        assert!(entry.has_tag("important"));
        
        entry.add_tag("work".to_string());
        assert_eq!(entry.tags.len(), 2);
        
        entry.remove_tag("important");
        assert!(!entry.has_tag("important"));
        assert_eq!(entry.tags.len(), 1);
    }
    
    #[test]
    fn test_catalog_operations() {
        let mut catalog = Catalog::new();
        
        let entry = Entry::new("Test Entry".to_string(), EntryType::TextNote);
        let entry_id = entry.id;
        
        catalog.add_entry(entry);
        assert_eq!(catalog.entries.len(), 1);
        
        let retrieved = catalog.get_entry(&entry_id);
        assert!(retrieved.is_some());
        
        catalog.remove_entry(&entry_id);
        assert_eq!(catalog.entries.len(), 0);
    }
    
    #[test]
    fn test_folder_operations() {
        let mut folder = Folder::new("Documents".to_string(), None);
        let child_id = uuid::Uuid::new_v4();
        
        folder.add_child(child_id);
        assert_eq!(folder.children.len(), 1);
        
        folder.remove_child(&child_id);
        assert_eq!(folder.children.len(), 0);
    }
    
    #[test]
    fn test_catalog_tag_counting() {
        let mut catalog = Catalog::new();
        
        let mut entry1 = Entry::new("Entry 1".to_string(), EntryType::TextNote);
        entry1.add_tag("work".to_string());
        
        let mut entry2 = Entry::new("Entry 2".to_string(), EntryType::TextNote);
        entry2.add_tag("work".to_string());
        entry2.add_tag("urgent".to_string());
        
        catalog.add_entry(entry1);
        catalog.add_entry(entry2);
        
        assert_eq!(catalog.tags.get("work").unwrap().count, 2);
        assert_eq!(catalog.tags.get("urgent").unwrap().count, 1);
    }
    
    #[test]
    fn test_blind_search_index() {
        let mut catalog = Catalog::new();
        let key = [0x42u8; 32];
        
        let mut entry = Entry::new("Secret Document".to_string(), EntryType::TextNote);
        let entry_id = entry.id;
        catalog.add_entry(entry);
        
        catalog.build_search_index(&key);
        
        let results = catalog.search("secret", &key);
        assert!(results.contains(&entry_id));
        
        let no_results = catalog.search("notfound", &key);
        assert!(no_results.is_empty());
    }
}
