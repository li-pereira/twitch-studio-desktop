//! Windows registry read helpers for Twitch Studio Desktop.

pub const APP_KEY: &str = "Software\\Twitch\\Twitch Studio Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Twitch Studio Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Twitch Studio Desktop") },
        RegValue { name: "Version",     value: String::from("v4.5.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Twitch Studio Desktop") },
        RegValue { name: "Publisher",       value: String::from("Twitch") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Twitch Studio Desktop\\uninstall.exe\"") },
    ]
}
