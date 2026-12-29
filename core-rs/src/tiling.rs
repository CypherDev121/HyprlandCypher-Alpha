//! Pure tiling layout math: `dwindle` and `master` (no OS calls, fully testable).

use crate::types::Rect;

/// Split `area` into two rects along `vertical` (true = left/right) with `gap` between them.
fn split(area: Rect, vertical: bool, gap: i32) -> (Rect, Rect) {
    if vertical {
        let usable = (area.w - gap).max(0);
        let first = usable / 2;
        let second = usable - first;
        (
            Rect::new(area.x, area.y, first, area.h),
            Rect::new(area.x + first + gap, area.y, second, area.h),
        )
    } else {
        let usable = (area.h - gap).max(0);
        let first = usable / 2;
        let second = usable - first;
        (
            Rect::new(area.x, area.y, area.w, first),
            Rect::new(area.x, area.y + first + gap, area.w, second),
        )
    }
}

/// Dwindle layout: every split halves the remaining space, alternating direction.
/// Odd counts give the first half to the first window and recurse on the second half.
pub fn dwindle(count: usize, area: Rect, gap: i32) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(count);
    fn rec(rect: Rect, start: usize, end: usize, vertical: bool, gap: i32, out: &mut Vec<Rect>) {
        let n = end - start;
        if n == 0 {
            return;
        }
        if n == 1 {
            out.push(rect);
            return;
        }
        let (a, b) = split(rect, vertical, gap);
        if n % 2 == 1 {
            // One extra window: give the first slot to `a` and keep halving `b`.
            out.push(a);
            rec(b, start + 1, end, !vertical, gap, out);
        } else {
            let mid = start + n / 2;
            rec(a, start, mid, !vertical, gap, out);
            rec(b, mid, end, !vertical, gap, out);
        }
    }
    rec(area, 0, count, true, gap, &mut out);
    out
}

/// Master layout: master windows on the left column, remaining windows stacked on the right.
pub fn master(count: usize, area: Rect, ratio: f32, gap: i32, master_count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![area];
    }
    let masters = master_count.clamp(1, count);
    let ratio = if ratio.is_finite() { ratio.clamp(0.2, 0.9) } else { 0.6 };
    let usable_w = (area.w - gap).max(0);
    let left_w = ((usable_w as f32) * ratio).round() as i32;
    let right_w = (usable_w - left_w).max(0);
    let left_x = area.x;
    let right_x = area.x + left_w + gap;

    let mut out = Vec::with_capacity(count);
    // Left column: masters stacked vertically.
    let left_usable_h = (area.h - gap * (masters as i32 - 1)).max(0);
    let each_left = left_usable_h / masters as i32;
    for i in 0..masters {
        let y = area.y + i as i32 * (each_left + gap);
        let h = if i == masters - 1 { area.y + area.h - y } else { each_left };
        out.push(Rect::new(left_x, y, left_w, h));
    }
    // Right column: stack the rest.
    let stack = count - masters;
    let right_usable_h = (area.h - gap * (stack as i32 - 1)).max(0);
    let each_right = right_usable_h / stack as i32;
    for i in 0..stack {
        let y = area.y + i as i32 * (each_right + gap);
        let h = if i == stack - 1 { area.y + area.h - y } else { each_right };
        out.push(Rect::new(right_x, y, right_w, h));
    }
    out
}

/// Dispatch on the layout mode name (`dwindle` or `master`).
pub fn compute(mode: &str, count: usize, area: Rect, ratio: f32, gap: i32) -> Vec<Rect> {
    match mode {
        "master" => master(count, area, ratio, gap, 1),
        _ => dwindle(count, area, gap),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::new(0, 0, 1920, 1040)
    }

    fn assert_inside(rects: &[Rect], a: Rect) {
        for r in rects {
            assert!(r.x >= a.x, "x inside: {r:?}");
            assert!(r.y >= a.y, "y inside: {r:?}");
            assert!(r.x + r.w <= a.x + a.w, "right inside: {r:?}");
            assert!(r.y + r.h <= a.y + a.h, "bottom inside: {r:?}");
            assert!(r.w > 0 && r.h > 0, "positive size: {r:?}");
        }
    }

    #[test]
    fn dwindle_handles_empty_and_single() {
        assert!(dwindle(0, area(), 8).is_empty());
        assert_eq!(dwindle(1, area(), 8), vec![area()]);
    }

    #[test]
    fn dwindle_two_windows_side_by_side() {
        let r = dwindle(2, area(), 8);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0], Rect::new(0, 0, 956, 1040));
        assert_eq!(r[1], Rect::new(964, 0, 956, 1040));
        assert_inside(&r, area());
    }

    #[test]
    fn dwindle_three_windows_matches_hyprland_style() {
        let r = dwindle(3, area(), 8);
        assert_eq!(r.len(), 3);
        // first window left half, second top-right, third bottom-right
        assert_eq!(r[0], Rect::new(0, 0, 956, 1040));
        assert_eq!(r[1], Rect::new(964, 0, 956, 516));
        assert_eq!(r[2], Rect::new(964, 524, 956, 516));
        assert_inside(&r, area());
    }

    #[test]
    fn dwindle_five_windows_fit_and_do_not_overlap() {
        let r = dwindle(5, area(), 8);
        assert_eq!(r.len(), 5);
        assert_inside(&r, area());
        for (i, a) in r.iter().enumerate() {
            for b in r.iter().skip(i + 1) {
                let overlap = a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
                assert!(!overlap, "overlap {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn master_one_window_is_full_area() {
        assert_eq!(master(1, area(), 0.6, 8, 1), vec![area()]);
        assert!(master(0, area(), 0.6, 8, 1).is_empty());
    }

    #[test]
    fn master_puts_first_window_left() {
        let r = master(3, area(), 0.6, 8, 1);
        assert_eq!(r.len(), 3);
        // 1920 - 8 gap = 1912 usable, 60% = 1147
        assert_eq!(r[0], Rect::new(0, 0, 1147, 1040));
        assert_eq!(r[1].x, 1155);
        assert_eq!(r[1].w, 765);
        assert_eq!(r[1].h, 516);
        assert_eq!(r[2].y, 524);
        assert_eq!(r[2].h, 516);
        assert_inside(&r, area());
    }

    #[test]
    fn compute_dispatches_on_mode() {
        assert_eq!(compute("master", 2, area(), 0.5, 0), master(2, area(), 0.5, 0, 1));
        assert_eq!(compute("dwindle", 2, area(), 0.5, 8), dwindle(2, area(), 8));
        assert_eq!(compute("unknown", 2, area(), 0.5, 8), dwindle(2, area(), 8));
    }

    #[test]
    fn tiny_areas_never_panic() {
        let tiny = Rect::new(0, 0, 4, 4);
        for n in 0..10 {
            assert_eq!(dwindle(n, tiny, 8).len(), n);
            assert_eq!(master(n, tiny, 0.6, 8, 1).len(), n);
        }
    }
}
