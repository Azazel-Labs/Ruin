use super::*;

#[cfg(all(windows, any(feature = "window", feature = "window-software")))]
#[test]
fn windows_tells_its_settings_once_until_one_changes() {
    let watch = Watch::new(|| ()).expect("every Windows Ruin runs on has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some());
    assert!(now.text_scale.is_some_and(|s| (1.0..=2.25).contains(&s)));
    assert!(now.reduced_motion.is_some() && now.color_scheme.is_some());
    assert_eq!(watch.news(), None);
}

/// In a host's own window, as in Ruin's.
#[cfg(windows)]
#[test]
fn a_page_in_a_window_of_the_hosts_follows_the_users_settings() {
    use crate::{Change, Document};
    let mut doc = Document::from_html("p", "<link rel='stylesheet' href='ruin:native'><p>Hi</p>");
    doc.load_links_with(|href| Err(href.to_owned()));
    // Its accent, at least: no system leaves that at none.
    assert_eq!(doc.follow_user_settings(), Change::Changed);
    assert_eq!(doc.follow_user_settings(), Change::Unchanged);
    let (user, _) = Shared::join().expect("the page follows it").latest();
    let follows = doc.media_preferences();
    assert_eq!(Some(follows.reduced_motion), user.reduced_motion);
    assert_eq!(Some(follows.color_scheme), user.color_scheme);
    assert_eq!(Some(doc.system_accent()), user.accent);
    assert_eq!(Some(doc.env_variables().text_scale), user.text_scale);
}

/// An engine may unload the library Ruin is in.
#[test]
fn nothing_is_left_once_no_page_follows_the_settings() {
    let Some(shared) = Shared::join() else { return };
    let other = Shared::join().unwrap();
    assert!(Arc::ptr_eq(&shared, &other));
    let left = Arc::downgrade(&shared);
    drop((shared, other));
    // Another test's page may follow it too.
    if let Some(still) = left.upgrade() {
        assert!(Arc::strong_count(&still) > 1);
    }
}

/// A Mac's are read as the window opens, and again once it's back in front.
#[cfg(target_os = "macos")]
#[test]
fn a_macs_settings_are_read_again_once_its_window_is_back() {
    let watch = Watch::new(|| ()).expect("every Mac has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some() && now.reduced_motion.is_some());
    assert_eq!(watch.news(), None);
    watch.back();
    assert_eq!(watch.news(), Some(now));
}

#[cfg(target_os = "linux")]
#[test]
fn a_linux_desktop_with_no_accent_picked_has_the_usual_one() {
    use super::portal::accent;
    use crate::document::SystemAccent;
    use crate::style::values::Color;
    let picked = SystemAccent::both(Color::rgba(1.0, 0.5, 0.0, 1.0));
    assert_eq!(accent((1.0, 0.5, 0.0)), Some(picked));
    assert_eq!(accent((-1.0, -1.0, -1.0)), None);
}
