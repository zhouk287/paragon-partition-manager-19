//! Windows registry read helpers for Paragon Partition Manager 19.

pub const APP_KEY: &str = "Software\\Paragon\\Paragon Partition Manager 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Paragon Partition Manager 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Paragon Partition Manager 19") },
        RegValue { name: "Version",     value: String::from("v1.6.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Paragon Partition Manager 19") },
        RegValue { name: "Publisher",       value: String::from("Paragon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Paragon Partition Manager 19\\uninstall.exe\"") },
    ]
}
