//! Menus as trees: a branch opens a submenu, a leaf does something, Back goes
//! up. Pure data and navigation (no drawing; see `menu_view`).
//! Spec: docs/spec/menu.md.

use std::collections::HashMap;

use crate::engine::input::Input;

/// One level of a menu tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    /// Shown in the breadcrumb, and as this menu's label in its parent.
    pub title: String,
    /// 1 = a vertical list; more = a grid filled row by row.
    pub columns: usize,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub label: String,
    /// Disabled items are shown greyed; the cursor can land on them but
    /// confirming them is blocked.
    pub enabled: bool,
    pub kind: ItemKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
    /// Confirming it reports this id.
    Leaf(String),
    /// Confirming it opens this submenu.
    Branch(Menu),
}

impl Menu {
    pub fn list(title: &str, items: Vec<Item>) -> Self {
        Self::grid(title, 1, items)
    }

    pub fn grid(title: &str, columns: usize, items: Vec<Item>) -> Self {
        Self { title: title.to_owned(), columns: columns.max(1), items }
    }

    /// Columns actually used: never more than the item count, never 0.
    pub fn cols(&self) -> usize {
        self.columns.clamp(1, self.items.len().max(1))
    }

    /// Number of grid rows.
    pub fn rows(&self) -> usize {
        self.items.len().div_ceil(self.cols())
    }
}

impl Item {
    /// A leaf whose id is its label.
    pub fn leaf(label: &str) -> Self {
        Self::leaf_id(label, label)
    }

    pub fn leaf_id(label: &str, id: &str) -> Self {
        Self { label: label.to_owned(), enabled: true, kind: ItemKind::Leaf(id.to_owned()) }
    }

    /// A branch labelled with the submenu's title.
    pub fn branch(menu: Menu) -> Self {
        Self { label: menu.title.clone(), enabled: true, kind: ItemKind::Branch(menu) }
    }

    pub fn disabled(self) -> Self {
        Self { enabled: false, ..self }
    }
}

/// A direction or button, one per press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
}

impl Nav {
    /// The first action pressed this frame, if any (confirm and back first).
    pub fn from_input(input: &Input) -> Option<Self> {
        [
            (input.advance, Nav::Confirm),
            (input.back, Nav::Back),
            (input.up, Nav::Up),
            (input.down, Nav::Down),
            (input.left, Nav::Left),
            (input.right, Nav::Right),
        ]
        .into_iter()
        .find_map(|(on, nav)| on.then_some(nav))
    }
}

/// What a press did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The cursor moved.
    Moved,
    /// A submenu opened.
    Opened,
    /// Went up one level.
    Back,
    /// Back at the root: the menu closed.
    Closed,
    /// A leaf was confirmed.
    Chose(String),
    /// A disabled item was confirmed.
    Blocked,
    /// Nothing happened (e.g. left/right in a one-column list).
    Nothing,
}

/// Cursor movement inside one grid of `n` items, `c` columns, filled row by
/// row. Wraps within the row (left/right) or column (up/down); a short last
/// row only holds the columns it has.
pub fn grid_move(index: usize, n: usize, c: usize, nav: Nav) -> usize {
    if n == 0 {
        return 0;
    }
    let c = c.clamp(1, n);
    let (row, col) = (index / c, index % c);
    let row_len = c.min(n - row * c);
    let col_len = (n - col).div_ceil(c); // rows that have an item in this column
    match nav {
        Nav::Left => row * c + (col + row_len - 1) % row_len,
        Nav::Right => row * c + (col + 1) % row_len,
        Nav::Up => ((row + col_len - 1) % col_len) * c + col,
        Nav::Down => ((row + 1) % col_len) * c + col,
        Nav::Confirm | Nav::Back => index,
    }
}

