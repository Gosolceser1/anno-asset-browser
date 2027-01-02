//! Manual update checks for the browser itself. Only a button in the
//! result dialog can open the fixed project page in the default browser.
use std::cmp::Ordering;
use std::path::Path;

use super::{News, State};
use crate::installs::update::latest_version;

const INSTALLED: &str = env!("CARGO_PKG_VERSION");
const RELEASE: &str = "https://github.com/Gosolceser1/anno-asset-browser/releases/latest";

fn version(text: &str) -> Option<[u32; 3]> {
    let mut words = text.split('.');
    let mut parts = [0; 3];
    for part in &mut parts {
        let word = words.next()?;
        if !word.bytes().all(|b| b.is_ascii_digit()) || (word.len() > 1 && word.starts_with('0')) {
            return None;
        }
        *part = word.parse().ok()?;
    }
    words.next().is_none().then_some(parts)
}

struct Notice {
    title: &'static str,
    text: String,
    offer: bool,
}

fn notice(installed: &str, result: Result<String, String>) -> Notice {
    let failed = |reason: &str| Notice {
        title: "Could not check for updates",
        text: format!(
            "Installed version  v{installed}\nLatest stable version  Unknown\n\n{reason}\n\n\
             Check your connection and try again, or use Help > Download the newest version."
        ),
        offer: false,
    };
    let latest = match result {
        Ok(latest) => latest,
        Err(reason) => return failed(&reason),
    };
    let Some((here, available)) = version(installed).zip(version(&latest)) else {
        return failed("The version number could not be verified.");
    };
    let (title, detail) = match available.cmp(&here) {
        Ordering::Greater => (
            "An update is available",
            "Open the release page on GitHub to read the changes and download the Windows ZIP.",
        ),
        Ordering::Equal => ("You're up to date", "You have the latest stable release."),
        Ordering::Less => ("Your version is newer", "There is no newer stable release on GitHub."),
    };
    Notice {
        title,
        text: format!(
            "Installed version  v{installed}\nLatest stable version  v{latest}\n\n{detail}"
        ),
        offer: available > here,
    }
}

impl State {
    pub(super) fn checks_for_updates(&self) {
        if self.checking_updates.replace(true) {
            return self.say("An update check is already running.".into());
        }
        self.say("Checking GitHub for Anno Asset Browser updates…".into());
        let desk = self.reporter.clone();
        let worker = std::thread::Builder::new().spawn(move || {
            desk.tell(News::LatestVersion(latest_version()));
        });
        if let Err(why) = worker {
            self.shows_update(Err(format!("Could not start the update check. {why}")));
        }
    }

    pub(super) fn shows_update(&self, result: Result<String, String>) {
        self.checking_updates.set(false);
        let Notice { title, text, offer } = notice(INSTALLED, result);
        self.say(title.into());
        if !offer {
            self.tells(title, &text);
        } else if self.chooses(title, &text, &["Close", "Open on GitHub"]) == Some(1) {
            self.opens_folder(Path::new(RELEASE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_newer_stable_version_offers_the_release_page() {
        for (here, latest) in [("0.0.9", "0.0.10"), ("0.9.99", "0.10.0"), ("9.99.99", "10.0.0")] {
            let update = notice(here, Ok(latest.into()));
            assert!(update.offer);
            assert!(update.text.contains(here) && update.text.contains(latest));
            let newer = notice(latest, Ok(here.into()));
            assert!(!newer.offer && newer.title.contains("newer"));
        }
        let same = notice(INSTALLED, Ok(INSTALLED.into()));
        assert!(!same.offer && same.title.contains("up to date"));
    }

    #[test]
    fn failed_checks_do_not_offer_a_download_or_claim_a_version() {
        let offline = notice(INSTALLED, Err("Offline".into()));
        assert!(!offline.offer);
        assert!(offline.text.contains("Offline") && offline.text.contains(INSTALLED));
        for invalid in [
            "",
            "1.2",
            "0.1.2.3",
            "+1.0.0",
            "1.2.03",
            "1.2.x",
            "1.2.3-rc1",
            "4294967296.0.0",
            "https://example.org/",
        ] {
            let result = notice(INSTALLED, Ok(invalid.into()));
            assert!(!result.offer && result.text.contains("Unknown"));
        }
    }
}
