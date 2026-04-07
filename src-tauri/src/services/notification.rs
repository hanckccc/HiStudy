// src/services/notification.rs
use notify_rust::Notification;

pub struct NotificationService;

impl NotificationService {
    /// 发送桌面通知
    pub fn notify(title: &str, body: &str) -> Result<(), String> {
        Notification::new()
            .summary(title)
            .body(body)
            .show()
            .map_err(|e| format!("通知发送失败: {}", e))?;

        Ok(())
    }

    /// 发送带音效的通知（如果系统支持）
    pub fn notify_with_sound(title: &str, body: &str, sound: &str) -> Result<(), String> {
        Notification::new()
            .summary(title)
            .body(body)
            .sound_name(sound)  // macOS/Linux 支持
            .show()
            .map_err(|e| format!("通知发送失败: {}", e))?;

        Ok(())
    }
}