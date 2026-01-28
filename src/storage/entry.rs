//! Entry Operations
//!
//! Implements CRUD operations for vault entries with:
//! - Entry creation and validation
//! - Per-entry key generation and wrapping
//! - Entry type validation (0x01-0x10)
//! - Entry size limits per type
//!
//! Reference: DEVELOPMENT-PLAN.md §2.4

use crate::{Error, Result};
use crate::crypto::keys::derive_entry_key;
use crate::storage::{Catalog, Entry, EntryType, Chunk, ChunkSize};
use uuid::Uuid;

/// Entry operations trait
pub trait EntryOperations {
    /// Create a new entry
    fn create_entry(&mut self, name: String, entry_type: EntryType, data: &[u8]) -> Result<Uuid>;
    
    /// Read entry data
    fn read_entry(&self, id: &Uuid) -> Result<Vec<u8>>;
    
    /// Update entry data
    fn update_entry(&mut self, id: &Uuid, data: &[u8]) -> Result<()>;
    
    /// Delete entry
    fn delete_entry(&mut self, id: &Uuid) -> Result<()>;
    
    /// List all entries
    fn list_entries(&self) -> Vec<&Entry>;
}

/// Entry manager
pub struct EntryManager {
    /// Catalog
    catalog: Catalog,
    
    /// Content encryption key
    content_key: [u8; 32],
    
    /// Stored chunks by entry ID
    chunks: std::collections::HashMap<Uuid, Vec<Chunk>>,
}

impl EntryManager {
    /// Create a new entry manager
    pub fn new(catalog: Catalog, content_key: [u8; 32]) -> Self {
        Self {
            catalog,
            content_key,
            chunks: std::collections::HashMap::new(),
        }
    }
    
    /// Validate entry data against size limits
    fn validate_entry_size(entry_type: EntryType, size: usize) -> Result<()> {
        let limit = entry_type.size_limit();
        
        if limit > 0 && size > limit {
            return Err(Error::EntryTooLarge {
                entry_type: entry_type as u8,
                size,
                limit,
            });
        }
        
        Ok(())
    }
    
    /// Generate per-entry encryption key
    fn generate_entry_key(&self, entry_id: &Uuid) -> Result<[u8; 32]> {
        derive_entry_key(&self.content_key, entry_id.as_bytes())
    }
    
    /// Split data into chunks
    fn create_chunks(&self, data: &[u8], entry_type: EntryType, entry_key: &[u8; 32]) -> Result<Vec<Chunk>> {
        let chunk_size = ChunkSize::for_content_type(entry_type.content_type());
        let chunk_size_bytes = chunk_size.bytes();
        
        let mut chunks = Vec::new();
        let mut sequence = 0u64;
        
        for chunk_data in data.chunks(chunk_size_bytes) {
            let chunk = Chunk::encrypt(sequence, chunk_data, entry_key)?;
            chunks.push(chunk);
            sequence += 1;
        }
        
        Ok(chunks)
    }
    
    /// Reconstruct data from chunks
    fn read_chunks(&self, chunks: &[Chunk], entry_key: &[u8; 32]) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        
        for chunk in chunks {
            let plaintext = chunk.decrypt(entry_key)?;
            data.extend_from_slice(&plaintext);
        }
        
        Ok(data)
    }
    
    /// Get catalog reference
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    
    /// Get mutable catalog reference
    pub fn catalog_mut(&mut self) -> &mut Catalog {
        &mut self.catalog
    }
}

impl EntryOperations for EntryManager {
    fn create_entry(&mut self, name: String, entry_type: EntryType, data: &[u8]) -> Result<Uuid> {
        // Validate size
        Self::validate_entry_size(entry_type, data.len())?;
        
        // Create entry metadata
        let mut entry = Entry::new(name, entry_type);
        entry.size = data.len() as u64;
        
        // Generate per-entry key
        let entry_key = self.generate_entry_key(&entry.id)?;
        
        // Create encrypted chunks
        let chunks = self.create_chunks(data, entry_type, &entry_key)?;
        entry.chunk_count = chunks.len() as u32;
        
        // Store chunks
        let entry_id = entry.id;
        self.chunks.insert(entry_id, chunks);
        
        // Add to catalog
        self.catalog.add_entry(entry);
        
        Ok(entry_id)
    }
    
