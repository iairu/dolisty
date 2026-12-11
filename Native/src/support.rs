//! Where people get help: GitHub Issues is Dolisty's support desk. "Get
//! help" opens the issue chooser (bug report, idea, question); "Submit
//! feedback" opens a new feedback issue with the version and platform
//! already filled in.

/// The repository whose issues are the support desk.
pub const REPO: &str = "https://github.com/iairu/dolisty";

/// The page that lets someone pick a bug report, an idea or a question.
pub const GET_HELP: &str = "https://github.com/iairu/dolisty/issues/new/choose";

/// The platform name shown in a new issue.
pub fn platform() -> &'static str {
    if crate::WEB {
        "Web"
    } else if cfg!(windows) {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "Desktop"
    }
}

/// A new feedback issue (`.github/ISSUE_TEMPLATE/feedback.yml`), with the
/// version field filled in, like "0.5.7 on Windows".
pub fn feedback_url() -> String {
    format!(
        "{REPO}/issues/new?template=feedback.yml&version={}%20on%20{}",
        env!("CARGO_PKG_VERSION"),
        platform()
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn feedback_url_names_the_template_and_version() {
        let url = super::feedback_url();
        assert!(url.starts_with(
            "https://github.com/iairu/dolisty/issues/new?template=feedback.yml&version="
        ));
        assert!(url.contains(env!("CARGO_PKG_VERSION")));
        assert!(!url.contains(' '));
    }
}
