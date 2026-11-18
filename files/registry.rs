//! Windows registry read helpers for Writer Duet Pro.

pub const APP_KEY: &str = "Software\\Writer\\Writer Duet Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Writer Duet Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Writer Duet Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Writer Duet Pro") },
        RegValue { name: "Publisher",       value: String::from("Writer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Writer Duet Pro\\uninstall.exe\"") },
    ]
}
