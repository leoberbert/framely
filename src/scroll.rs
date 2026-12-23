//! Scrolling capture: wheel-scroll a window or control, grab frames and stitch them vertically.

use crate::img::{settled, Push, Shot, Stitcher};
use crate::win::{self, Rect4};
use std::time::{Duration, Instant};

/// Hard ceiling so a never-ending feed cannot exhaust memory.
pub const MAX_HEIGHT: u32 = 60_000;
const NOTCH: i32 = 120;
/// How long an application may take to start scrolling before the content counts as still.
const LATE_REACTION: Duration = Duration::from_millis(300);
const VK_ESCAPE: i32 = 0x1B;
const VK_SPACE: i32 = 0x20;

pub struct Outcome {
    pub shot: Shot,
    /// False when nothing moved and `shot` is just the visible part.
    pub scrolled: bool,
}

/// The scrolled region: how to look at it, turn the wheel over it and hear the user's stop.
pub trait Target {
    fn frame(&mut self) -> Result<Shot, String>;
    /// Turn the wheel over the region; negative notches scroll up.
    fn wheel(&mut self, notches: i32) -> Result<(), String>;
    fn wait(&mut self, time: Duration) -> Result<(), String>;
    /// The user asked to stop (Esc or Space).
    fn stopped(&mut self) -> bool;
    fn set_text(&mut self, text: &str) -> Result<(), String>;
}

/// Win32 and X11: global pointer, keyboard state and screen grabs.
struct Desktop {
    rect: Rect4,
    notice: Option<win::Notice>,
}

impl Desktop {
    fn open(rect: Rect4) -> Result<Desktop, String> {
        let wa = win::work_area();
        let mut d = Desktop {
            rect,
            notice: win::Notice::show(
                "Rolando… pressione Esc para parar",
                (wa.0 + (wa.2 - 340) / 2, wa.1 + wa.3 - 24, 340, 22),
            ),
        };
        // The click that picked the target may still be held; releasing mid-drag would select text.
        let limit = Instant::now() + Duration::from_secs(3);
        while win::key_down(0x01) && Instant::now() < limit {
            d.wait(Duration::from_millis(20))?;
        }
        let (x, y, w, h) = rect;
        win::set_cursor_pos(x + w / 2, y + h / 2);
        Ok(d)
    }
}

impl Target for Desktop {
    fn frame(&mut self) -> Result<Shot, String> {
        let (x, y, w, h) = self.rect;
        win::capture_rect(x, y, w, h, false)
    }
    fn wheel(&mut self, notches: i32) -> Result<(), String> {
        win::wheel(-NOTCH * notches);
        Ok(())
    }
    fn wait(&mut self, time: Duration) -> Result<(), String> {
        let end = Instant::now() + time;
        while Instant::now() < end {
            if let Some(n) = &self.notice {
                n.pump();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    }
    fn stopped(&mut self) -> bool {
        win::key_down(VK_ESCAPE) || win::key_down(VK_SPACE)
    }
    fn set_text(&mut self, text: &str) -> Result<(), String> {
        if let Some(n) = &self.notice {
            n.set_text(text);
        }
        Ok(())
    }
}

/// Capture one frame and wait until it stops changing (smooth scrolling animations settle).
fn grab(t: &mut impl Target) -> Result<Shot, String> {
    let mut prev = t.frame()?;
    for _ in 0..10 {
        t.wait(Duration::from_millis(30))?;
        let next = t.frame()?;
        if settled(&prev, &next) {
            return Ok(next);
        }
        prev = next;
    }
    Ok(prev)
}

/// Diagnostic log enabled by `FRAMELY_TRACE=<file>`; used by the parity tests.
fn trace(msg: &str) {
    if let Some(path) = std::env::var_os("FRAMELY_TRACE") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}

/// With tracing on, save a frame next to the log so mismatches can be inspected offline.
fn trace_frame(name: &str, shot: &Shot) {
    if let Some(path) = std::env::var_os("FRAMELY_TRACE") {
        let dir = std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_path_buf());
        if let (Some(dir), Ok(png)) = (dir, crate::img::encode(shot, crate::img::Format::Png, 90)) {
            let _ = std::fs::write(dir.join(name), png);
        }
    }
}

/// Scroll the content under `rect` with the mouse wheel until the end, Esc or Space. On Wayland
/// the wheel turns where the pointer is, when that is inside `rect`; otherwise at its centre.
pub fn capture(rect: Rect4, interval_ms: u64) -> Result<Outcome, String> {
    #[cfg(not(windows))]
    if win::session_is_wayland() {
        return run(
            &mut crate::scroll_wayland::Session::open(rect)?,
            interval_ms,
        );
    }
    run(&mut Desktop::open(rect)?, interval_ms)
}

fn run(target: &mut impl Target, interval_ms: u64) -> Result<Outcome, String> {
    let interval = Duration::from_millis(interval_ms);
    target.wait(Duration::from_millis(250))?;
    let first = grab(target)?;
    let view_h = first.h as f32;
    trace_frame("frame0.png", &first);
    trace(&format!("start first={}x{}", first.w, first.h));
    let mut stitcher = Stitcher::new(first);
    let mut frames = 1;
    let mut notches: i32 = 1;
    let mut same = 0;
    loop {
        if target.stopped() {
            break;
        }
        if stitcher.height() >= MAX_HEIGHT {
            break;
        }
        target.wheel(notches)?;
        trace(&format!("wheel notches={notches}"));
        target.wait(interval)?;
        let frame = grab(target)?;
        trace_frame(&format!("frame{frames}.png"), &frame);
        let mut pushed = stitcher.push(frame);
        if pushed == Push::Same {
            // The end, or an application that has not reacted to the wheel yet: look again later.
            target.wait(LATE_REACTION)?;
            pushed = stitcher.push(grab(target)?);
        }
        trace(&format!("push -> {pushed:?} total={}", stitcher.height()));
        match pushed {
            Push::Added(d) => {
                same = 0;
                frames += 1;
                // Aim for roughly half a viewport per step: enough overlap to match, few frames.
                let ideal = notches as f32 * (view_h / 2.0) / d as f32;
                // A step cut short by the end or by a slow animation must not cause a leap.
                notches = (ideal.round() as i32).clamp(1, (notches * 3).min(40));
                target.set_text(&format!(
                    "Rolando… {} px — Esc para parar",
                    stitcher.height()
                ))?;
            }
            Push::Same => {
                // Once the page has scrolled, a turn of the wheel that moves nothing is its end.
                same += 1;
                if frames > 1 || same >= 2 {
                    break;
                }
            }
            Push::NoOverlap => {
                // Scrolled too far for the frames to overlap: step back and use smaller steps.
                target.wheel(-notches)?;
                target.wait(interval)?;
                if notches == 1 {
                    break;
                }
                notches = (notches / 2).max(1);
                same = 0;
            }
        }
    }
    Ok(Outcome {
        shot: stitcher.finish(),
        scrolled: frames > 1,
    })
}
