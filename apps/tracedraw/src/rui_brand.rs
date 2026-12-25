//! Centralized Rui branding constants and version helpers.
//!
//! Keeping brand identity, repository URLs, and display-version parsing
//! in one module makes future `git merge upstream/vX.Y.Z` upgrades
//! clean and low-conflict.

/// Product name shown in window titles, splash screens, dialogs, and UI.
pub const APP_NAME: &str = "Rui";

/// Author / publisher name shown in About, splash screen, and metadata.
pub const AUTHOR_NAME: &str = "Rui";

/// GitHub repository (`owner/name`) hosting Rui builds and updates.
pub const REPO_SLUG: &str = "lwr888666-source/rui-cdr";

/// GitHub API endpoint returning the latest published Rui release.
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/lwr888666-source/rui-cdr/releases/latest";

/// GitHub Releases web page opened from Help > Updates.
pub const RELEASES_PAGE_URL: &str = "https://github.com/lwr888666-source/rui-cdr/releases";

/// Display version string (e.g. `0.64.0-rui.1` when built by CI for a
/// `-rui.N` tag, falling back to `CARGO_PKG_VERSION`).
pub fn display_version() -> &'static str {
    option_env!("RUI_DISPLAY_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}

/// Replace upstream product branding inside localized UI strings without
/// modifying every translation file under `lang/`.
#[inline]
pub fn apply_brand_text(mut s: String) -> String {
    if s.contains("TraceDraw") {
        s = s.replace("TraceDraw", APP_NAME);
    }
    s
}

/// Prepend an optional download acceleration / mirror prefix (e.g.
/// `https://gh-proxy.com/`) to a GitHub download URL.
pub fn apply_mirror_prefix(url: &str, prefix: &str) -> String {
    let p = prefix.trim();
    if p.is_empty() {
        return url.to_string();
    }
    let trimmed = p.trim_end_matches('/');
    format!("{trimmed}/{url}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_text_replaces_upstream_name() {
        assert_eq!(apply_brand_text("About TraceDraw".into()), "About Rui");
        assert_eq!(apply_brand_text("普通文本".into()), "普通文本");
    }

    #[test]
    fn mirror_prefix_joins_cleanly() {
        let u = "https://github.com/lwr888666-source/rui-cdr/releases/download/v0.64.0-rui.1/a.zip";
        assert_eq!(apply_mirror_prefix(u, ""), u);
        assert_eq!(apply_mirror_prefix(u, "   "), u);
        assert_eq!(
            apply_mirror_prefix(u, "https://gh-proxy.com/"),
            format!("https://gh-proxy.com/{u}")
        );
        assert_eq!(
            apply_mirror_prefix(u, "https://gh-proxy.com"),
            format!("https://gh-proxy.com/{u}")
        );
    }
}
