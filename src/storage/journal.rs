//! Journal and Write-Ahead Logging (WAL)
//!
//! Implements crash safety mechanisms:
//! - Write-ahead logging for atomic operations
//! - Journal for tracking uncommitted changes
//! - Recovery procedures from journal
//!
//! Ensures data integrity even in case of unexpected crashes
//! or power failures.
//!
//! Reference: DEVELOPMENT-PLAN.md §2.5

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Journal entry type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JournalOperation {
    /// Create a new entry
    Create {
        entry_id: Uuid,
        offset: u64,
        size: u64,
    },
    
    /// Update an existing entry
    Update {
        entry_id: Uuid,
        old_offset: u64,
        old_size: u64,
        new_offset: u64,
        new_size: u64,
    },
    
    /// Delete an entry
    Delete {
        entry_id: Uuid,
        offset: u64,
        size: u64,
    },
    
    /// Update catalog
    UpdateCatalog {
        offset: u64,
        size: u64,
    },
    
    /// Commit transaction
    Commit {
        transaction_id: Uuid,
    },
}

/// Journal record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalRecord {
    /// Transaction ID
    pub transaction_id: Uuid,
    
    /// Sequence number within transaction
    pub sequence: u64,
    
    /// Timestamp (Unix epoch milliseconds)
    pub timestamp: i64,
    
    /// Operation
    pub operation: JournalOperation,
}

impl JournalRecord {
    /// Create a new journal record
    pub fn new(transaction_id: Uuid, sequence: u64, operation: JournalOperation) -> Self {
        Self {
            transaction_id,
            sequence,
            timestamp: chrono::Utc::now().timestamp_millis(),
            operation,
        }
    }
    
    /// Serialize to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let json = serde_json::to_vec(self)
            .map_err(|e| Error::SerializationError(e.to_string()))?;
        
        // Prepend length (u32)
        let mut bytes = Vec::with_capacity(4 + json.len());
        bytes.extend_from_slice(&(json.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&json);
        
        Ok(bytes)
    }
    
    /// Deserialize from bytes
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 4 {
            return Err(Error::InvalidJournal("Record too short".into()));
        }
        
        let len = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        
        if data.len() < 4 + len {
            return Err(Error::InvalidJournal("Incomplete record".into()));
        }
        
        serde_json::from_slice(&data[4..4 + len])
            .map_err(|e| Error::SerializationError(e.to_string()))
    }
}

/// Write-Ahead Log
pub struct WriteAheadLog {
    /// Path to journal file
    path: PathBuf,
    
    /// Journal file handle
    file: Option<File>,
    
    /// Current transaction ID
    current_transaction: Option<Uuid>,
    
    /// Sequence number within current transaction
    sequence: u64,
}

