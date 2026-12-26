//! Windows registry read helpers for Elgato 4K Capture Utility Hd60.

pub const APP_KEY: &str = "Software\\Elgato\\Elgato 4K Capture Utility Hd60";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Elgato 4K Capture Utility Hd60";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Elgato 4K Capture Utility Hd60") },
        RegValue { name: "Version",     value: String::from("v3.0.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Elgato 4K Capture Utility Hd60") },
        RegValue { name: "Publisher",       value: String::from("Elgato") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Elgato 4K Capture Utility Hd60\\uninstall.exe\"") },
    ]
}
