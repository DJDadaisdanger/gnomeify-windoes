//! Local, best-effort Chrome hostname sampling. Never persist URL paths or queries.
use smooth_core::date::Date;
use smooth_platform::{util, wins};
use std::{sync::mpsc::{self, Receiver}, time::{Duration, Instant}};
use windows::Win32::{System::{Com::{CoCreateInstance, CLSCTX_INPROC_SERVER}, Variant::VARIANT}, UI::Accessibility::*};

fn hostname(value: &str) -> Option<String> {
    let s = value.trim();
    let s = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
    let authority = s.split(['/', '?', '#']).next()?;
    if authority.contains('@') { return None; }
    let host = authority.split(':').next()?.trim_end_matches('.').to_ascii_lowercase();
    if host.len() > 253 || !host.contains('.') || !host.split('.').all(|part| !part.is_empty() && part.len() <= 63 && !part.starts_with('-') && !part.ends_with('-') && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) { return None; }
    Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
}

fn read(auto: &IUIAutomation2, h: isize) -> Option<String> {
    unsafe {
        let root = auto.ElementFromHandle(util::hwnd(h)).ok()?;
        let condition = auto.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from("Address and search bar")).ok()?;
        let edit = root.FindFirst(TreeScope_Descendants, &condition).ok()?;
        if edit.CurrentControlType().ok()? != UIA_EditControlTypeId || edit.CurrentIsOffscreen().ok()?.as_bool() || edit.CurrentHasKeyboardFocus().ok()?.as_bool() { return None; }
        let pattern = edit.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).ok()?;
        hostname(&pattern.CurrentValue().ok()?.to_string())
    }
}

fn sample(auto: &IUIAutomation2) -> Option<(isize, String)> {
    if util::idle_seconds() >= 180 { return None; }
    let h = wins::foreground();
    if h == 0 || wins::class_of(h) != "Chrome_WidgetWin_1" { return None; }
    let exe = util::process_path(wins::pid(util::hwnd(h)))?;
    if !exe.to_ascii_lowercase().ends_with("\\chrome.exe") { return None; }
    // Best effort only: localized/private-window titles may not expose this marker.
    let title = wins::title(h).to_ascii_lowercase();
    if title.contains("incognito") || title.contains("guest") { return None; }
    let host = read(auto, h)?;
    (wins::foreground() == h).then_some((h, host))
}

pub fn start() -> Receiver<(Date, String, i64)> {
    let (tx, rx) = mpsc::channel();
    util::thread("website time", move || {
        let auto: IUIAutomation2 = match unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) } { Ok(a) => a, Err(_) => return };
        unsafe { let _ = auto.SetConnectionTimeout(500); let _ = auto.SetTransactionTimeout(500); }
        let mut previous = None;
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(3));
            let current = sample(&auto);
            let now = Instant::now();
            let elapsed = now.duration_since(last).as_secs() as i64;
            last = now;
            let day = Date::of(util::local_now());
            // Only count intervals bounded by matching observations; transitions are omitted.
            if let Some((h, host)) = &current {
                if previous.as_ref() == Some(&(*h, host.clone(), day)) && (1..=5).contains(&elapsed) {
                    if tx.send((day, host.clone(), elapsed)).is_err() { break; }
                }
            }
            previous = current.map(|(h, host)| (h, host, day));
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::hostname;
    #[test] fn domains_only() {
        assert_eq!(hostname("https://www.youtube.com/watch?v=secret"), Some("youtube.com".into()));
        assert_eq!(hostname("chatgpt.com/c/private"), Some("chatgpt.com".into()));
        assert_eq!(hostname("chrome://settings"), None);
        assert_eq!(hostname("search words"), None);
        assert_eq!(hostname("https://user@host.com"), None);
    }
}
