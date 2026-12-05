use std::{env, fs, sync::Arc};

use base64::Engine;
use cloneable_errors::{ErrorContext, ResContext, bail};
use jsonwebtoken::EncodingKey;
use serde::{Deserialize, Deserializer, de::Visitor};

use crate::config::rules::{
    compiled::AutomergeRule,
    file::{FileAutomergeRule, Snippets},
};

#[derive(Deserialize)]
pub struct FileConfig {
    /// Service listening sockets config
    #[serde(default)]
    pub listen: ListenConfig,
    /// Github app credentials
    pub app: GithubAppConfig,
    /// Rule snippets that can be reused in actual rules
    #[serde(default)]
    pub(super) snippets: Snippets,
    /// Automerge rules for deciding when to automatically merge a PR
    #[serde(default)]
    rules: Box<[FileAutomergeRule]>,
}

impl FileConfig {
    pub(super) fn compile_rules(&self) -> Result<Arc<[AutomergeRule]>, ErrorContext> {
        self.rules
            .iter()
            .map(|rule| rule.compile(&self.snippets))
            .collect()
    }
}

#[derive(Deserialize, Clone)]
pub struct GithubAppConfig {
    pub webhook_secret: Arc<str>,
    #[serde(deserialize_with = "deserialize_key")]
    pub private_key: EncodingKey,
    pub app_id: u64,
}

#[derive(Debug, Deserialize)]
pub struct ListenConfig {
    /// Listen on a TCP socket
    #[serde(default)]
    pub tcp: Option<Box<str>>,
    /// Listen on a unix socket
    #[serde(default)]
    pub unix: Option<Box<str>>,
    /// Mode for the unix socket
    #[serde(default = "default_unix_mode")]
    pub unix_mode: u32,
}

impl Default for ListenConfig {
    fn default() -> Self {
        Self {
            tcp: Some("[::]:8080".into()),
            unix: None,
            unix_mode: 0,
        }
    }
}

const fn default_unix_mode() -> u32 {
    0o666
}

impl FileConfig {
    pub fn get() -> Result<Self, ErrorContext> {
        if let Some(config_text) = env::var_os("AUTOMERGE_CONFIG") {
            // config file in envvar
            toml::from_slice(config_text.as_encoded_bytes())
                .context("Failed to parse the contents of AUTOMERGE_CONFIG as FileConfig")
        } else if let Some(config_b64) = env::var_os("AUTOMERGE_CONFIG_B64") {
            // config file base64-encoded in envvar
            let decoded = base64::engine::general_purpose::URL_SAFE
                .decode(config_b64.as_encoded_bytes())
                .context("Failed to base64-decode the contents of AUTOMERGE_CONFIG_B64 envvar")?;

            toml::from_slice(&decoded).context("Failed to parse the base64-decoded contents of AUTOMERGE_CONFIG_B64 envvar as FileConfig")
        } else if let Some(config_path) = env::var_os("AUTOMERGE_CONFIG_FILE") {
            // path to config in envvar
            let file = fs::read(&config_path).with_context(|| {
                format!(
                    "Failed to read {} (AUTOMERGE_CONFIG_FILE)",
                    config_path.display()
                )
            })?;

            toml::from_slice(&file).with_context(|| {
                format!(
                    "Failed to parse the contents of {} (AUTOMERGE_CONFIG_FILE) as FileConfig",
                    config_path.display()
                )
            })
        } else {
            bail!(
                "None of the supported AUTOMERGE_CONFIG* envvars present - no app config available"
            );
        }
    }
}

fn deserialize_key<'de, D: Deserializer<'de>>(deserializer: D) -> Result<EncodingKey, D::Error> {
    struct KeyVisitor;
    impl Visitor<'_> for KeyVisitor {
        type Value = EncodingKey;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a PEM-encoded RSA private key")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            EncodingKey::from_rsa_pem(v.trim().as_bytes()).map_err(E::custom)
        }
    }

    deserializer.deserialize_str(KeyVisitor)
}
