use cellforge_core::{Rect, Size};
pub fn panels(Size(w, h): Size, focus: usize, solo: bool) -> Vec<(usize, Rect)> {
    if w < 40 || h < 12 {
        return vec![];
    }
    let height = h - 2;
    if solo || w < 80 || h < 24 {
        return vec![(focus, Rect(0, 1, w, height))];
    }
    if w < 120 || h < 40 {
        let second = if focus == 2 { 0 } else { 2 };
        let split = height / 2;
        return vec![
            (focus, Rect(0, 1, w, split)),
            (second, Rect(0, 1 + split, w, height - split)),
        ];
    }
    let side = w / 3;
    let middle = w - 2 * side;
    let top = height / 5 * 2;
    let lower = height - top;
    vec![
        (0, Rect(0, 1, side, top)),
        (1, Rect(side, 1, middle, top)),
        (4, Rect(side + middle, 1, side, top)),
        (3, Rect(0, 1 + top, side, lower)),
        (2, Rect(side, 1 + top, middle, lower)),
        (5, Rect(side + middle, 1 + top, side, lower)),
    ]
}
