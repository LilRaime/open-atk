/* Persistent user preferences, OS startup integration, and desktop notifications. */

#![allow(dead_code)]

use crate::models::MouseColor;

/* Returns the OS-appropriate application data directory for OpenATK config and profiles */
pub fn app_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    let dir = std::env::var_os("APPDATA")
        .map(|base| std::path::PathBuf::from(base).join("open-atk"))
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    #[cfg(not(target_os = "windows"))]
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })
        .map(|base| base.join("open-atk"))
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    if !cfg!(test) {
        let _ = std::fs::create_dir_all(&dir);
    }
    dir
}

/* Returns the OS-appropriate path for persistent user preferences (JSON) */
fn get_prefs_path() -> std::path::PathBuf {
    app_data_dir().join("preferences.json")
}

fn default_true() -> bool {
    true
}

/* User preferences persisted to disk */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppPreferences {
    /* Maps device ID or model name to preferred mouse color */
    #[serde(default)]
    pub device_colors: std::collections::HashMap<String, MouseColor>,
    /* Minimize to system tray on window close button click */
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    /* Launch on operating system startup */
    #[serde(default)]
    pub run_on_startup: bool,
    /* Desktop toast notification when mouse battery drops below 15% */
    #[serde(default = "default_true")]
    pub low_battery_warning: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            device_colors: std::collections::HashMap::new(),
            minimize_to_tray: true,
            run_on_startup: false,
            low_battery_warning: true,
        }
    }
}

impl AppPreferences {
    pub fn load() -> Self {
        let path = get_prefs_path();
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(prefs) = serde_json::from_str::<AppPreferences>(&content) {
                return prefs;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = get_prefs_path();
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, content);
        }
    }

    pub fn get_color(&self, id: &str, model_name: &str) -> MouseColor {
        /* Prioritize model_name so color persists seamlessly across wired and wireless connections */
        if !model_name.is_empty() {
            if let Some(&color) = self.device_colors.get(model_name) {
                return color;
            }
        }
        if let Some(&color) = self.device_colors.get(id) {
            color
        } else {
            MouseColor::White
        }
    }

    pub fn set_device_color(&mut self, id: &str, model_name: &str, color: MouseColor) {
        if !id.is_empty() {
            self.device_colors.insert(id.to_string(), color);
        }
        if !model_name.is_empty() {
            self.device_colors.insert(model_name.to_string(), color);
        }
        self.save();
    }

    /* Enables or disables automatic launch on operating system startup */
    pub fn apply_startup(&mut self, enabled: bool) {
        self.run_on_startup = enabled;
        self.save();
        set_system_autorun(enabled);
    }
}

/* Native Win32 registry helpers so startup toggling never spawns a slow reg.exe child process */
#[cfg(windows)]
mod windows_reg {
    use std::os::windows::ffi::OsStrExt;

    pub type Hkey = isize;
    pub const HKEY_CURRENT_USER: Hkey = (0x8000_0001_u32 as i32) as isize;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: i32 = 0;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: Hkey,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut Hkey,
        ) -> i32;
        fn RegSetValueExW(
            hkey: Hkey,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;
        fn RegDeleteValueW(hkey: Hkey, lp_value_name: *const u16) -> i32;
        fn RegCloseKey(hkey: Hkey) -> i32;
    }

    pub fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn set_run_key(enabled: bool, exe_path: &str) {
        let sub_key = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let val_name = to_wide("OpenATK");
        let mut hkey: Hkey = 0;

        unsafe {
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                sub_key.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            ) == ERROR_SUCCESS
            {
                if enabled {
                    let cmd = format!("\"{}\" --minimized", exe_path);
                    let wide_cmd = to_wide(&cmd);
                    let byte_len = (wide_cmd.len() * std::mem::size_of::<u16>()) as u32;
                    let _ = RegSetValueExW(
                        hkey,
                        val_name.as_ptr(),
                        0,
                        REG_SZ,
                        wide_cmd.as_ptr() as *const u8,
                        byte_len,
                    );
                } else {
                    let _ = RegDeleteValueW(hkey, val_name.as_ptr());
                }
                let _ = RegCloseKey(hkey);
            }
        }
    }
}

/* Configure operating system startup registry or desktop file off the UI thread */
pub fn set_system_autorun(enabled: bool) {
    #[cfg(windows)]
    {
        if let Ok(exe_path) = std::env::current_exe() {
            let exe_str = exe_path.to_string_lossy().into_owned();
            std::thread::spawn(move || {
                windows_reg::set_run_key(enabled, &exe_str);
            });
        }
    }

    #[cfg(not(windows))]
    {
        std::thread::spawn(move || {
            if let Some(config_dir) = std::env::var_os("XDG_CONFIG_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
                })
            {
                let autostart_dir = config_dir.join("autostart");
                let _ = std::fs::create_dir_all(&autostart_dir);
                let dest = autostart_dir.join("open-atk.desktop");
                if enabled {
                    let desktop_entry = "[Desktop Entry]\nName=OpenATK\nExec=open-atk --minimized\nType=Application\nHidden=false\n";
                    let _ = std::fs::write(dest, desktop_entry);
                } else {
                    let _ = std::fs::remove_file(dest);
                }
            }
        });
    }
}

/* Displays a native desktop notification */
pub fn show_desktop_notification(title: &str, message: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let script = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
             $template = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
             $textNodes = $template.GetElementsByTagName('text'); \
             $textNodes.Item(0).AppendChild($template.CreateTextNode('{}')) > $null; \
             $textNodes.Item(1).AppendChild($template.CreateTextNode('{}')) > $null; \
             $toast = [Windows.UI.Notifications.ToastNotification]::new($template); \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('OpenATK').Show($toast);",
            title.replace('\'', "''"),
            message.replace('\'', "''")
        );
        let _ = std::process::Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .spawn();
    }

    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("notify-send")
            .args(["-u", "critical", "-a", "OpenATK", title, message])
            .spawn();
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::windows_reg;

    #[test]
    fn test_windows_reg_encoding_and_hkey() {
        let wide = windows_reg::to_wide("OpenATK");
        assert_eq!(wide.last(), Some(&0_u16));
        assert_eq!(wide.len(), 8);
        assert_eq!(windows_reg::HKEY_CURRENT_USER as u32, 0x8000_0001_u32);
    }
}
