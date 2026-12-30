//! Fixed project destinations shared by the native launcher and the cabin.
//! Web views can request a named destination only. Windows opens the user's browser.
pub const REPO: &str = "badriyassine/AtlasPlay";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Donate,
    Star,
}

impl Link {
    pub fn url(self) -> &'static str {
        match self {
            Self::Donate => "https://github.com/sponsors/badriyassine",
            Self::Star => "https://github.com/badriyassine/AtlasPlay",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_fixed_and_match_the_update_project() {
        assert_eq!(Link::Star.url(), format!("https://github.com/{REPO}"));
        assert_eq!(Link::Donate.url(), format!("https://github.com/sponsors/{}", REPO.split('/').next().unwrap()));
        for (name, link) in [("donate", Link::Donate), ("star", Link::Star)] {
            assert_eq!(serde_json::from_value::<Link>(serde_json::json!(name)).unwrap(), link);
        }
        for other in ["", "open", "https://example.com", "sponsor", "star/other"] {
            assert!(serde_json::from_value::<Link>(serde_json::json!(other)).is_err());
        }
    }
}
