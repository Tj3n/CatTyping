//! The message boxes of a failed start or a failed switch to administrator (Windows).

pub(crate) fn win_admin_restart_alert_text(lang: &str, kind: &str, detail: Option<&str>) -> (String, String) {
    let suffix = detail
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\n\n({})", s.trim()))
        .unwrap_or_default();
    match (lang, kind) {
        ("zh-TW", "handoff_timeout") => (
            "CatTyping 無法切換為管理員模式".to_string(),
            format!(
                "新的管理員實例未能順利啟動，已保留目前執行中的 CatTyping。\n如需管理員權限，請先完全退出 CatTyping，再右鍵以管理員身分執行。{}",
                suffix
            ),
        ),
        ("zh-TW", "lock_busy") => (
            "CatTyping 重新啟動交接逾時".to_string(),
            format!(
                "舊的 CatTyping 實例仍佔用單實例鎖，新的實例無法接管並已取消啟動。\n請先完全退出原本的 CatTyping 後再試一次。{}",
                suffix
            ),
        ),
        ("zh-TW", "startup_error") => (
            "CatTyping 啟動失敗".to_string(),
            format!("CatTyping 初始化視窗或 WebView2 時發生錯誤。{}", suffix),
        ),
        ("ja-JP", "handoff_timeout") => (
            "CatTyping 管理者モードへの切り替えに失敗".to_string(),
            format!(
                "管理者権限の新しいインスタンスが起動しなかったため、現在の CatTyping を維持しました。\n完全に終了してから右クリックで「管理者として実行」をお試しください。{}",
                suffix
            ),
        ),
        ("ja-JP", "lock_busy") => (
            "CatTyping 再起動の引き継ぎがタイムアウト".to_string(),
            format!(
                "以前の CatTyping がまだ終了していないため、新しいインスタンスを起動できませんでした。\n一度終了してから再度起動してください。{}",
                suffix
            ),
        ),
        ("ja-JP", "startup_error") => (
            "CatTyping の起動に失敗".to_string(),
            format!("ウィンドウまたは WebView2 の初期化中にエラーが発生しました。{}", suffix),
        ),
        ("ko-KR", "handoff_timeout") => (
            "CatTyping 관리자 모드 전환 실패".to_string(),
            format!(
                "새 관리자 인스턴스가 정상적으로 시작되지 않아 현재 CatTyping을 계속 유지했습니다.\n완전히 종료한 뒤 마우스 오른쪽 버튼으로 '관리자 권한으로 실행'을 시도해 주세요.{}",
                suffix
            ),
        ),
        ("ko-KR", "lock_busy") => (
            "CatTyping 재시작 인수 시간 초과".to_string(),
            format!(
                "이전 CatTyping 인스턴스가 아직 종료되지 않아 새 인스턴스를 시작하지 못했습니다.\n기존 CatTyping을 완전히 종료한 뒤 다시 실행해 주세요.{}",
                suffix
            ),
        ),
        ("ko-KR", "startup_error") => (
            "CatTyping 시작 실패".to_string(),
            format!("창 또는 WebView2 초기화 중 오류가 발생했습니다.{}", suffix),
        ),
        ("vi-VN", "handoff_timeout") => (
            "CatTyping không chuyển được sang quyền Quản trị viên".to_string(),
            format!(
                "Bản CatTyping với quyền Quản trị viên không khởi động xong, nên bản đang chạy được giữ lại.\nĐể chạy với quyền Quản trị viên, hãy thoát hẳn CatTyping rồi nhấp chuột phải và chọn \"Run as administrator\".{}",
                suffix
            ),
        ),
        ("vi-VN", "lock_busy") => (
            "CatTyping khởi động lại quá lâu".to_string(),
            format!(
                "Bản CatTyping trước vẫn chưa thoát, nên bản mới không khởi động được.\nHãy thoát hẳn CatTyping rồi mở lại.{}",
                suffix
            ),
        ),
        ("vi-VN", "startup_error") => (
            "CatTyping không khởi động được".to_string(),
            format!("CatTyping gặp lỗi khi khởi tạo cửa sổ hoặc WebView2.{}", suffix),
        ),
        ("zh-CN", "handoff_timeout") => (
            "CatTyping 管理员重启未完成".to_string(),
            format!(
                "新的管理员实例未能顺利启动，已为你保留当前运行中的 CatTyping。\n如需管理员权限，请先完全退出 CatTyping，再右键选择「以管理员身份运行」。{}",
                suffix
            ),
        ),
        ("zh-CN", "lock_busy") => (
            "CatTyping 重启交接超时".to_string(),
            format!(
                "旧的 CatTyping 实例尚未完全退出并释放单实例锁，新实例未能接管。\n请先完全退出旧实例后重新启动。{}",
                suffix
            ),
        ),
        ("zh-CN", "startup_error") => (
            "CatTyping 启动失败".to_string(),
            format!("CatTyping 初始化窗口或 WebView2 时发生错误。{}", suffix),
        ),
        (_, "handoff_timeout") => (
            "CatTyping Admin Restart Failed".to_string(),
            format!(
                "The elevated CatTyping instance did not finish starting, so the current instance was kept running.\nTo run as administrator, fully quit CatTyping first and then choose \"Run as administrator\".{}",
                suffix
            ),
        ),
        (_, "lock_busy") => (
            "CatTyping Restart Handoff Timed Out".to_string(),
            format!(
                "The previous CatTyping instance is still holding the single-instance lock, so the new instance could not take over.\nPlease fully quit CatTyping and launch it again.{}",
                suffix
            ),
        ),
        _ => (
            "CatTyping Failed to Start".to_string(),
            format!("CatTyping failed to initialize its window or WebView2 runtime.{}", suffix),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_text_is_chinese_only_in_chinese() {
        let han = |s: &str| s.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
        for kind in ["handoff_timeout", "lock_busy", "startup_error"] {
            for lang in ["en-US", "es-ES", "pt-BR", "ru-RU", "de-DE", "vi-VN"] {
                let (title, body) = win_admin_restart_alert_text(lang, kind, Some("E5"));
                assert!(!han(&title) && !han(&body), "{lang} {kind}: {title}");
                assert!(body.ends_with("(E5)"), "{lang} {kind}");
            }
            assert!(han(&win_admin_restart_alert_text("zh-CN", kind, None).0));
            assert_ne!(win_admin_restart_alert_text("vi-VN", kind, None), win_admin_restart_alert_text("en-US", kind, None));
        }
    }
}
