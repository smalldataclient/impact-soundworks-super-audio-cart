//! Windows registry read helpers for Impact Soundworks Super Audio Cart.

pub const APP_KEY: &str = "Software\\Impact\\Impact Soundworks Super Audio Cart";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Impact Soundworks Super Audio Cart";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Impact Soundworks Super Audio Cart") },
        RegValue { name: "Version",     value: String::from("v3.2.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Impact Soundworks Super Audio Cart") },
        RegValue { name: "Publisher",       value: String::from("Impact") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Impact Soundworks Super Audio Cart\\uninstall.exe\"") },
    ]
}
