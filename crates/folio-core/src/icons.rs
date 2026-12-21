//! The names of folio's built-in icons: what a tab, a heading or a site link may name as `icon:`.
//!
//! The drawings are in `folio-render` (its unit test checks every name here has one).

/// Every icon name the spec may use, sorted.
pub const ICON_NAMES: [&str; 20] = [
    "auto", "book", "check", "code", "download", "external", "file", "help", "home", "info", "link", "list", "moon",
    "palette", "play", "print", "shield", "sun", "terminal", "wrench",
];

/// Whether `name` is a built-in icon.
#[must_use]
pub fn is_icon(name: &str) -> bool {
    ICON_NAMES.contains(&name)
}
