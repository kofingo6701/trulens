//! Windows registry read helpers for Trulens.

pub const APP_KEY: &str = "Software\\Trulens\\Trulens";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Trulens";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Trulens") },
        RegValue { name: "Version",     value: String::from("v1.7.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Trulens") },
        RegValue { name: "Publisher",       value: String::from("Trulens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Trulens\\uninstall.exe\"") },
    ]
}
