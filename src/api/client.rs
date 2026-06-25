#![allow(dead_code, unused_imports)]

use octocrab::{models::License, Octocrab};

use crate::error::Result;

/// Thin async wrapper around octocrab.
pub struct GithubClient {
    inner: Octocrab,
}

impl GithubClient {
    /// Construct a client, optionally authenticating with a bearer token.
    pub fn new(token: Option<String>) -> Result<Self> {
        let builder = match token.as_deref().filter(|token| !token.is_empty()) {
            Some(token) => Octocrab::builder().personal_token(token.to_owned()),
            None => Octocrab::builder(),
        };

        Ok(Self {
            inner: builder.build()?,
        })
    }

    /// Fetch the complete list of open-source licenses from GitHub.
    pub async fn fetch_all_licenses(&self) -> Result<Vec<License>> {
        Ok(self.inner.licenses().list_commonly_used().await?)
    }

    /// Fetch a single license by its SPDX key (e.g. `"mit"`).
    pub async fn fetch_license(&self, key: &str) -> Result<Option<License>> {
        match self.inner.licenses().get(key).await {
            Ok(license) => Ok(Some(license)),
            Err(octocrab::Error::GitHub { source, .. }) if source.status_code.as_u16() == 404 => {
                Ok(None)
            }
            Err(err) => Err(err.into()),
        }
    }
}
