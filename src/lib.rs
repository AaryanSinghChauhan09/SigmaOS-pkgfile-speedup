// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS pkgfile-speedup - pacman package file lookup speedup service.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PkgfileError {
    EmptyPackage,
    EmptyFile,
    PackageNotFound(String),
}

impl fmt::Display for PkgfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPackage => write!(f, "package name must not be empty"),
            Self::EmptyFile => write!(f, "file name must not be empty"),
            Self::PackageNotFound(p) => write!(f, "package not found: {p}"),
        }
    }
}

impl std::error::Error for PkgfileError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageFile {
    pub package: String,
    pub files: Vec<String>,
    pub version: String,
}

impl PackageFile {
    pub fn new(
        package: impl Into<String>,
        version: impl Into<String>,
    ) -> Result<Self, PkgfileError> {
        let package = package.into();
        if package.is_empty() {
            return Err(PkgfileError::EmptyPackage);
        }
        Ok(Self {
            package,
            files: vec![],
            version: version.into(),
        })
    }

    pub fn add_file(&mut self, file: impl Into<String>) -> Result<(), PkgfileError> {
        let file = file.into();
        if file.is_empty() {
            return Err(PkgfileError::EmptyFile);
        }
        self.files.push(file);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub max_age_hours: u64,
    pub max_entries: usize,
    pub auto_update: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_age_hours: 24,
            max_entries: 10000,
            auto_update: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PkgfileCache {
    pub config: CacheConfig,
    pub files: BTreeMap<String, PackageFile>,
    pub last_updated: String,
}

impl PkgfileCache {
    pub fn new() -> Self {
        Self {
            config: CacheConfig::default(),
            files: BTreeMap::new(),
            last_updated: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn add_package(&mut self, pkg: PackageFile) -> Result<(), PkgfileError> {
        self.files.insert(pkg.package.clone(), pkg);
        Ok(())
    }

    pub fn remove_package(&mut self, package: &str) -> Result<PackageFile, PkgfileError> {
        self.files
            .remove(package)
            .ok_or_else(|| PkgfileError::PackageNotFound(package.to_string()))
    }

    pub fn get_package(&self, package: &str) -> Option<&PackageFile> {
        self.files.get(package)
    }

    pub fn search_files(&self, pattern: &str) -> Vec<String> {
        let mut results = vec![];
        for (pkg_name, pkg) in &self.files {
            for file in &pkg.files {
                if file.contains(pattern) {
                    results.push(format!("{}: {}", pkg_name, file));
                }
            }
        }
        results
    }

    pub fn find_packages_for_file(&self, file: &str) -> Vec<String> {
        let mut packages = vec![];
        for (pkg_name, pkg) in &self.files {
            if pkg.files.iter().any(|f| f == file) {
                packages.push(pkg_name.clone());
            }
        }
        packages
    }

    pub fn update_timestamp(&mut self) {
        self.last_updated = chrono::Utc::now().to_rfc3339();
    }

    pub fn clear(&mut self) {
        self.files.clear();
        self.update_timestamp();
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_PKGFILE_SPEEDUP_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/pkgfile-speedup.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // pkgfile state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for PkgfileCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_cache() {
        let cache = PkgfileCache::new();
        assert_eq!(cache.files.len(), 0);
    }

    #[test]
    fn test_add_package() {
        let mut cache = PkgfileCache::new();
        let pkg = PackageFile::new("test-pkg", "1.0.0").unwrap();
        cache.add_package(pkg).unwrap();
        assert_eq!(cache.files.len(), 1);
    }

    #[test]
    fn test_empty_package_rejected() {
        let pkg = PackageFile::new("", "1.0.0");
        assert!(pkg.is_err());
    }

    #[test]
    fn test_add_file() {
        let mut pkg = PackageFile::new("test-pkg", "1.0.0").unwrap();
        pkg.add_file("/usr/bin/test").unwrap();
        assert_eq!(pkg.files.len(), 1);
    }

    #[test]
    fn test_search_files() {
        let mut cache = PkgfileCache::new();
        let mut pkg = PackageFile::new("test-pkg", "1.0.0").unwrap();
        pkg.add_file("/usr/bin/test").unwrap();
        cache.add_package(pkg).unwrap();
        let results = cache.search_files("test");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_find_packages_for_file() {
        let mut cache = PkgfileCache::new();
        let mut pkg = PackageFile::new("test-pkg", "1.0.0").unwrap();
        pkg.add_file("/usr/bin/test").unwrap();
        cache.add_package(pkg).unwrap();
        let packages = cache.find_packages_for_file("/usr/bin/test");
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0], "test-pkg");
    }

    #[test]
    fn test_persistence() {
        let mut cache = PkgfileCache::new();
        let pkg = PackageFile::new("test-pkg", "1.0.0").unwrap();
        cache.add_package(pkg).unwrap();
        let path = PathBuf::from("/tmp/test-pkgfile-speedup.json");
        cache.save_to(&path).unwrap();
        let cache2 = PkgfileCache::load_from(&path).unwrap();
        assert_eq!(cache2.files.len(), 1);
        std::fs::remove_file(path).ok();
    }
}
