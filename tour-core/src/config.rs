use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Result, TourError};

// ── TourConfig ────────────────────────────────────────────────────────────────

/// Loaded from `.tour/config.toml` in the repository root.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TourConfig {
    pub api:      ApiConfig,
    pub defaults: Defaults,
    pub repo:     RepoConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiConfig {
    /// Name of the environment variable holding the Anthropic API key.
    pub key_env: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Defaults {
    /// Maximum symbol reads per agentic traversal.
    pub budget: usize,

    /// Model used for cheap navigation decisions (traversal, classification).
    pub model_nav: String,

    /// Model used for quality generation (explanations, orientation synthesis).
    pub model_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RepoConfig {
    /// Language hint for the language-specific backend.
    /// e.g. `"rust"`, `"python"`. `None` = auto-detect (Phase 3+).
    pub language: Option<String>,

    /// Override entry point detection.
    pub entry_points: Vec<String>,
}

// ── Defaults ─────────────────────────────────────────────────────────────────

impl Default for TourConfig {
    fn default() -> Self {
        Self {
            api:      ApiConfig::default(),
            defaults: Defaults::default(),
            repo:     RepoConfig::default(),
        }
    }
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            key_env: "ANTHROPIC_API_KEY".into(),
        }
    }
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            budget:       15,
            model_nav:    "claude-haiku-4-5".into(),
            model_reason: "claude-sonnet-4-6".into(),
        }
    }
}

impl Default for RepoConfig {
    fn default() -> Self {
        Self {
            language:     None,
            entry_points: vec![],
        }
    }
}

// ── Load / save ───────────────────────────────────────────────────────────────

impl TourConfig {
    /// Load config from `.tour/config.toml`.
    /// Falls back to `TourConfig::default()` if the file does not exist.
    pub fn load(repo_root: &Path) -> Result<Self> {
        let path = repo_root.join(".tour").join("config.toml");

        if !path.exists() {
            return Ok(Self::default());
        }

        let content = std::fs::read_to_string(&path)?;

        toml::from_str(&content).map_err(|e| TourError::Config {
            reason: e.to_string(),
        })
    }

    /// Write config to `.tour/config.toml`, creating the directory if needed.
    pub fn save(&self, repo_root: &Path) -> Result<()> {
        let dir = repo_root.join(".tour");
        std::fs::create_dir_all(&dir)?;

        let content = toml::to_string_pretty(self).map_err(|e| TourError::Config {
            reason: e.to_string(),
        })?;

        std::fs::write(dir.join("config.toml"), content)?;
        Ok(())
    }

    /// Resolve the spec path for a given issue number.
    /// Checks `.tour/<issue>.yaml` first, then `examples/` as a fallback.
    pub fn spec_path(&self, repo_root: &Path, issue: u64) -> PathBuf {
        let primary = repo_root.join(".tour").join(format!("{issue}.yaml"));
        if primary.exists() {
            return primary;
        }

        // Development fallback — hand-written example tours
        let example = repo_root
            .join("examples")
            .join(format!("issue_{issue}.yaml"));

        if example.exists() {
            return example;
        }

        // Return the primary path so the error message is useful
        primary
    }
}