#![allow(dead_code, unused_imports)]

use std::collections::HashSet;

use octocrab::Octocrab;
use reqwest::StatusCode;

use crate::{
    api::types::{License, SpdxLicense, SpdxLicenseList},
    error::Result,
};

/// Thin async wrapper around octocrab.
pub struct GithubClient {
    inner: Octocrab,
    spdx: reqwest::Client,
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
            spdx: reqwest::Client::new(),
        })
    }

    /// Fetch the complete list of open-source licenses from GitHub and SPDX.
    pub async fn fetch_all_licenses(&self) -> Result<Vec<License>> {
        let mut licenses = Vec::new();
        let mut seen = HashSet::new();

        for license in self
            .inner
            .licenses()
            .list_commonly_used()
            .await?
            .into_iter()
            .map(License::from)
        {
            if seen.insert(license.key().to_ascii_lowercase()) {
                licenses.push(license);
            }
        }

        for license in self
            .fetch_spdx_licenses()
            .await?
            .into_iter()
            .map(License::from)
        {
            if seen.insert(license.key().to_ascii_lowercase()) {
                licenses.push(license);
            }
        }

        Ok(licenses)
    }

    /// Fetch a single license by its SPDX key (e.g. `"mit"`).
    pub async fn fetch_license(&self, key: &str) -> Result<Option<License>> {
        match self.inner.licenses().get(key).await {
            Ok(license) => Ok(Some(license.into())),
            Err(octocrab::Error::GitHub { source, .. }) if source.status_code.as_u16() == 404 => {
                match self.fetch_spdx_license(key).await? {
                    Some(license) => Ok(Some(license.into())),
                    None => Ok(None),
                }
            }
            Err(err) => Err(err.into()),
        }
    }

    async fn fetch_spdx_licenses(&self) -> Result<Vec<SpdxLicense>> {
        let response = self
            .spdx
            .get("https://spdx.org/licenses/licenses.json")
            .send()
            .await?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }

        let response = response.error_for_status()?;
        let license_list = response.json::<SpdxLicenseList>().await?;
        Ok(license_list.licenses)
    }

    async fn fetch_spdx_license(&self, key: &str) -> Result<Option<SpdxLicense>> {
        let response = self
            .spdx
            .get(format!("https://spdx.org/licenses/{key}.json"))
            .send()
            .await?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let response = response.error_for_status()?;
        Ok(Some(response.json::<SpdxLicense>().await?))
    }
}
