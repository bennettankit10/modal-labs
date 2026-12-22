//! Windows registry read helpers for Modal Labs.

pub const APP_KEY: &str = "Software\\Modal\\Modal Labs";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Modal Labs";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Modal Labs") },
        RegValue { name: "Version",     value: String::from("v4.5.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Modal Labs") },
        RegValue { name: "Publisher",       value: String::from("Modal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Modal Labs\\uninstall.exe\"") },
    ]
}
