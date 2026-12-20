//! Test content for text features: poems I, II and IV of "Five Poems" by
//! E. E. Cummings, The Dial, May 1920 (public domain). Only used by test scenes,
//! never by the game itself.

pub const POEMS: [(&str, &str); 3] = [
    ("I. into the strenuous briefness", include_str!("../../../assets/test/poems/into-the-strenuous-briefness.txt")),
    ("II. O sweet spontaneous", include_str!("../../../assets/test/poems/o-sweet-spontaneous.txt")),
    ("IV. in Just-", include_str!("../../../assets/test/poems/in-just.txt")),
];
