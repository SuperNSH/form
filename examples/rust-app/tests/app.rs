use std::time::SystemTime;

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

#[component]
pub fn TestApp() -> impl IntoElement {
    rust_app::screen()
}

fn start() -> Result<Headless, String> {
    let config = EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<TestApp>())
    };
    let mut app = Headless::start(config).map_err(|e| format!("the engine did not start: {e}"))?;
    app.wait_for("text:Not submitted")?;
    Ok(app)
}

#[test]
fn validation_blocks_a_short_password_and_a_valid_submit_reports_the_email() -> Result<(), String> {
    let mut app = start()?;
    app.type_text("id:email", "ada@example.com")
        .map_err(|e| e.to_string())?;
    app.type_text("id:password", "short")
        .map_err(|e| e.to_string())?;
    app.press("id:submit").map_err(|e| e.to_string())?;
    app.wait_for("text:At least 8 characters")?;

    app.type_text("id:password", "correct-horse")
        .map_err(|e| e.to_string())?;
    app.press("id:submit").map_err(|e| e.to_string())?;
    app.wait_for("text:Signed in as ada@example.com")?;
    Ok(())
}
