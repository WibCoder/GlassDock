//! Pure, platform-independent geometry used by the native window loop.
//! Kept free of Win32 calls so the docking, snapping, hit-test and
//! fullscreen rules can be unit-tested.

use std::time::Duration;

use crate::models::{DockPosition, HitRegion};

pub const EDGE_MARGIN: i32 = 8;
pub const SNAP_DISTANCE: f64 = 32.0;
/// Cursor distance (physical px) beyond which the loop may slow down.
pub const NEAR_DISTANCE: i32 = 96;

pub const POLL_ACTIVE: Duration = Duration::from_millis(16);
pub const POLL_EXPANDED_FAR: Duration = Duration::from_millis(33);
pub const POLL_IDLE_FAR: Duration = Duration::from_millis(100);
pub const POLL_HIDDEN: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Bounds {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }

    /// Chebyshev distance from a point to this rectangle (0 when inside).
    pub fn distance_to(&self, x: i32, y: i32) -> i32 {
        let dx = (self.left - x).max(x - (self.right - 1)).max(0);
        let dy = (self.top - y).max(y - (self.bottom - 1)).max(0);
        dx.max(dy)
    }
}

/// Converts a DOM-relative hit region (CSS px) into screen pixels.
pub fn region_to_screen(outer_left: i32, outer_top: i32, region: &HitRegion, scale: f64) -> Bounds {
    Bounds {
        left: outer_left + (region.left * scale).round() as i32,
        top: outer_top + (region.top * scale).round() as i32,
        right: outer_left + ((region.left + region.width) * scale).round() as i32,
        bottom: outer_top + ((region.top + region.height) * scale).round() as i32,
    }
}

