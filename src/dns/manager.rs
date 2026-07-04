use std::{collections::HashMap, fs, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    pub host: String,
    pub origin: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsFile {
    pub records: Vec<DnsRecord>,
}

#[derive(Clone)]
pub struct DnsManager {
    records: HashMap<String, DnsRecord>,
}

impl DnsManager {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let text = fs::read_to_string(path)?;

        let file: DnsFile = toml::from_str(&text)?;

        let mut records = HashMap::new();

        for record in file.records {
            records.insert(record.host.clone(), record);
        }

        Ok(Self { records })
    }

    pub fn resolve(&self, host: &str) -> Option<&DnsRecord> {
        let record = self.records.get(host)?;

        if record.enabled { Some(record) } else { None }
    }

    pub fn all(&self) -> Vec<DnsRecord> {
        self.records.values().cloned().collect()
    }
}
