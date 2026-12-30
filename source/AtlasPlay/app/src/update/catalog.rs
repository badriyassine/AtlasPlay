//! Only stable, owner-published assets from this AtlasPlay repository are eligible.
//! Four numeric fields match the Windows installer, independently of the game's SDK.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Read;

pub const VERSION: &str = include_str!("../../../atlas-version.txt").trim_ascii();
pub use westplay_host::project::REPO;
const PROJECT: u64 = 1517493406;
const PUBLISHER: u64 = 199480332;
const INVALID: &str = "GitHub did not return the expected AtlasPlay release. No files were installed.";
const MISSING: &str = "The release has no matching Windows installer with a SHA-256 digest. Try again later.";
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Release {
    pub name: String,
    pub version: [u16; 4],
    pub download: String,
    pub bytes: u64,
    pub sha256: String,
}

fn version(s: &str) -> Option<[u16; 4]> {
    let mut fields = s.split('.');
    let mut out = [0; 4];
    for component in &mut out {
        let field = fields.next()?;
        *component = field.parse().ok()?;
        if component.to_string() != field {
            return None;
        }
    }
    fields.next().is_none().then_some(out)
}

pub fn repository(data: &Value) -> Result<()> {
    if data["id"] != PROJECT || data["owner"]["id"] != PUBLISHER || data["full_name"] != REPO {
        return Err("The GitHub project identity changed. AtlasPlay stopped the update check.");
    }
    Ok(())
}

pub fn select(release: &Value, current: &str) -> Result<Option<Release>> {
    if release["draft"] == true || release["prerelease"] == true {
        return Ok(None);
    }
    if release["draft"] != false || release["prerelease"] != false || release["author"]["id"] != PUBLISHER {
        return Err(INVALID);
    }
    let tag = release["tag_name"].as_str().ok_or(INVALID)?;
    let name = tag.strip_prefix('v').ok_or(INVALID)?;
    let next = version(name).ok_or(INVALID)?;
    if next <= version(current).ok_or(INVALID)? {
        return Ok(None);
    }
    let file = format!("AtlasPlay-{name}-Setup.exe");
    let download = format!("https://github.com/{REPO}/releases/download/{tag}/{file}");
    let mut matches = release["assets"].as_array().ok_or(MISSING)?.iter().filter(|a| a["name"] == file);
    let asset = matches.next().ok_or(MISSING)?;
    if matches.next().is_some()
        || asset["browser_download_url"] != download
        || asset["state"] != "uploaded"
        || asset["uploader"]["id"] != PUBLISHER
    {
        return Err(INVALID);
    }
    let bytes = asset["size"].as_u64().filter(|b| (1_000_000..=512 * 1024 * 1024).contains(b)).ok_or(MISSING)?;
    let sha256 = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(MISSING)?;
    Ok(Some(Release { name: name.into(), version: next, download, bytes, sha256: sha256.to_ascii_lowercase() }))
}

pub fn verify(reader: impl Read, bytes: u64, expected: &str) -> Result<()> {
    let mut hash = Sha256::new();
    let length =
        std::io::copy(&mut reader.take(bytes + 1), &mut hash).map_err(|_| "Could not read the downloaded file.")?;
    if length != bytes || format!("{:x}", hash.finalize()) != expected {
        return Err("The installer did not match GitHub's size and SHA-256 digest. Nothing was installed.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn fixture() -> Value {
        json!({"tag_name":"v2.4.1.10","draft":false,"prerelease":false,"author":{"id":PUBLISHER},
            "assets":[{"name":"AtlasPlay-2.4.1.10-Setup.exe","state":"uploaded","size":54081416,
                "uploader":{"id":PUBLISHER},"digest":format!("sha256:{}", "a".repeat(64)),
                "browser_download_url":format!("https://github.com/{REPO}/releases/download/v2.4.1.10/AtlasPlay-2.4.1.10-Setup.exe")}]})
    }
    #[test]
    fn compares_windows_versions_numerically() {
        let f = fixture();
        assert_eq!(select(&f, "2.4.1.9").unwrap().unwrap().version, [2, 4, 1, 10]);
        assert_eq!(select(&f, "2.4.1.10"), Ok(None));
        assert_eq!(select(&f, "2.4.2.0"), Ok(None));
        assert_eq!(select(&f, "3.0.0.0"), Ok(None));
        assert!(version(VERSION).is_some());
    }
    #[test]
    fn rejects_bad_tags() {
        for name in ["v2.4.1.7-beta", "v2.4.1.8/other", "v2.4.1", "v2.4.1.09", "v2.4.1.+7", "v3.4.5.99999"] {
            let mut f = fixture();
            f["tag_name"] = json!(name);
            assert!(select(&f, VERSION).is_err());
        }
    }
    #[test]
    fn ignores_private_or_unstable_releases() {
        for key in ["draft", "prerelease"] {
            let mut f = fixture();
            f[key] = json!(true);
            assert_eq!(select(&f, VERSION), Ok(None));
        }
    }
    #[test]
    fn verifies_identity() {
        let current = json!({"id":1517493406,"full_name":"badriyassine/AtlasPlay","owner":{"id":199480332}});
        assert!(repository(&current).is_ok());
        let mut deleted = current.clone();
        deleted["id"] = json!(1517398771);
        assert!(repository(&deleted).is_err());
        let mut renamed = current;
        renamed["full_name"] = json!("badriyassine/other");
        assert!(repository(&renamed).is_err());
        let mut repo = json!({"id":PROJECT,"full_name":REPO,"owner":{"id":PUBLISHER}});
        assert!(repository(&repo).is_ok());
        repo["id"] = json!(1);
        assert!(repository(&repo).is_err());
        let mut f = fixture();
        f["author"]["id"] = json!(4422);
        assert!(select(&f, "2.4.1.0").is_err());
    }
    #[test]
    fn rejects_incomplete_and_wrong_assets() {
        for (k, v) in [
            ("digest", json!(null)),
            ("digest", json!("sha256:a")),
            ("size", json!(0)),
            ("size", json!(999999999)),
            ("uploader", json!({"id":42})),
            ("state", json!("new")),
            ("browser_download_url", json!("https://example.org/installer.exe")),
            ("name", json!("other.exe")),
        ] {
            let mut f = fixture();
            f["assets"][0][k] = v;
            assert!(select(&f, "2.4.1.0").is_err(), "{k}");
        }
        let mut f = fixture();
        f["assets"] = json!([]);
        assert!(select(&f, "2.4.1.0").is_err());
    }
    #[test]
    fn verifies_file_and_refuses_changed_or_truncated_content() {
        let digest = format!("{:x}", Sha256::digest(b"test"));
        assert!(verify(&b"test"[..], 4, &digest).is_ok());
        for input in ["te", "Test", "test_"] {
            assert!(verify(input.as_bytes(), 4, &digest).is_err())
        }
    }
}
