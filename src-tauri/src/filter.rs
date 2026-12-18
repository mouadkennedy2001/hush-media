//! Domain filtering shared by the navigation handler and the local proxy.
//!
//! The allow-list is intentionally generous with CDN hosts: the five supported
//! sites need a handful of first-party CDNs to render correctly. Everything
//! else is blocked in `lockdown` mode.

use url::Url;

use crate::state::Settings;

/// Top-level domains that hush-media is allowed to talk to.
pub const ALLOWED_ROOTS: &[&str] = &[
    // Instagram / Facebook / Meta
    "instagram.com",
    "cdninstagram.com",
    "fbcdn.net",
    "facebook.com",
    "fb.com",
    "meta.com",
    "messenger.com",
    // YouTube / Google (login + video delivery)
    "youtube.com",
    "youtube-nocookie.com",
    "ytimg.com",
    "googlevideo.com",
    "googleapis.com",
    "googleusercontent.com",
    "gstatic.com",
    "ggpht.com",
    "google.com",
    // TikTok / ByteDance
    "tiktok.com",
    "tiktokcdn.com",
    "tiktokcdn-us.com",
    "byteimg.com",
    "ibyteimg.com",
    "snssdk.com",
    "bytedance.com",
    "byteabc.com",
    "bytednsdoc.com",
    // GitHub
    "github.com",
    "githubusercontent.com",
    "githubassets.com",
    "github.dev",
    "gravatar.com",
    // local
    "localhost",
    "127.0.0.1",
];

/// Known advertising / tracking hosts blocked even when a parent is allowed.
pub const BLOCKED_ROOTS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.com",
    "ads.google.com",
    "facebook.net",
    "connect.facebook.net",
    "scorecardresearch.com",
    "quantserve.com",
    "criteo.com",
    "taboola.com",
    "outbrain.com",
    "amazon-adsystem.com",
    "adnxs.com",
    "casalemedia.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "moatads.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.com",
    "amplitude.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "doubleverify.com",
    "integralads.com",
    "ads.tiktok.com",
    "analytics.tiktok.com",
    "business.tiktok.com",
];

/// Exact match or subdomain match (`www.youtube.com` matches `youtube.com`).
pub fn domain_matches(host: &str, root: &str) -> bool {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let r = root.trim().trim_start_matches('.').trim_end_matches('.').to_ascii_lowercase();
    if r.is_empty() {
        return false;
    }
    h == r || h.ends_with(&format!(".{}", r))
}

/// Used by the webview navigation handler (top-level page navigations).
pub fn is_navigation_allowed(url: &Url) -> bool {
    match url.scheme() {
        "https" | "http" => {}
        _ => return false,
    }
    match url.host_str() {
        Some(host) => {
            let host = host.to_ascii_lowercase();
            ALLOWED_ROOTS.iter().any(|root| domain_matches(&host, root))
        }
        None => false,
    }
}

/// Shared host decision for the local proxy.
pub fn should_block(host: &str, settings: &Settings) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return false;
    }

    // User supplied block list always wins.
    for line in settings.blocklist.lines() {
        let entry = line.trim();
        if entry.is_empty() || entry.starts_with('#') {
            continue;
        }
        if domain_matches(&host, entry) {
            return true;
        }
    }

    if settings.adblock {
        let blocked = BLOCKED_ROOTS.iter().any(|root| domain_matches(&host, root));
        if blocked {
            return true;
        }
    }

    if settings.lockdown {
        let allowed = ALLOWED_ROOTS.iter().any(|root| domain_matches(&host, root));
        if !allowed {
            return true;
        }
        // Specific ad/tracker subdomains of otherwise allowed sites.
        let specific = ["ads.tiktok.com", "analytics.tiktok.com", "business.tiktok.com"];
        if specific.iter().any(|root| domain_matches(&host, root)) {
            return true;
        }
    }

    false
}

/// Normalize a user entered address. Bare domains become https URLs.
pub fn normalize_url(input: &str) -> Option<Url> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{}", trimmed)
    };
    Url::parse(&candidate).ok()
}