/// Window origin for a dock preset, clamped so at least 48 px stay on the work area.
pub fn preset_origin(
    position: DockPosition,
    work: Bounds,
    width: i32,
    height: i32,
    current: (i32, i32),
    saved: Option<(i32, i32)>,
) -> (i32, i32) {
    let (x, y) = match position {
        DockPosition::TopCenter => (work.left + (work.width() - width) / 2, work.top + 4),
        DockPosition::TopRight => (work.right - width - 12, work.top + 4),
        DockPosition::BottomRight => (work.right - width - 12, work.bottom - height - 4),
        DockPosition::FreeFloat => saved.unwrap_or(current),
    };
    (
        x.clamp(work.left - width + 48, work.right - 48),
        y.clamp(work.top - height + 48, work.bottom - 48),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapResult {
    pub left: i32,
    pub top: i32,
    pub flow_up: bool,
}

/// Magnetic edge snapping after a drag. `outer` is the window, `capsule`
/// the compact pill inside it, both in screen pixels.
pub fn compute_snap(
    mut outer: Bounds,
    mut capsule: Bounds,
    work: Bounds,
    scale: f64,
    previous_flow_up: bool,
) -> SnapResult {
    let capsule_width = capsule.width();
    let capsule_height = capsule.height();
    let flow_up = (capsule.top + capsule.bottom) / 2 > (work.top + work.bottom) / 2;
    if flow_up != previous_flow_up {
        // The capsule moves to the other end of the window; shift the window
        // so the capsule itself stays where the user dropped it.
        let delta =
            (outer.height() as f64 - capsule_height as f64 - 20.0 * scale).round() as i32;
        let shift = if flow_up { -delta } else { delta };
        outer.top += shift;
        outer.bottom += shift;
    }

    let left_gap = capsule.left - work.left - EDGE_MARGIN;
    let center_gap = (capsule.left + capsule.right - work.left - work.right) / 2;
    let right_gap = work.right - capsule.right - EDGE_MARGIN;
    let gaps = [left_gap, center_gap, right_gap];
    let nearest = gaps
        .iter()
        .enumerate()
        .min_by_key(|(_, gap)| gap.abs())
        .map(|(index, _)| index)
        .unwrap_or(0);
    if gaps[nearest].abs() as f64 <= SNAP_DISTANCE * scale {
        let adjustment = match nearest {
            0 => -left_gap,
            1 => -center_gap,
            _ => right_gap,
        };
        outer.left += adjustment;
        capsule.left += adjustment;
        capsule.right += adjustment;
    }

    let vertical_gap = if flow_up {
        work.bottom - capsule.bottom - EDGE_MARGIN
    } else {
        capsule.top - work.top - EDGE_MARGIN
    };
    if vertical_gap.abs() as f64 <= SNAP_DISTANCE * scale {
        let adjustment = if flow_up { vertical_gap } else { -vertical_gap };
        outer.top += adjustment;
        capsule.top += adjustment;
        capsule.bottom += adjustment;
    }

    let clamped_left = capsule.left.clamp(
        work.left + 4,
        (work.right - capsule_width - 4).max(work.left + 4),
    );
    let clamped_top = capsule.top.clamp(
        work.top + 4,
        (work.bottom - capsule_height - 4).max(work.top + 4),
    );
    SnapResult {
        left: outer.left + clamped_left - capsule.left,
        top: outer.top + clamped_top - capsule.top,
        flow_up,
    }
}

/// A foreground window is treated as fullscreen when it covers the whole
/// monitor and has no caption (borderless) or is a popup.
pub fn looks_fullscreen(window: Bounds, monitor: Bounds, has_caption: bool, is_popup: bool) -> bool {
    let covers = window.left <= monitor.left + 1
        && window.top <= monitor.top + 1
        && window.right >= monitor.right - 1
        && window.bottom >= monitor.bottom - 1;
    covers && (!has_caption || is_popup)
}

/// How long the native loop should sleep before the next iteration.
pub fn poll_interval(
    dragging: bool,
    visible: bool,
    cursor_distance: i32,
    expanded: bool,
) -> Duration {
    if dragging {
        POLL_ACTIVE
    } else if !visible {
        POLL_HIDDEN
    } else if cursor_distance <= NEAR_DISTANCE {
        POLL_ACTIVE
    } else if expanded {
        POLL_EXPANDED_FAR
    } else {
        POLL_IDLE_FAR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Bounds = Bounds { left: 0, top: 0, right: 1920, bottom: 1040 };

    fn region(left: f64, top: f64, width: f64, height: f64) -> HitRegion {
        HitRegion { id: "capsule".into(), left, top, width, height }
    }

    #[test]
    fn distance_is_zero_inside_and_grows_outside() {
        let b = Bounds { left: 100, top: 100, right: 200, bottom: 150 };
        assert_eq!(b.distance_to(150, 120), 0);
        assert_eq!(b.distance_to(90, 120), 10);
        assert_eq!(b.distance_to(150, 170), 21);
        assert_eq!(b.distance_to(0, 0), 100);
    }

    #[test]
    fn region_scales_with_dpi() {
        let r = region(10.0, 20.0, 100.0, 40.0);
        assert_eq!(
            region_to_screen(500, 300, &r, 1.5),
            Bounds { left: 515, top: 330, right: 665, bottom: 390 }
        );
        let screen = region_to_screen(0, 0, &r, 1.0);
        assert!(screen.contains(10, 20));
        assert!(!screen.contains(110, 20), "right edge is exclusive");
    }

    #[test]
    fn presets_place_window_on_work_area() {
        assert_eq!(preset_origin(DockPosition::TopCenter, WORK, 460, 650, (0, 0), None), (730, 4));
        assert_eq!(preset_origin(DockPosition::TopRight, WORK, 460, 650, (0, 0), None), (1448, 4));
        assert_eq!(preset_origin(DockPosition::BottomRight, WORK, 460, 650, (0, 0), None), (1448, 386));
    }

    #[test]
    fn free_float_prefers_saved_position_and_clamps() {
        assert_eq!(
            preset_origin(DockPosition::FreeFloat, WORK, 460, 650, (10, 10), Some((300, 200))),
            (300, 200)
        );
        assert_eq!(preset_origin(DockPosition::FreeFloat, WORK, 460, 650, (10, 10), None), (10, 10));
        // A position saved on a larger monitor is pulled back on screen.
        assert_eq!(
            preset_origin(DockPosition::FreeFloat, WORK, 460, 650, (0, 0), Some((5000, 5000))),
            (1872, 992)
        );
    }

    #[test]
    fn snaps_to_left_edge_within_distance() {
        let outer = Bounds { left: 0, top: 4, right: 460, bottom: 654 };
        let capsule = Bounds { left: 20, top: 14, right: 320, bottom: 52 };
        let result = compute_snap(outer, capsule, WORK, 1.0, false);
        assert!(!result.flow_up);
        // capsule.left should land on work.left + EDGE_MARGIN
        assert_eq!(result.left, -12);
        // capsule.top snaps from 14 to 8 → window moves up by 6
        assert_eq!(result.top, -2);
    }

    #[test]
    fn snaps_to_horizontal_center() {
        let outer = Bounds { left: 700, top: 300, right: 1160, bottom: 950 };
        let capsule = Bounds { left: 815, top: 310, right: 1115, bottom: 348 };
        let result = compute_snap(outer, capsule, WORK, 1.0, false);
        // capsule centre 965 → 960
        assert_eq!(result.left, 695);
        assert_eq!(result.top, 300, "far from top edge, no vertical snap");
    }

    #[test]
    fn no_snap_beyond_distance_but_stays_on_screen() {
        let outer = Bounds { left: 300, top: 200, right: 760, bottom: 850 };
        let capsule = Bounds { left: 400, top: 210, right: 700, bottom: 248 };
        let result = compute_snap(outer, capsule, WORK, 1.0, false);
        assert_eq!((result.left, result.top), (300, 200));
    }

    #[test]
    fn flips_flow_in_lower_half_and_keeps_capsule_in_place() {
        let outer = Bounds { left: 300, top: 600, right: 760, bottom: 1250 };
        let capsule = Bounds { left: 400, top: 700, right: 700, bottom: 738 };
        let result = compute_snap(outer, capsule, WORK, 1.0, false);
        assert!(result.flow_up);
        // window shifted up by 650 - 38 - 20 = 592
        assert_eq!(result.top, 8);
        assert_eq!(result.left, 300);
    }

    #[test]
    fn clamps_capsule_dragged_off_screen() {
        let outer = Bounds { left: 1800, top: 4, right: 2260, bottom: 654 };
        let capsule = Bounds { left: 1900, top: 200, right: 2200, bottom: 238 };
        let result = compute_snap(outer, capsule, WORK, 1.0, false);
        // too far for a snap; clamped so capsule.left = 1920 - 300 - 4 = 1616
        assert_eq!(result.left, 1800 + (1616 - 1900));
    }

    #[test]
    fn fullscreen_detection() {
        let monitor = Bounds { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert!(looks_fullscreen(monitor, monitor, false, false), "borderless fullscreen");
        assert!(looks_fullscreen(monitor, monitor, true, true), "popup fullscreen");
        assert!(!looks_fullscreen(monitor, monitor, true, false), "maximised captioned window");
        let windowed = Bounds { left: 100, top: 100, right: 1200, bottom: 900 };
        assert!(!looks_fullscreen(windowed, monitor, false, true));
    }

    #[test]
    fn polling_slows_down_when_idle_or_hidden() {
        assert_eq!(poll_interval(true, false, 5000, false), POLL_ACTIVE);
        assert_eq!(poll_interval(false, false, 0, true), POLL_HIDDEN);
        assert_eq!(poll_interval(false, true, 10, false), POLL_ACTIVE);
        assert_eq!(poll_interval(false, true, 500, true), POLL_EXPANDED_FAR);
        assert_eq!(poll_interval(false, true, 500, false), POLL_IDLE_FAR);
    }
}
