// SPDX-License-Identifier: MIT

use std::time::Duration;

use super::{
    MAX_ICONS_THUMBNAIL_SIZE, MIN_ICONS_THUMBNAIL_SIZE, KaizianVariant, Preferences,
    ThemeAvailability,
};
use crate::{sandbox::MediaPreviewBackend, services::SearchLimits};

#[test]
fn theme_repair_kaizian_migration_and_preference_edits() {
    for (mode, theme, kaizian, exists, exp_mode, exp_theme) in [
        ("system", "unknown-id", true, true, "system", "azure-glow"),
        ("kaizian", "azure-glow", false, true, "theme", "azure-glow"),
        ("bogus", "azure-glow", false, true, "theme", "azure-glow"),
        ("theme", "azure-glow", true, false, "kaizian", "azure-glow"),
    ] {
        let mut p = Preferences {
            mode: mode.into(),
            theme: theme.into(),
            ..Preferences::default()
        };
        p.normalize_theme_selection(
            |id| id == "azure-glow",
            ThemeAvailability {
                kaizian,
                settings_file_exists: exists,
            },
        );
        assert_eq!((p.mode.as_str(), p.theme.as_str()), (exp_mode, exp_theme));
    }

    // Kaizian variant migration keeps Contrast, normalizes Lighter -> Darker, drops default.
    let mut p = Preferences {
        legacy_kaizian_variant: Some(KaizianVariant::Contrast),
        ..Preferences::default()
    };
    let active = p.migrate_active_kaizian_theme(" tokyo-night ");
    assert_eq!(active, "tokyo-night");
    assert_eq!(p.kaizian_variant(Some(&active)), KaizianVariant::Contrast);
    assert!(p.legacy_kaizian_variant.is_none());
    assert!(!p.set_kaizian_variant(&active, KaizianVariant::Contrast));
    assert!(p.set_kaizian_variant(&active, KaizianVariant::Darker));
    assert!(!p.kaizian_variants.contains_key(&active));

    let mut lighter = Preferences {
        legacy_kaizian_variant: Some(KaizianVariant::Lighter),
        ..Preferences::default()
    };
    lighter.migrate_active_kaizian_theme("nord");
    assert_eq!(
        lighter.kaizian_variant(Some("nord")),
        KaizianVariant::Darker
    );

    // Video backend, search limits, and adopt_defaults clamping.
    p.set_hardware_accelerated_video_previews(false);
    assert_eq!(p.hardware_accelerated_video_previews, Some(false));
    assert!(p.set_video_preview_backend(MediaPreviewBackend::VaApi));
    assert!(!p.set_video_preview_backend(MediaPreviewBackend::Software));
    assert_eq!(p.video_preview_backend, "vaapi");

    p.search_time_limit = 0;
    p.search_entry_limit = 50_000;
    assert_eq!(
        p.search_limits(),
        SearchLimits {
            time_budget: None,
            max_entries: Some(50_000)
        }
    );
    p.search_time_limit = 15;
    assert_eq!(p.search_limits().time_budget, Some(Duration::from_secs(15)));

    let mut other = p.clone();
    assert!(!p.adopt_defaults(other.clone()));
    other.sort_key = "size".into();
    other.icons_thumbnail_size = MAX_ICONS_THUMBNAIL_SIZE + 50;
    assert!(p.adopt_defaults(other));
    assert_eq!(
        (p.sort_key.as_str(), p.icons_thumbnail_size),
        ("size", MAX_ICONS_THUMBNAIL_SIZE)
    );
    let mut tiny = p.clone();
    tiny.icons_thumbnail_size = MIN_ICONS_THUMBNAIL_SIZE - 10;
    assert!(p.adopt_defaults(tiny));
    assert_eq!(p.icons_thumbnail_size, MIN_ICONS_THUMBNAIL_SIZE);
}
