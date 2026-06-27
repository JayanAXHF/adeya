#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub use octocrab::models::License as GithubLicense;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, strum::AsRefStr)]
#[serde(rename_all = "snake_case")]
pub enum LicenseSource {
    Github,
    Spdx,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "source", content = "license", rename_all = "snake_case")]
pub enum License {
    Github(Box<GithubLicense>),
    Spdx(SpdxLicense),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpdxLicenseList {
    #[serde(rename = "licenseListVersion")]
    pub license_list_version: String,
    pub licenses: Vec<SpdxLicense>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpdxLicense {
    #[serde(rename = "licenseId")]
    pub license_id: String,
    pub name: String,
    pub reference: String,
    #[serde(rename = "detailsUrl")]
    pub details_url: String,
    #[serde(rename = "referenceNumber")]
    pub reference_number: u64,
    #[serde(rename = "isDeprecatedLicenseId")]
    pub is_deprecated_license_id: bool,
    #[serde(rename = "isOsiApproved")]
    pub is_osi_approved: bool,
    #[serde(default)]
    #[serde(rename = "seeAlso")]
    pub see_also: Vec<String>,
    #[serde(default)]
    #[serde(rename = "licenseText")]
    pub license_text: Option<String>,
}

impl From<GithubLicense> for License {
    fn from(license: GithubLicense) -> Self {
        Self::Github(Box::new(license))
    }
}

impl From<SpdxLicense> for License {
    fn from(license: SpdxLicense) -> Self {
        Self::Spdx(license)
    }
}

impl License {
    pub fn source(&self) -> LicenseSource {
        match self {
            Self::Github(_) => LicenseSource::Github,
            Self::Spdx(_) => LicenseSource::Spdx,
        }
    }

    pub fn key(&self) -> &str {
        match self {
            Self::Github(license) => &license.key,
            Self::Spdx(license) => &license.license_id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Github(license) => &license.name,
            Self::Spdx(license) => &license.name,
        }
    }

    pub fn body(&self) -> Option<&str> {
        match self {
            Self::Github(license) => license.body.as_deref(),
            Self::Spdx(license) => license.license_text.as_deref(),
        }
    }
}
