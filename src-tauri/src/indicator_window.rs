use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const INDICATOR_WINDOW_LABEL: &str = "indicator";
const INDICATOR_WIDTH: f64 = 180.0;
const INDICATOR_HEIGHT: f64 = 56.0;
const DOCK_OFFSET: f64 = 90.0; // Distance from bottom of screen

#[derive(Clone, serde::Serialize)]
pub struct IndicatorState {
    pub state: String,
    pub message: Option<String>,
}

/// Creates the indicator window if it doesn't exist.
/// The window starts hidden and positioned above the dock.
pub fn create_indicator_window(app: &AppHandle) -> Result<(), String> {
    // Check if window already exists
    if app.get_webview_window(INDICATOR_WINDOW_LABEL).is_some() {
        return Ok(());
    }

    let url = WebviewUrl::App("indicator.html".into());

    let window = WebviewWindowBuilder::new(app, INDICATOR_WINDOW_LABEL, url)
        .title("Status Indicator")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .inner_size(INDICATOR_WIDTH, INDICATOR_HEIGHT)
        .visible(false)
        .build()
        .map_err(|e: tauri::Error| e.to_string())?;

    // Position the window centered above the dock
    position_indicator_window(&window)?;

    Ok(())
}

/// Positions the indicator window centered horizontally, above the dock.
fn position_indicator_window(window: &tauri::WebviewWindow) -> Result<(), String> {
    // Get the primary monitor
    let monitor = window
        .primary_monitor()
        .map_err(|e| e.to_string())?
        .ok_or("No primary monitor found")?;

    let screen_size = monitor.size();
    let scale_factor = monitor.scale_factor();

    // Calculate position (centered horizontally, above dock)
    let x = (screen_size.width as f64 / scale_factor - INDICATOR_WIDTH) / 2.0;
    let y = screen_size.height as f64 / scale_factor - DOCK_OFFSET - INDICATOR_HEIGHT;

    window
        .set_position(tauri::LogicalPosition::new(x, y))
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Shows the indicator window with the specified state.
pub fn show_indicator(app: &AppHandle, state: &str, message: Option<&str>) -> Result<(), String> {
    // Create window if it doesn't exist
    create_indicator_window(app)?;

    let window = app
        .get_webview_window(INDICATOR_WINDOW_LABEL)
        .ok_or("Indicator window not found")?;

    // Send state to the window
    let payload = IndicatorState {
        state: state.to_string(),
        message: message.map(|s| s.to_string()),
    };

    app.emit_to(INDICATOR_WINDOW_LABEL, "indicator-state", payload)
        .map_err(|e| e.to_string())?;

    // Show the window
    window.show().map_err(|e| e.to_string())?;

    Ok(())
}

/// Hides the indicator window.
pub fn hide_indicator(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(INDICATOR_WINDOW_LABEL) {
        app.emit_to(INDICATOR_WINDOW_LABEL, "indicator-hide", ())
            .map_err(|e| e.to_string())?;

        // Small delay to allow fade-out animation
        std::thread::spawn({
            let window = window.clone();
            move || {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let _ = window.hide();
            }
        });
    }
    Ok(())
}

/// Updates the indicator state without changing visibility.
pub fn set_indicator_state(app: &AppHandle, state: &str, message: Option<&str>) -> Result<(), String> {
    if app.get_webview_window(INDICATOR_WINDOW_LABEL).is_some() {
        let payload = IndicatorState {
            state: state.to_string(),
            message: message.map(|s| s.to_string()),
        };

        app.emit_to(INDICATOR_WINDOW_LABEL, "indicator-state", payload)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Shows "done" state and auto-hides after the specified delay.
pub fn show_done_and_hide(app: AppHandle, message: Option<String>, delay_ms: u64) {
    let _ = show_indicator(&app, "done", message.as_deref());

    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        let _ = hide_indicator(&app);
    });
}

/// Shows "error" state and auto-hides after the specified delay.
pub fn show_error_and_hide(app: AppHandle, message: Option<String>, delay_ms: u64) {
    let _ = show_indicator(&app, "error", message.as_deref());

    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        let _ = hide_indicator(&app);
    });
}
