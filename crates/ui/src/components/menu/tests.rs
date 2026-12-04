//! Tests for the which-key menu drawing.

use super::*;
use crate::Theme;
use keymap::MenuEntry;

#[test]
fn the_popup_draws_the_title_and_the_entries() {
    let menu = Menu {
        title: keymap::MENU_TITLE.to_string(),
        entries: vec![
            MenuEntry { key: "f".into(), name: "find".into(), group: false },
            MenuEntry { key: "v".into(), name: "view".into(), group: true },
        ],
    };
    let area = Rect::new(0, 0, 40, 10);
    let mut buf = Buffer::empty(area);
    render(area, &mut buf, &Context::new(&Theme::default()), &menu);
    let text: String = (0..10)
        .map(|y| (0..40).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>() + "\n")
        .collect();
    assert!(
        text.contains("Quick Keys")
            && text.contains("find")
            && text.contains("view")
            && text.contains('▸'),
        "{text}"
    );
}