/// Where the player is in a menu tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuState {
    /// Indices from the root to the open menu (empty = the root is open).
    pub path: Vec<usize>,
    pub cursor: usize,
    /// Each visited menu's last cursor, by its path, restored on reopening.
    pub memory: HashMap<Vec<usize>, usize>,
    pub open: bool,
    /// Back at the root closes the menu (false: it does nothing, e.g. the title menu).
    pub closable: bool,
}

impl MenuState {
    pub fn new() -> Self {
        Self { open: true, closable: true, ..Self::default() }
    }

    /// A menu that Back can't close (the title screen's).
    pub fn unclosable() -> Self {
        Self { closable: false, ..Self::new() }
    }

    /// The open menu (the root if the path no longer fits the tree).
    pub fn current<'a>(&self, root: &'a Menu) -> &'a Menu {
        menu_at(root, &self.path).unwrap_or(root)
    }

    /// Titles from the root to the open menu, for the breadcrumb.
    pub fn titles<'a>(&self, root: &'a Menu) -> Vec<&'a str> {
        let mut titles = vec![root.title.as_str()];
        let mut menu = root;
        for &i in &self.path {
            match menu.items.get(i).map(|item| &item.kind) {
                Some(ItemKind::Branch(sub)) => {
                    titles.push(sub.title.as_str());
                    menu = sub;
                }
                _ => break,
            }
        }
        titles
    }

    /// Whether the path and cursor point at real menus and items.
    pub fn is_valid(&self, root: &Menu) -> bool {
        menu_at(root, &self.path).is_some_and(|m| m.items.is_empty() || self.cursor < m.items.len())
    }

    /// Reopens a closed menu at the root, with the root's remembered cursor.
    pub fn reopen(&mut self) {
        self.path.clear();
        self.cursor = self.memory.get(&Vec::new()).copied().unwrap_or(0);
        self.open = true;
    }

    pub fn press(&mut self, root: &Menu, nav: Nav) -> Event {
        if !self.open {
            return Event::Nothing;
        }
        let menu = self.current(root);
        let n = menu.items.len();
        match nav {
            Nav::Confirm => {
                let Some(item) = menu.items.get(self.cursor) else { return Event::Blocked };
                if !item.enabled {
                    return Event::Blocked;
                }
                match &item.kind {
                    ItemKind::Leaf(id) => Event::Chose(id.clone()),
                    ItemKind::Branch(_) => {
                        self.memory.insert(self.path.clone(), self.cursor);
                        self.path.push(self.cursor);
                        self.cursor = self.memory.get(&self.path).copied().unwrap_or(0);
                        Event::Opened
                    }
                }
            }
            Nav::Back => {
                if self.path.is_empty() && !self.closable {
                    return Event::Nothing;
                }
                self.memory.insert(self.path.clone(), self.cursor);
                match self.path.pop() {
                    Some(parent_cursor) => {
                        self.cursor = parent_cursor;
                        Event::Back
                    }
                    None => {
                        self.open = false;
                        Event::Closed
                    }
                }
            }
            dir => {
                let next = grid_move(self.cursor, n, menu.cols(), dir);
                if next == self.cursor {
                    Event::Nothing
                } else {
                    self.cursor = next;
                    Event::Moved
                }
            }
        }
    }
}