impl WriteAheadLog {
    /// Create a new WAL
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        Ok(Self {
            path: path.as_ref().to_path_buf(),
            file: None,
            current_transaction: None,
            sequence: 0,
        })
    }
    
    /// Open or create the journal file
    fn open_file(&mut self) -> Result<&mut File> {
        if self.file.is_none() {
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .read(true)
                .open(&self.path)
                .map_err(|e| Error::Io(e))?;
            
            self.file = Some(file);
        }
        
        Ok(self.file.as_mut().unwrap())
    }
    
    /// Begin a new transaction
    pub fn begin_transaction(&mut self) -> Result<Uuid> {
        if self.current_transaction.is_some() {
            return Err(Error::TransactionInProgress);
        }
        
        let transaction_id = Uuid::new_v4();
        self.current_transaction = Some(transaction_id);
        self.sequence = 0;
        
        Ok(transaction_id)
    }
    
    /// Write an operation to the journal
    pub fn write_operation(&mut self, operation: JournalOperation) -> Result<()> {
        let transaction_id = self.current_transaction
            .ok_or(Error::NoActiveTransaction)?;
        
        let record = JournalRecord::new(transaction_id, self.sequence, operation);
        self.sequence += 1;
        
        let bytes = record.to_bytes()?;
        
        let file = self.open_file()?;
        file.write_all(&bytes)
            .map_err(|e| Error::Io(e))?;
        file.sync_all()
            .map_err(|e| Error::Io(e))?;
        
        Ok(())
    }
    
    /// Commit the current transaction
    pub fn commit(&mut self) -> Result<()> {
        let transaction_id = self.current_transaction
            .ok_or(Error::NoActiveTransaction)?;
        
        // Write commit marker
        self.write_operation(JournalOperation::Commit { transaction_id })?;
        
        self.current_transaction = None;
        self.sequence = 0;
        
        Ok(())
    }
    
    /// Rollback the current transaction
    pub fn rollback(&mut self) -> Result<()> {
        if self.current_transaction.is_none() {
            return Err(Error::NoActiveTransaction);
        }
        
        // Simply discard the transaction
        self.current_transaction = None;
        self.sequence = 0;
        
        // Note: Journal entries remain but won't be applied since there's no commit
        
        Ok(())
    }
    
    /// Read all journal records
    pub fn read_all(&mut self) -> Result<Vec<JournalRecord>> {
        let mut records = Vec::new();
        
        let file = self.open_file()?;
        file.seek(SeekFrom::Start(0))
            .map_err(|e| Error::Io(e))?;
        
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)
            .map_err(|e| Error::Io(e))?;
        
        let mut offset = 0;
        while offset < buffer.len() {
            if offset + 4 > buffer.len() {
                break; // Incomplete record
            }
            
            let len = u32::from_le_bytes([
                buffer[offset],
                buffer[offset + 1],
                buffer[offset + 2],
                buffer[offset + 3],
            ]) as usize;
            
            if offset + 4 + len > buffer.len() {
                break; // Incomplete record
            }
            
            match JournalRecord::from_bytes(&buffer[offset..]) {
                Ok(record) => {
                    records.push(record);
                    offset += 4 + len;
                }
                Err(_) => {
                    // Skip corrupted record
                    offset += 4;
                }
            }
        }
        
        Ok(records)
    }
    
    /// Clear the journal
    pub fn clear(&mut self) -> Result<()> {
        self.file = None;
        
        if self.path.exists() {
            std::fs::remove_file(&self.path)
                .map_err(|e| Error::Io(e))?;
        }
        
        Ok(())
    }
    
    /// Check if recovery is needed
    pub fn needs_recovery(&mut self) -> Result<bool> {
        let records = self.read_all()?;
        
        if records.is_empty() {
            return Ok(false);
        }
        
        // Check if there are uncommitted transactions
        let mut committed_transactions = std::collections::HashSet::new();
        
        for record in &records {
            if matches!(record.operation, JournalOperation::Commit { .. }) {
                committed_transactions.insert(record.transaction_id);
            }
        }
        
        // If there are records from transactions that weren't committed, recovery is needed
        for record in &records {
            if !committed_transactions.contains(&record.transaction_id) {
                return Ok(true);
            }
        }
        
        Ok(false)
    }
    
    /// Get committed transactions
    pub fn get_committed_transactions(&mut self) -> Result<Vec<Vec<JournalRecord>>> {
        let records = self.read_all()?;
        
        // Group by transaction ID
        let mut transactions: std::collections::HashMap<Uuid, Vec<JournalRecord>> = 
            std::collections::HashMap::new();
        
        for record in records {
            transactions.entry(record.transaction_id)
                .or_insert_with(Vec::new)
                .push(record);
        }
        
        // Filter only committed transactions
        let mut committed = Vec::new();
        
        for (_, mut records) in transactions {
            // Sort by sequence
            records.sort_by_key(|r| r.sequence);
            
            // Check if committed
            if records.iter().any(|r| matches!(r.operation, JournalOperation::Commit { .. })) {
                committed.push(records);
            }
        }
        
        Ok(committed)
    }
}

/// Journal for managing WAL
pub struct Journal {
    /// Write-ahead log
    wal: WriteAheadLog,
}

