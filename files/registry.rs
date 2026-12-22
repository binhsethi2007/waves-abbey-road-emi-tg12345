//! Windows registry read helpers for Waves Abbey Road Emi Tg12345.

pub const APP_KEY: &str = "Software\\Waves\\Waves Abbey Road Emi Tg12345";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Abbey Road Emi Tg12345";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Abbey Road Emi Tg12345") },
        RegValue { name: "Version",     value: String::from("v4.7.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Abbey Road Emi Tg12345") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Abbey Road Emi Tg12345\\uninstall.exe\"") },
    ]
}
