//! Stress-test trees for the `menus` scene (test content only; the real
//! battle and dialogue menus are the user's own design).

use crate::ui::conversation::{Answer, Next, Node};
use crate::ui::menu::{Item, Menu};

pub enum Demo {
    Menu(Menu),
    Talk(Vec<Node>),
}

/// Which kind of menu box a tree is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Fills the dialogue box's rect (battle menu).
    Battle,
    /// Small, fitted, centered (main menu).
    Main,
}

pub struct Tree {
    pub name: &'static str,
    pub hint: &'static str,
    pub kind: Kind,
    pub demo: Demo,
}

fn targets() -> Menu {
    Menu::list("Use on", vec![Item::leaf("Me"), Item::leaf("The door"), Item::leaf("Nobody")])
}

fn thing(name: &str) -> Item {
    Item::branch(Menu::list(name, vec![Item::branch(targets()), Item::leaf("Look"), Item::leaf("Drop")]))
}

/// The main menu test tree (also used by the `title` scene).
pub fn main_menu() -> Menu {
    Menu::list(
        "Menu",
        vec![
            Item::leaf("Continue").disabled(),
            Item::leaf("New game"),
            Item::branch(Menu::list(
                "Settings",
                vec![
                    Item::branch(Menu::list("Text speed", vec![Item::leaf("Slow"), Item::leaf("Normal"), Item::leaf("Fast")])),
                    Item::branch(Menu::grid("Volume", 4, (0..=10).map(|v| Item::leaf(&v.to_string())).collect())),
                    Item::branch(Menu::list("Controls", vec![Item::leaf("Nothing to change")])),
                ],
            )),
            Item::branch(Menu::list("Collected", (1..=12).map(|i| Item::leaf(&format!("Thing {i}"))).collect())),
            Item::leaf("Credits"),
            Item::leaf("Quit"),
        ],
    )
}

pub fn trees() -> Vec<Tree> {
    vec![
        Tree {
            name: "Main menu",
            hint: "Small centered box that fits its contents (Yume Nikki-like); it resizes per level.",
            kind: Kind::Main,
            demo: Demo::Menu(main_menu()),
        },
        Tree {
            name: "Commands",
            hint: "One column (T016); Carry > Lantern > Use on is 4 levels deep.",
            kind: Kind::Battle,
            demo: Demo::Menu(Menu::list(
                "Commands",
                vec![
                    Item::branch(Menu::list("Act", vec![Item::leaf("Push"), Item::leaf("Pull"), Item::leaf("Listen"), Item::leaf("Wait")])),
                    Item::branch(Menu::list(
                        "Carry",
                        vec![thing("Lantern"), thing("Rope"), thing("Wet coin"), Item::leaf("Small tooth").disabled()],
                    )),
                    Item::branch(Menu::list(
                        "Think",
                        vec![Item::leaf("About home"), Item::leaf("About the door"), Item::leaf("About nothing").disabled()],
                    )),
                    Item::leaf("Leave"),
                ],
            )),
        },
        Tree {
            name: "Settings",
            hint: "Lists inside lists, a 1-item menu, a disabled branch, a 4-column grid of numbers.",
            kind: Kind::Battle,
            demo: Demo::Menu(Menu::list(
                "Settings",
                vec![
                    Item::branch(Menu::list("Text speed", vec![Item::leaf("Slow"), Item::leaf("Normal"), Item::leaf("Fast")])),
                    Item::branch(Menu::list(
                        "Sound",
                        vec![
                            Item::branch(Menu::grid("Volume", 4, (0..=10).map(|v| Item::leaf(&v.to_string())).collect())),
                            Item::branch(Menu::grid("Menu blips", 2, vec![Item::leaf("On"), Item::leaf("Off")])),
                        ],
                    )),
                    Item::branch(Menu::list("Controls", vec![Item::leaf("Nothing to change")])),
                    Item::branch(Menu::list("Language", vec![Item::leaf("This one")])).disabled(),
                    Item::leaf("Back to title"),
                ],
            )),
        },
        Tree {
            name: "Long list",
            hint: "40 items (scrolling) with some labels too long for the box.",
            kind: Kind::Battle,
            demo: Demo::Menu(Menu::list(
                "Many things",
                (1..=40)
                    .map(|i| match i {
                        7 => Item::leaf("A very long name that will not fit in the box at all, no matter what"),
                        13 => Item::leaf("Thirteen").disabled(),
                        21 => Item::leaf("Another quite long label for a thing"),
                        _ => Item::leaf(&format!("Thing {i}")),
                    })
                    .collect(),
            )),
        },
        Tree {
            name: "Ragged grid",
            hint: "7 items in 3 columns: the short last row, wrapping, disabled cells.",
            kind: Kind::Battle,
            demo: Demo::Menu(Menu::grid(
                "Ragged",
                3,
                vec![
                    Item::leaf("One"),
                    Item::leaf("Two"),
                    Item::leaf("Three").disabled(),
                    Item::leaf("Four"),
                    Item::leaf("Five").disabled(),
                    Item::leaf("Six"),
                    Item::leaf("Seven"),
                ],
            )),
        },
        Tree {
            name: "Deep",
            hint: "8 levels: the breadcrumb runs out of room and drops the front.",
            kind: Kind::Battle,
            demo: Demo::Menu({
                let names = ["Down", "Further", "Lower", "Below that", "Under", "Beneath", "The bottom"];
                let mut menu = Menu::list("Floor", vec![Item::leaf("Stop here")]);
                for name in names.iter().rev() {
                    menu = Menu::list(name, vec![Item::branch(menu), Item::leaf("Stop here")]);
                }
                Menu::list("Surface", vec![Item::branch(menu), Item::leaf("Stay")])
            }),
        },
        Tree {
            name: "Conversation",
            hint: "Inline answers: 3 short, 4 long (wrap into rows), 1 only, a disabled one; loops back.",
            kind: Kind::Battle,
            demo: Demo::Talk(vec![
                // 0
                Node::new(
                    "There is a door here. It was not here before.",
                    Next::Choose(vec![Answer::new("Open it", 1), Answer::new("Knock", 2), Answer::new("Leave it", 3)]),
                ),
                // 1
                Node::new(
                    "It opens onto another door, smaller than the first.",
                    Next::Choose(vec![
                        Answer::new("Open the smaller door", 4),
                        Answer::new("Go back and stand very still", 0),
                        Answer::new("Count the doors", 5),
                        Answer::new("Shut your eyes and wait", 3),
                    ]),
                ),
                // 2
                Node::new("Something knocks back. Twice.", Next::Goto(6)),
                // 3
                Node::new("You leave it. It stays.", Next::Choose(vec![Answer::new("Fine.", 7)])),
                // 4
                Node::new(
                    "The smaller door is locked from your side.",
                    Next::Choose(vec![Answer::new("Unlock it", 7).disabled(), Answer::new("Go back", 1)]),
                ),
                // 5
                Node::new(
                    "One. Two. Three. Four. Five. Six. Seven. Eight. Nine. Ten. Eleven. Twelve. Thirteen. \
                     Fourteen. Fifteen. Sixteen. Seventeen. Eighteen. Nineteen. Twenty. Twenty-one. \
                     Twenty-two. Twenty-three. There are always more than you counted.",
                    Next::Goto(0),
                ),
                // 6
                Node::new("Will you knock again?", Next::Choose(vec![Answer::new("Yes", 2), Answer::new("No", 3)])),
                // 7
                Node::new("The door is gone now.", Next::End),
            ]),
        },
    ]
}
