//! Lucide SVG icons rendered via Iced's native SVG widget with cached handles.
use iced::{
    widget::{svg, svg::Handle},
    Color, Element, Length,
};
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Library,
    Album,
    Artist,
    Genre,
    Smart,
    Playlist,
    Queue,
    Music,
    Play,
    Pause,
    Previous,
    Next,
    Volume,
    VolumeMuted,
    Plus,
    Heart,
    HeartFilled,
    Up,
    Down,
    Close,
    Effects,
    Edit,
    Shuffle,
    Repeat,
    RepeatOne,
    Lyrics,
    Search,
    Settings,
    FolderOpen,
    Refresh,
    Expand,
    ListPlus,
    ChevronLeft,
}

static HANDLES: OnceLock<Mutex<HashMap<Icon, Handle>>> = OnceLock::new();

fn svg_markup(glyph: Icon) -> String {
    let filled = matches!(glyph, Icon::Play | Icon::Pause | Icon::HeartFilled);
    let body = match glyph {
        // lucide: library
        Icon::Library => {
            r#"<path d="m16 6 4 14"/><path d="M12 6v14"/><path d="M8 8v12"/><path d="M4 4v16"/>"#
        }
        // lucide: disc-3
        Icon::Album => {
            r#"<circle cx="12" cy="12" r="10"/><path d="M6 12c0-1.7.7-3.2 1.8-4.2"/><circle cx="12" cy="12" r="2"/><path d="M18 12c0 1.7-.7 3.2-1.8 4.2"/>"#
        }
        // lucide: user
        Icon::Artist => {
            r#"<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#
        }
        // lucide: tag
        Icon::Genre => {
            r##"<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".75" fill="#ffffff"/>"##
        }
        // lucide: sparkles
        Icon::Smart => {
            r#"<path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/>"#
        }
        // lucide: list-music
        Icon::Playlist => {
            r#"<path d="M21 15V6"/><path d="M18.5 18a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z"/><path d="M12 12H3"/><path d="M16 6H3"/><path d="M12 18H3"/>"#
        }
        // lucide: list-video / panel-right queue
        Icon::Queue => {
            r#"<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>"#
        }
        // lucide: music
        Icon::Music => {
            r#"<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>"#
        }
        // lucide: play (filled)
        Icon::Play => r#"<polygon points="6 3 20 12 6 21 6 3"/>"#,
        // lucide: pause (filled)
        Icon::Pause => {
            r#"<rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/>"#
        }
        // lucide: skip-back
        Icon::Previous => {
            r#"<polygon points="19 20 9 12 19 4 19 20"/><line x1="5" x2="5" y1="19" y2="5"/>"#
        }
        // lucide: skip-forward
        Icon::Next => {
            r#"<polygon points="5 4 15 12 5 20 5 4"/><line x1="19" x2="19" y1="5" y2="19"/>"#
        }
        // lucide: volume-2
        Icon::Volume => {
            r#"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>"#
        }
        // lucide: volume-x
        Icon::VolumeMuted => {
            r#"<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="22" x2="16" y1="9" y2="15"/><line x1="16" x2="22" y1="9" y2="15"/>"#
        }
        // lucide: plus
        Icon::Plus => r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
        // lucide: heart
        Icon::Heart | Icon::HeartFilled => {
            r#"<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>"#
        }
        // lucide: chevron-up
        Icon::Up => r#"<path d="m18 15-6-6-6 6"/>"#,
        // lucide: chevron-down
        Icon::Down => r#"<path d="m6 9 6 6 6-6"/>"#,
        // lucide: x
        Icon::Close => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
        // lucide: sliders-horizontal
        Icon::Effects => {
            r#"<line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/>"#
        }
        // lucide: pencil
        Icon::Edit => {
            r#"<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>"#
        }
        // lucide: shuffle
        Icon::Shuffle => {
            r#"<path d="M2 18h1.4c1.3 0 2.5-.6 3.3-1.7l6.1-8.6c.7-1.1 2-1.7 3.3-1.7H22"/><path d="m18 2 4 4-4 4"/><path d="M2 6h1.9c1.5 0 2.9.9 3.6 2.2"/><path d="M22 18h-5.9c-1.3 0-2.6-.7-3.3-1.8l-.5-.8"/><path d="m18 14 4 4-4 4"/>"#
        }
        // lucide: repeat
        Icon::Repeat => {
            r#"<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>"#
        }
        // lucide: repeat-1
        Icon::RepeatOne => {
            r#"<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/><path d="M11 10h1v4"/>"#
        }
        // lucide: mic
        Icon::Lyrics => {
            r#"<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" x2="12" y1="19" y2="22"/>"#
        }
        // lucide: search
        Icon::Search => r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
        // lucide: settings
        Icon::Settings => {
            r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>"#
        }
        // lucide: folder-open
        Icon::FolderOpen => {
            r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#
        }
        // lucide: refresh-cw
        Icon::Refresh => {
            r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#
        }
        // lucide: maximize-2
        Icon::Expand => {
            r#"<polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" x2="14" y1="3" y2="10"/><line x1="3" x2="10" y1="21" y2="14"/>"#
        }
        // lucide: list-plus
        Icon::ListPlus => {
            r#"<path d="M11 12H3"/><path d="M16 6H3"/><path d="M16 18H3"/><path d="M18 9v6"/><path d="M21 12h-6"/>"#
        }
        // lucide: chevron-left
        Icon::ChevronLeft => r#"<path d="m15 18-6-6 6-6"/>"#,
    };
    if filled {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#ffffff" stroke="none">{body}</svg>"##
        )
    } else {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ffffff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
        )
    }
}

fn handle(glyph: Icon) -> Handle {
    let mut cache = HANDLES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    cache
        .entry(glyph)
        .or_insert_with(|| Handle::from_memory(svg_markup(glyph).into_bytes()))
        .clone()
}

pub fn icon<'a, Message: 'a>(glyph: Icon, size: f32, tint: Color) -> Element<'a, Message> {
    svg(handle(glyph))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(tint) })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_produce_valid_svg_markup() {
        let all = [
            Icon::Library,
            Icon::Album,
            Icon::Artist,
            Icon::Genre,
            Icon::Smart,
            Icon::Playlist,
            Icon::Queue,
            Icon::Music,
            Icon::Play,
            Icon::Pause,
            Icon::Previous,
            Icon::Next,
            Icon::Volume,
            Icon::VolumeMuted,
            Icon::Plus,
            Icon::Heart,
            Icon::HeartFilled,
            Icon::Up,
            Icon::Down,
            Icon::Close,
            Icon::Effects,
            Icon::Edit,
            Icon::Shuffle,
            Icon::Repeat,
            Icon::RepeatOne,
            Icon::Lyrics,
            Icon::Search,
            Icon::Settings,
            Icon::FolderOpen,
            Icon::Refresh,
            Icon::Expand,
            Icon::ListPlus,
            Icon::ChevronLeft,
        ];
        for glyph in all {
            let markup = svg_markup(glyph);
            assert!(markup.starts_with("<svg "), "{glyph:?}");
            assert!(markup.ends_with("</svg>"), "{glyph:?}");
        }
    }
}