    fn read_entry(&self, id: &Uuid) -> Result<Vec<u8>> {
        // Get entry metadata
        let entry = self.catalog.get_entry(id)
            .ok_or_else(|| Error::EntryNotFound(*id))?;
        
        // Get chunks
        let chunks = self.chunks.get(id)
            .ok_or_else(|| Error::EntryNotFound(*id))?;
        
        // Generate entry key
        let entry_key = self.generate_entry_key(id)?;
        
        // Decrypt chunks
        self.read_chunks(chunks, &entry_key)
    }
    
    fn update_entry(&mut self, id: &Uuid, data: &[u8]) -> Result<()> {
        // Get entry metadata
        let entry = self.catalog.get_entry(id)
            .ok_or_else(|| Error::EntryNotFound(*id))?;
        
        // Validate size
        Self::validate_entry_size(entry.entry_type, data.len())?;
        
        // Generate entry key
        let entry_key = self.generate_entry_key(id)?;
        
        // Create new encrypted chunks
        let chunks = self.create_chunks(data, entry.entry_type, &entry_key)?;
        
        // Update entry metadata
        if let Some(entry) = self.catalog.get_entry_mut(id) {
            entry.size = data.len() as u64;
            entry.chunk_count = chunks.len() as u32;
            entry.touch();
        }
        
        // Update chunks
        self.chunks.insert(*id, chunks);
        
        Ok(())
    }
    
    fn delete_entry(&mut self, id: &Uuid) -> Result<()> {
        // Remove from catalog
        self.catalog.remove_entry(id)
            .ok_or_else(|| Error::EntryNotFound(*id))?;
        
        // Remove chunks
        self.chunks.remove(id);
        
        Ok(())
    }
    
    fn list_entries(&self) -> Vec<&Entry> {
        self.catalog.entries.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_entry_size_validation() {
        let result = EntryManager::validate_entry_size(
            EntryType::TextNote,
            100 * 1024 * 1024 // 100 MB (exceeds 10 MB limit)
        );
        assert!(result.is_err());
        
        let result = EntryManager::validate_entry_size(
            EntryType::TextNote,
            1024 * 1024 // 1 MB (within limit)
        );
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_create_and_read_entry() {
        let catalog = Catalog::new();
        let content_key = [0x42u8; 32];
        let mut manager = EntryManager::new(catalog, content_key);
        
        let data = b"Hello, VoidPad! This is a test entry.";
        let entry_id = manager.create_entry(
            "Test Entry".to_string(),
            EntryType::TextNote,
            data
        ).unwrap();
        
        let read_data = manager.read_entry(&entry_id).unwrap();
        assert_eq!(read_data, data);
    }
    
    #[test]
    fn test_update_entry() {
        let catalog = Catalog::new();
        let content_key = [0x42u8; 32];
        let mut manager = EntryManager::new(catalog, content_key);
        
        let original_data = b"Original data";
        let entry_id = manager.create_entry(
            "Test Entry".to_string(),
            EntryType::TextNote,
            original_data
        ).unwrap();
        
        let updated_data = b"Updated data with more content";
        manager.update_entry(&entry_id, updated_data).unwrap();
        
        let read_data = manager.read_entry(&entry_id).unwrap();
        assert_eq!(read_data, updated_data);
    }
    
    #[test]
    fn test_delete_entry() {
        let catalog = Catalog::new();
        let content_key = [0x42u8; 32];
        let mut manager = EntryManager::new(catalog, content_key);
        
        let data = b"Test data";
        let entry_id = manager.create_entry(
            "Test Entry".to_string(),
            EntryType::TextNote,
            data
        ).unwrap();
        
        assert!(manager.catalog.get_entry(&entry_id).is_some());
        
        manager.delete_entry(&entry_id).unwrap();
        
        assert!(manager.catalog.get_entry(&entry_id).is_none());
        assert!(manager.read_entry(&entry_id).is_err());
    }
    
    #[test]
    fn test_chunked_large_entry() {
        let catalog = Catalog::new();
        let content_key = [0x42u8; 32];
        let mut manager = EntryManager::new(catalog, content_key);
        
        // Create 256 KB of data (should be split into multiple 64 KB chunks for text)
        let large_data = vec![0x42u8; 256 * 1024];
        
        let entry_id = manager.create_entry(
            "Large Entry".to_string(),
            EntryType::TextNote,
            &large_data
        ).unwrap();
        
        let entry = manager.catalog.get_entry(&entry_id).unwrap();
        assert!(entry.chunk_count > 1);
        
        let read_data = manager.read_entry(&entry_id).unwrap();
        assert_eq!(read_data, large_data);
    }
}
