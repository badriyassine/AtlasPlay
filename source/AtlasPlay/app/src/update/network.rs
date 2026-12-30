//! Fetch only the pinned repository and its stable release. Follow asset redirects
//! only to GitHub's HTTPS release servers. No account, credentials or arbitrary URLs.
use super::catalog::{self, REPO, Release, Result, VERSION};
use reqwest::{Client, StatusCode, Url, redirect};
use std::{io::Write, time::Duration};

const OFFLINE: &str = "Could not reach GitHub. Check your internet connection and try again.";
const LIMIT: &str = "GitHub is limiting requests. Try again later.";
const METADATA: &str = "The release information is incomplete. Try again later.";

fn allowed(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
                    | "github-releases.githubusercontent.com"
            )
        )
}

fn client(download: bool) -> Result<Client> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let redirects = if download {
        redirect::Policy::custom(|hop| {
            if hop.previous().len() > 4 || !allowed(hop.url()) { hop.stop() } else { hop.follow() }
        })
    } else {
        redirect::Policy::none()
    };
    Client::builder()
        .user_agent(format!("AtlasPlay/{VERSION}"))
        .redirect(redirects)
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .timeout(Duration::from_secs(if download { 900 } else { 18 }))
        .build()
        .map_err(|_| OFFLINE)
}

async fn metadata(client: &Client, suffix: &str) -> Result<serde_json::Value> {
    let mut res = client
        .get(format!("https://api.github.com/repos/{REPO}{suffix}"))
        .header("Accept", "application/vnd.github+json")
        .header("Cache-Control", "no-cache")
        .send()
        .await
        .map_err(|_| OFFLINE)?;
    match res.status() {
        StatusCode::OK => {}
        StatusCode::TOO_MANY_REQUESTS | StatusCode::FORBIDDEN => return Err(LIMIT),
        _ => return Err(METADATA),
    }
    let mut buf = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|_| OFFLINE)? {
        if buf.len() + chunk.len() > 2 * 1024 * 1024 {
            return Err(METADATA);
        }
        buf.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&buf).map_err(|_| METADATA)
}

pub async fn check() -> Result<Option<Release>> {
    let client = client(false)?;
    catalog::repository(&metadata(&client, "").await?)?;
    catalog::select(&metadata(&client, "/releases/latest").await?, VERSION)
}

pub async fn download(release: &Release, out: &mut impl Write, progress: impl Fn(u8) -> bool) -> Result<()> {
    // Recheck the published metadata when the user clicks, in case the offer was withdrawn.
    if check().await?.as_ref() != Some(release) {
        return Err("The release changed. Check again before installing.");
    }
    if !progress(0) {
        return Err("Download cancelled.");
    }
    let mut res = client(true)?
        .get(&release.download)
        .header("Accept", "application/octet-stream")
        .send()
        .await
        .map_err(|_| OFFLINE)?;
    if res.status() != StatusCode::OK
        || !allowed(res.url())
        || res.content_length().is_some_and(|size| size != release.bytes)
    {
        return Err("GitHub did not return the expected installer. Try again later.");
    }
    let mut count = 0_u64;
    let mut shown = 0;
    while let Some(chunk) = res.chunk().await.map_err(|_| OFFLINE)? {
        count += chunk.len() as u64;
        if count > release.bytes {
            return Err("The installer is larger than expected. Download stopped.");
        }
        out.write_all(&chunk).map_err(|_| "Could not save the update. Check free disk space.")?;
        let percent = (count * 100 / release.bytes) as u8;
        if percent != shown {
            if !progress(percent) {
                return Err("Download cancelled.");
            }
            shown = percent;
        }
    }
    if count != release.bytes {
        return Err("The download was interrupted. Please retry.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_redirects_outside_release_hosts() {
        for url in [
            "https://github.com.evil.invalid/",
            "http://github.com/",
            "https://github.com:444/test",
            "https://github.com@other.invalid/path",
            "https://example.com/",
            "https://raw.githubusercontent.com/",
        ] {
            assert!(!allowed(&Url::parse(url).unwrap()));
        }
        assert!(allowed(
            &Url::parse("https://release-assets.githubusercontent.com/github-production-release-asset/1").unwrap()
        ));
    }
}
