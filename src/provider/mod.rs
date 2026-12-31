/*
 * Copyright (c) 2017 Pascal Bach
 *
 * SPDX-License-Identifier:     MIT
 */

use log::trace;
use thiserror::Error;

use crate::Shard;
/// A representation of a mirror job from origin to destination
#[derive(Debug)]
pub struct Mirror {
    pub origin: String,
    pub destination: String,
    pub refspec: Option<Vec<String>>,
    pub lfs: bool,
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
    #[serde(default, deserialize_with = "deserialize_repo_url")]
    origin: Option<String>,
    #[serde(default, deserialize_with = "deserialize_repo_url")]
    destination: Option<String>,
    #[serde(default)]
    skip: bool,
    refspec: Option<Vec<String>>,
    #[serde(default = "bool_true")]
    lfs: bool,
}

// Only an omitted key can stand for the project itself. An empty YAML value is invalid.
fn deserialize_repo_url<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let url: Option<String> = serde::Deserialize::deserialize(deserializer)?;
    match url {
        Some(url) if !url.trim().is_empty() && !url.starts_with('-') => Ok(Some(url)),
        _ => Err(serde::de::Error::custom("expected a repository URL")),
    }
}

impl Mirror {
    fn from_description(description: &str, project_url: String, repo_url: String) -> MirrorResult {
        let invalid = |err| MirrorError::Description(project_url.clone(), err);
        let desc: Desc = serde_yaml::from_str(description).map_err(invalid)?;

        let (origin, destination) = match (desc.origin, desc.destination) {
            (Some(origin), None) => (origin, repo_url),
            (None, Some(destination)) => (repo_url, destination),
            _ => {
                return Err(invalid(serde::de::Error::custom(
                    "expected exactly one of `origin` or `destination`",
                )));
            }
        };
        if desc.skip {
            return Err(MirrorError::Skip(project_url));
        }

        trace!("{origin} -> {destination}");
        Ok(Self {
            origin,
            destination,
            refspec: desc.refspec,
            lfs: desc.lfs,
        })
    }
}

pub trait Provider {
    fn get_mirror_repos(&self) -> Result<Vec<MirrorResult>, String>;
    fn get_label(&self) -> String;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(description: &str) -> MirrorResult {
        Mirror::from_description(description, "project".into(), "project.git".into())
    }

    #[test]
    fn origin_pulls_into_the_project() {
        let mirror = parse("origin: https://example.org/upstream.git\nother: true").unwrap();
        assert_eq!(mirror.origin, "https://example.org/upstream.git");
        assert_eq!(mirror.destination, "project.git");
        assert!(mirror.lfs);
        assert_eq!(mirror.refspec, None);
    }

    #[test]
    fn destination_pushes_from_the_project() {
        let mirror =
            parse("destination: git@example.org:copy.git\nlfs: false\nrefspec: [main]").unwrap();
        assert_eq!(mirror.origin, "project.git");
        assert_eq!(mirror.destination, "git@example.org:copy.git");
        assert!(!mirror.lfs);
        assert_eq!(mirror.refspec.unwrap(), ["main"]);
    }

    #[test]
    fn skip_works_in_both_directions() {
        for field in ["origin", "destination"] {
            assert!(matches!(
                parse(&format!("{field}: other.git\nskip: true")),
                Err(MirrorError::Skip(url)) if url == "project"
            ));
        }
    }

    #[test]
    fn invalid_descriptions_report_the_project() {
        for description in [
            "",
            "lfs: false",
            "origin: upstream.git\ndestination: copy.git",
            "origin:\ndestination: copy.git",
            "origin: upstream.git\ndestination: null",
            "destination: ' '",
            "destination: --help",
            "destination: [",
        ] {
            assert!(
                matches!(parse(description), Err(MirrorError::Description(url, _)) if url == "project"),
                "{description:?}"
            );
        }
    }
}