impl Journal {
    /// Create a new journal
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        Ok(Self {
            wal: WriteAheadLog::new(path)?,
        })
    }
    
    /// Begin a transaction
    pub fn begin(&mut self) -> Result<Uuid> {
        self.wal.begin_transaction()
    }
    
    /// Record an operation
    pub fn record(&mut self, operation: JournalOperation) -> Result<()> {
        self.wal.write_operation(operation)
    }
    
    /// Commit the transaction
    pub fn commit(&mut self) -> Result<()> {
        self.wal.commit()
    }
    
    /// Rollback the transaction
    pub fn rollback(&mut self) -> Result<()> {
        self.wal.rollback()
    }
    
    /// Check if recovery is needed
    pub fn needs_recovery(&mut self) -> Result<bool> {
        self.wal.needs_recovery()
    }
    
    /// Perform recovery
    pub fn recover(&mut self) -> Result<Vec<Vec<JournalRecord>>> {
        self.wal.get_committed_transactions()
    }
    
    /// Clear the journal after successful recovery
    pub fn clear(&mut self) -> Result<()> {
        self.wal.clear()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[test]
    fn test_journal_record_serialization() {
        let operation = JournalOperation::Create {
            entry_id: Uuid::new_v4(),
            offset: 1024,
            size: 2048,
        };
        
        let record = JournalRecord::new(Uuid::new_v4(), 0, operation);
        let bytes = record.to_bytes().unwrap();
        let deserialized = JournalRecord::from_bytes(&bytes).unwrap();
        
        assert_eq!(record.transaction_id, deserialized.transaction_id);
        assert_eq!(record.sequence, deserialized.sequence);
    }
    
    #[test]
    fn test_wal_transaction() {
        let dir = tempdir().unwrap();
        let journal_path = dir.path().join("test.journal");
        
        let mut wal = WriteAheadLog::new(&journal_path).unwrap();
        
        let tx_id = wal.begin_transaction().unwrap();
        
        wal.write_operation(JournalOperation::Create {
            entry_id: Uuid::new_v4(),
            offset: 1024,
            size: 2048,
        }).unwrap();
        
        wal.commit().unwrap();
        
        let records = wal.read_all().unwrap();
        assert_eq!(records.len(), 2); // Create + Commit
    }
    
    #[test]
    fn test_wal_rollback() {
        let dir = tempdir().unwrap();
        let journal_path = dir.path().join("test.journal");
        
        let mut wal = WriteAheadLog::new(&journal_path).unwrap();
        
        wal.begin_transaction().unwrap();
        
        wal.write_operation(JournalOperation::Create {
            entry_id: Uuid::new_v4(),
            offset: 1024,
            size: 2048,
        }).unwrap();
        
        wal.rollback().unwrap();
        
        // Should not be able to commit after rollback
        assert!(wal.commit().is_err());
    }
    
    #[test]
    fn test_recovery_needed() {
        let dir = tempdir().unwrap();
        let journal_path = dir.path().join("test.journal");
        
        let mut wal = WriteAheadLog::new(&journal_path).unwrap();
        
        // Complete transaction
        wal.begin_transaction().unwrap();
        wal.write_operation(JournalOperation::Create {
            entry_id: Uuid::new_v4(),
            offset: 1024,
            size: 2048,
        }).unwrap();
        wal.commit().unwrap();
        
        // Incomplete transaction
        wal.begin_transaction().unwrap();
        wal.write_operation(JournalOperation::Update {
            entry_id: Uuid::new_v4(),
            old_offset: 1024,
            old_size: 2048,
            new_offset: 4096,
            new_size: 8192,
        }).unwrap();
        // No commit
        
        assert!(wal.needs_recovery().unwrap());
    }
    
    #[test]
    fn test_journal_interface() {
        let dir = tempdir().unwrap();
        let journal_path = dir.path().join("test.journal");
        
        let mut journal = Journal::new(&journal_path).unwrap();
        
        journal.begin().unwrap();
        journal.record(JournalOperation::Create {
            entry_id: Uuid::new_v4(),
            offset: 1024,
            size: 2048,
        }).unwrap();
        journal.commit().unwrap();
        
        assert!(!journal.needs_recovery().unwrap());
    }
}
