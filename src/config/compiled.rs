use std::{
    collections::{HashMap, hash_map::Entry},
    sync::{Arc, Mutex},
};

use cloneable_errors::{ErrorContext, ResContext};
use octocrab::{
    Octocrab, OctocrabBuilder,
    models::{AppId, InstallationId},
};

use crate::{
    config::{file::FileConfig, rules::compiled::AutomergeRule},
    utils::{automerge::AutomergeDebounceMap, pull_request::PullRequestIdCache, rules::UserType},
};

#[derive(Clone)]
pub struct AppConfig {
    /// HMAC key for validating webhook payloads
    pub webhook_secret: Arc<str>,
    /// Github client authenticated with app's credentials
    pub app_client: Arc<Octocrab>,
    /// Clients for each installation ID
    pub installation_clients: Arc<Mutex<HashMap<InstallationId, Arc<Octocrab>>>>,
    /// Automerge rules for deciding when to automatically merge a PR
    pub rules: Arc<[AutomergeRule]>,
    /// A registry of debounce flags for automerge processing
    pub automerge_debounce_map: Arc<AutomergeDebounceMap>,
    /// Cache for repo+prnum -> node id lookups
    pub pull_request_id_cache: Arc<PullRequestIdCache>,
}

impl TryFrom<&FileConfig> for AppConfig {
    type Error = ErrorContext;
    fn try_from(value: &FileConfig) -> Result<Self, ErrorContext> {
        Ok(Self {
            webhook_secret: value.app.webhook_secret.clone(),
            app_client: OctocrabBuilder::new()
                .app(AppId(value.app.app_id), value.app.private_key.clone())
                .build()
                .context("Failed to build app client")?
                .into(),
            installation_clients: Arc::default(),
            rules: value.compile_rules().context("Failed to compile rules")?,
            automerge_debounce_map: Arc::default(),
            pull_request_id_cache: Arc::default(),
        })
    }
}

impl AppConfig {
    /// get an octocrab client for a given installation ID
    pub fn get_installation_client(
        &self,
        installation_id: InstallationId,
    ) -> octocrab::Result<Arc<Octocrab>> {
        match self
            .installation_clients
            .lock()
            .expect("Installation clients map mutex is poisoned")
            .entry(installation_id)
        {
            Entry::Occupied(entry) => Ok(entry.get().clone()),
            Entry::Vacant(entry) => Ok(entry
                .insert(self.app_client.installation(installation_id)?.into())
                .clone()),
        }
    }

    /// check whether any automerge rule exists that could match for the given combination of
    /// repo + pr author
    ///
    /// intended as an early check for when we know the repo & pr author, but we don't have the
    /// commits or other PR metadata to fully verify,
    /// used as a check for whether it's worth fetching the full PR data
    pub fn has_possible_rule(&self, repo: &str, author_type: UserType) -> bool {
        if author_type == UserType::Unknown {
            return false;
        }

        self.rules.iter().any(|rule| {
            rule.repositories.iter().any(|x| **x == *repo)
                && match author_type {
                    UserType::Unknown => false,
                    UserType::Dependabot => rule.dependabot.is_some(),
                }
        })
    }
}