/// The submenu at `path`, if every step is a branch.
pub fn menu_at<'a>(root: &'a Menu, path: &[usize]) -> Option<&'a Menu> {
    let mut menu = root;
    for &i in path {
        match &menu.items.get(i)?.kind {
            ItemKind::Branch(sub) => menu = sub,
            ItemKind::Leaf(_) => return None,
        }
    }
    Some(menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Menu {
        Menu::grid(
            "Root",
            2,
            vec![
                Item::branch(Menu::list("Things", vec![Item::leaf("a"), Item::leaf("b"), Item::leaf("c")])),
                Item::leaf("go"),
                Item::leaf("never").disabled(),
                Item::branch(Menu::list("Empty", vec![])),
            ],
        )
    }

    #[test]
    fn list_moves_wrap() {
        assert_eq!(grid_move(0, 3, 1, Nav::Down), 1);
        assert_eq!(grid_move(2, 3, 1, Nav::Down), 0);
        assert_eq!(grid_move(0, 3, 1, Nav::Up), 2);
        assert_eq!(grid_move(1, 3, 1, Nav::Left), 1);
        assert_eq!(grid_move(1, 3, 1, Nav::Right), 1);
    }

    #[test]
    fn grid_moves_wrap_in_rows_and_columns() {
        // 7 items, 3 columns:  0 1 2 / 3 4 5 / 6
        assert_eq!(grid_move(2, 7, 3, Nav::Right), 0);
        assert_eq!(grid_move(0, 7, 3, Nav::Left), 2);
        assert_eq!(grid_move(0, 7, 3, Nav::Down), 3);
        assert_eq!(grid_move(3, 7, 3, Nav::Down), 6);
        assert_eq!(grid_move(6, 7, 3, Nav::Down), 0);
        assert_eq!(grid_move(0, 7, 3, Nav::Up), 6);
        // Column 1 has no item in the short last row.
        assert_eq!(grid_move(4, 7, 3, Nav::Down), 1);
        assert_eq!(grid_move(1, 7, 3, Nav::Up), 4);
        // The short last row wraps on itself.
        assert_eq!(grid_move(6, 7, 3, Nav::Right), 6);
        // Every move stays in range.
        for n in 1..12 {
            for c in 1..5 {
                for i in 0..n {
                    for nav in [Nav::Up, Nav::Down, Nav::Left, Nav::Right] {
                        assert!(grid_move(i, n, c, nav) < n, "{i} {n} {c} {nav:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn confirm_back_and_memory() {
        let root = tree();
        let mut s = MenuState::new();
        assert_eq!(s.press(&root, Nav::Confirm), Event::Opened);
        assert_eq!(s.titles(&root), vec!["Root", "Things"]);
        s.press(&root, Nav::Down);
        s.press(&root, Nav::Down);
        assert_eq!(s.press(&root, Nav::Confirm), Event::Chose("c".into()));
        assert_eq!(s.press(&root, Nav::Back), Event::Back);
        assert_eq!((s.path.len(), s.cursor), (0, 0));
        // Reopening Things lands on "c" again.
        s.press(&root, Nav::Confirm);
        assert_eq!(s.cursor, 2);
    }

    #[test]
    fn disabled_is_blocked_and_back_at_root_closes() {
        let root = tree();
        let mut s = MenuState::new();
        s.press(&root, Nav::Down); // 0 -> 2 (grid column 0)
        assert_eq!(s.cursor, 2);
        assert_eq!(s.press(&root, Nav::Confirm), Event::Blocked);
        assert_eq!(s.press(&root, Nav::Back), Event::Closed);
        assert!(!s.open);
        assert_eq!(s.press(&root, Nav::Down), Event::Nothing);
        s.reopen();
        assert_eq!((s.open, s.cursor), (true, 2));
    }

    #[test]
    fn unclosable_menu_ignores_back_at_the_root() {
        let root = tree();
        let mut s = MenuState::unclosable();
        assert_eq!(s.press(&root, Nav::Back), Event::Nothing);
        assert!(s.open);
        s.press(&root, Nav::Confirm);
        assert_eq!(s.press(&root, Nav::Back), Event::Back);
    }

    #[test]
    fn empty_menu_is_safe() {
        let root = tree();
        let mut s = MenuState::new();
        s.press(&root, Nav::Right);
        s.press(&root, Nav::Down); // to 3: Empty
        assert_eq!(s.cursor, 3);
        assert_eq!(s.press(&root, Nav::Confirm), Event::Opened);
        assert_eq!(s.press(&root, Nav::Down), Event::Nothing);
        assert_eq!(s.press(&root, Nav::Confirm), Event::Blocked);
        assert!(s.is_valid(&root));
    }
}
