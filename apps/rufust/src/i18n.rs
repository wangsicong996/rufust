//! User-interface language: locale selection, display translation, and
//! filling the Slint text catalog.
//!
//! The application keeps canonical English values in its state (boot choices,
//! file systems, theme keys) because the logic compares them. Translation
//! happens only when a value or message is handed to the window, and the
//! Slint `L10n` global carries the static labels from `rufust-i18n`.

use rufust_core::plan::BadBlockPasses;
use rufust_i18n as catalog;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::generated_ui::{AppWindow, L10n};
use crate::settings::{LanguagePreference, Settings};
use crate::units::{SizeUnit, SpeedUnit};

/// The locale the window should show. `RUFUST_LANG` and the desktop locale
/// pick Chinese for the "System" preference; an explicit choice wins.
pub fn locale(settings: &Settings) -> &'static str {
    match settings.language {
        LanguagePreference::English => "en",
        LanguagePreference::Chinese => "zh_CN",
        LanguagePreference::System => {
            resolve_system(env_locale().or_else(system_locale).as_deref())
        }
    }
}

/// The environment variables Linux desktops use, with `RUFUST_LANG` first for
/// launchers and screenshot tests.
fn env_locale() -> Option<String> {
    ["RUFUST_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok())
        .filter(|value| !value.trim().is_empty())
}

#[cfg(windows)]
fn system_locale() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

    const LOCALE_NAME_MAX_LENGTH: usize = 85;
    let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: the buffer holds LOCALE_NAME_MAX_LENGTH characters.
    let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 0 {
        return None;
    }
    let end = buffer
        .iter()
        .position(|c| *c == 0)
        .unwrap_or(length as usize)
        .min(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..end]))
}

#[cfg(not(windows))]
fn system_locale() -> Option<String> {
    // Linux exposes the locale through the environment variables above.
    None
}

fn resolve_system(locale: Option<&str>) -> &'static str {
    match locale {
        Some(value) if catalog::is_chinese(value) => "zh_CN",
        _ => "en",
    }
}

/// Translate one complete English display string when the locale has a
/// translation, otherwise keep the English text.
pub fn display(locale: &str, text: &str) -> String {
    if !catalog::is_chinese(locale) {
        return text.to_owned();
    }
    if let Some(found) = catalog::phrase(locale, text) {
        return found.to_owned();
    }
    if let Some(base) = text.strip_suffix(" (unavailable)") {
        return format!("{}（不可用）", display(locale, base));
    }
    text.to_owned()
}

/// Display text for each canonical choice, in the same order.
pub fn display_labels<S: AsRef<str>>(locale: &str, items: &[S]) -> Vec<String> {
    items
        .iter()
        .map(|item| display(locale, item.as_ref()))
        .collect()
}

/// A Slint string model for translated label lists.
pub fn string_model(items: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items
            .iter()
            .map(|item| SharedString::from(item.as_str()))
            .collect::<Vec<_>>(),
    ))
}

macro_rules! localized {
    ($locale:expr, $key:expr) => {
        catalog::load($locale).get($key).into()
    };
}

