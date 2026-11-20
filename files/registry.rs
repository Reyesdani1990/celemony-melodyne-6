//! Windows registry read helpers for Celemony Melodyne 6.

pub const APP_KEY: &str = "Software\\Celemony\\Celemony Melodyne 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Celemony Melodyne 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Celemony Melodyne 6") },
        RegValue { name: "Version",     value: String::from("v3.5.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Celemony Melodyne 6") },
        RegValue { name: "Publisher",       value: String::from("Celemony") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Celemony Melodyne 6\\uninstall.exe\"") },
    ]
}
