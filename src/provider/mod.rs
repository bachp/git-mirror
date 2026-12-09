/*
 * Copyright (c) 2017 Pascal Bach
 *
 * SPDX-License-Identifier:     MIT
 */

use thiserror::Error;

use crate::Shard;
/// A representation of a mirror job from origin to destination
#[derive(Debug)]
pub struct Mirror {
    pub origin: String,
    pub destination: String,
    pub refspec: Option<Vec<String>>,
    pub lfs: bool,
    /// Default branch to set on the destination, `None` to follow the origin
    pub default_branch: Option<String>,
    /// The destination's default branch, `None` when unknown or the provider can't change it
    pub destination_default_branch: Option<String>,
    pub destination_id: u64,
}

/// An error occurring during mirror creation
#[derive(Debug, Error)]
pub enum MirrorError {
    #[error("data store disconnected")]
    Description(String, serde_yaml::Error),
    #[error("entry explicitly skipped")]
    Skip(String),
}

#[inline]
pub fn bool_true() -> bool {
    true
}

pub type MirrorResult = Result<Mirror, MirrorError>;

/// A structured description
#[derive(Deserialize, Debug)]
struct Desc {
    origin: String,
    #[serde(default)]
    skip: bool,
    refspec: Option<Vec<String>>,
    #[serde(default = "bool_true")]
    lfs: bool,
    default_branch: Option<String>,
}

pub trait Provider: Sync {
    fn get_mirror_repos(&self) -> Result<Vec<MirrorResult>, String>;
    fn get_label(&self) -> String;

    fn set_default_branch(&self, _mirror: &Mirror, _branch: &str) -> Result<(), String> {
        Err("Provider does not support changing the default branch".to_owned())
    }

    /// Discover mirror jobs, optionally restricting them to a shard.
    fn get_mirror_repos_for_shard(
        &self,
        shard: Option<Shard>,
    ) -> Result<Vec<MirrorResult>, String> {
        if shard.is_some() {
            return Err("Provider does not support sharding".to_owned());
        }
        self.get_mirror_repos()
    }
}

mod gitlab;
pub use self::gitlab::GitLab;

mod github;
pub use self::github::GitHub;
