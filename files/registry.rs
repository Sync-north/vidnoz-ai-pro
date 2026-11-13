//! Windows registry read helpers for Vidnoz Ai Pro.

pub const APP_KEY: &str = "Software\\Vidnoz\\Vidnoz Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vidnoz Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vidnoz Ai Pro") },
        RegValue { name: "Version",     value: String::from("v2.4.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vidnoz Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Vidnoz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vidnoz Ai Pro\\uninstall.exe\"") },
    ]
}