/// Fill the window's static text and choice labels from the catalog.
pub fn apply_l10n(ui: &AppWindow, settings: &Settings) {
    let locale = locale(settings);
    let l = ui.global::<L10n>();

    l.set_drive_properties(localized!(locale, "ui.drive_properties"));
    l.set_device(localized!(locale, "ui.device"));
    l.set_select_a_device(localized!(locale, "ui.select_a_device"));
    l.set_no_removable_devices(localized!(locale, "ui.no_removable_devices"));
    l.set_refresh_devices(localized!(locale, "ui.refresh_devices"));
    l.set_boot_selection(localized!(locale, "ui.boot_selection"));
    l.set_select_ellipsis(localized!(locale, "ui.select_ellipsis"));
    l.set_select_image(localized!(locale, "ui.select_image"));
    l.set_image_prefix(localized!(locale, "ui.image_prefix"));
    l.set_partition_scheme(localized!(locale, "ui.partition_scheme"));
    l.set_target_system(localized!(locale, "ui.target_system"));
    l.set_volume_label(localized!(locale, "ui.volume_label"));
    l.set_file_system(localized!(locale, "ui.file_system"));
    l.set_cluster_size(localized!(locale, "ui.cluster_size"));
    l.set_persistence_prefix(localized!(locale, "ui.persistence_prefix"));
    l.set_persistence_suffix(localized!(locale, "ui.persistence_suffix"));
    l.set_section_format(localized!(locale, "section.format"));
    l.set_quick_format(localized!(locale, "ui.quick_format"));
    l.set_verify_write(localized!(locale, "ui.verify_write"));
    l.set_extended_label(localized!(locale, "ui.extended_label"));
    l.set_check_bad_blocks(localized!(locale, "ui.check_bad_blocks"));
    l.set_number_of_passes(localized!(locale, "ui.number_of_passes"));
    l.set_expert_options(localized!(locale, "ui.expert_options"));
    l.set_expert_warning(localized!(locale, "ui.expert_warning"));
    l.set_list_usb_hdd(localized!(locale, "ui.list_usb_hdd"));
    l.set_list_fixed_disks(localized!(locale, "ui.list_fixed_disks"));
    l.set_old_bios_fixes(localized!(locale, "ui.old_bios_fixes"));
    l.set_uefi_validation(localized!(locale, "ui.uefi_validation"));
    l.set_uefi_validation_help(localized!(locale, "ui.uefi_validation_help"));
    l.set_status(localized!(locale, "ui.status"));
    l.set_size(localized!(locale, "ui.size"));
    l.set_size_unit(localized!(locale, "ui.size_unit"));
    l.set_speed(localized!(locale, "ui.speed"));
    l.set_speed_unit(localized!(locale, "ui.speed_unit"));
    l.set_badge_failed(localized!(locale, "ui.badge_failed"));
    l.set_badge_cancelled(localized!(locale, "ui.badge_cancelled"));
    l.set_badge_done(localized!(locale, "ui.badge_done"));
    l.set_badge_cancelling(localized!(locale, "ui.badge_cancelling"));
    l.set_badge_busy(localized!(locale, "ui.badge_busy"));
    l.set_badge_ready(localized!(locale, "ui.badge_ready"));
    l.set_badge_idle(localized!(locale, "ui.badge_idle"));
    l.set_about(localized!(locale, "ui.about"));
    l.set_advanced(localized!(locale, "ui.advanced"));
    l.set_hide_expert_options(localized!(locale, "ui.hide_expert_options"));
    l.set_show_expert_options(localized!(locale, "ui.show_expert_options"));
    l.set_checksums(localized!(locale, "ui.checksums"));
    l.set_log(localized!(locale, "ui.log"));
    l.set_log_tip(localized!(locale, "ui.log_tip"));
    l.set_theme(localized!(locale, "ui.theme"));
    l.set_theme_prefix(localized!(locale, "ui.theme_prefix"));
    l.set_theme_system(localized!(locale, "ui.theme_system"));
    l.set_theme_light(localized!(locale, "ui.theme_light"));
    l.set_theme_dark(localized!(locale, "ui.theme_dark"));
    l.set_language(localized!(locale, "ui.language"));
    l.set_language_system(localized!(locale, "ui.language_system"));
    l.set_cancelling(localized!(locale, "ui.cancelling"));
    l.set_cancel(localized!(locale, "ui.cancel"));
    l.set_close(localized!(locale, "ui.close"));
    l.set_write_image(localized!(locale, "ui.write_image"));
    l.set_format_device(localized!(locale, "ui.format_device"));
    l.set_reading_prefix(localized!(locale, "ui.reading_prefix"));
    l.set_reading_phase(localized!(locale, "ui.reading_phase"));
    l.set_checksums_of_prefix(localized!(locale, "ui.checksums_of_prefix"));
    l.set_copy_all(localized!(locale, "ui.copy_all"));
    l.set_save(localized!(locale, "ui.save"));
    l.set_log_empty(localized!(locale, "ui.log_empty"));
    l.set_about_rufust(localized!(locale, "ui.about_rufust"));
    l.set_version_prefix(localized!(locale, "ui.version_prefix"));
    l.set_about_blurb(localized!(locale, "ui.about_blurb"));
    l.set_privilege_note(localized!(
        locale,
        if cfg!(windows) {
            "ui.privilege_note_windows"
        } else {
            "ui.privilege_note"
        }
    ));
    l.set_wue_title(localized!(locale, "ui.wue_title"));
    l.set_wue_question(localized!(locale, "ui.wue_question"));
    l.set_wue_username(localized!(locale, "ui.wue_username"));
    l.set_wue_edition(localized!(locale, "ui.wue_edition"));
    l.set_wue_hint(localized!(locale, "ui.wue_hint"));
    l.set_ok(localized!(locale, "ui.ok"));
    l.set_silent_title(localized!(locale, "ui.silent_title"));
    l.set_silent_heading(localized!(locale, "ui.silent_heading"));
    l.set_silent_paragraph(localized!(locale, "ui.silent_paragraph"));
    l.set_silent_disks(localized!(locale, "ui.silent_disks"));
    l.set_silent_unplug(localized!(locale, "ui.silent_unplug"));
    l.set_silent_liability(localized!(locale, "ui.silent_liability"));
    l.set_iso_title(localized!(locale, "ui.iso_title"));
    l.set_iso_paragraph(localized!(locale, "ui.iso_paragraph"));
    l.set_write_mode(localized!(locale, "ui.write_mode"));
    l.set_iso_mode(localized!(locale, "ui.iso_mode"));
    l.set_dd_mode(localized!(locale, "ui.dd_mode"));

    ui.set_language_choice(settings.language.label().into());

    // Choice labels stay parallel to the canonical `*_choices` values.
    let boot = [
        "Disk or ISO image",
        "Non bootable",
        "FreeDOS",
        "Windows To Go",
    ];
    ui.set_boot_labels(string_model(&display_labels(locale, &boot)));

    let cluster = [
        "Default",
        "512 bytes",
        "1024 bytes",
        "2048 bytes",
        "4096 bytes",
        "8192 bytes",
        "16 KB",
        "32 KB",
        "64 KB",
    ];
    ui.set_cluster_labels(string_model(&display_labels(locale, &cluster)));

    let passes: Vec<&str> = BadBlockPasses::ALL
        .iter()
        .map(|pass| pass.label())
        .collect();
    ui.set_bad_block_pass_labels(string_model(&display_labels(locale, &passes)));

    let sizes: Vec<&str> = SizeUnit::ALL.iter().map(|unit| unit.label()).collect();
    ui.set_size_unit_labels(string_model(&display_labels(locale, &sizes)));

    let speeds: Vec<&str> = SpeedUnit::ALL.iter().map(|unit| unit.label()).collect();
    ui.set_speed_unit_labels(string_model(&display_labels(locale, &speeds)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales_resolve_to_a_catalog() {
        assert_eq!(resolve_system(Some("zh_CN.UTF-8")), "zh_CN");
        assert_eq!(resolve_system(Some("zh-TW")), "zh_CN");
        assert_eq!(resolve_system(Some("en_US.UTF-8")), "en");
        assert_eq!(resolve_system(None), "en");
    }

    #[test]
    fn display_translates_known_phrases_and_keeps_everything_else() {
        assert_eq!(display("zh_CN", "Write image"), "写入镜像");
        assert_eq!(display("zh_CN", "FAT32 (unavailable)"), "FAT32（不可用）");
        assert_eq!(display("zh_CN", "GPT"), "GPT");
        assert_eq!(
            display("zh_CN", "some future message"),
            "some future message"
        );
        assert_eq!(display("en", "Write image"), "Write image");
    }
}
