//! Cached group membership uses library indices, never cloned Track objects.
use super::{
    message::Message,
    state::{RealApp, Screen},
    style as st,
    view::library_rows,
};
use crate::ui::visible_window;
use iced::{
    widget::{button, column, container, row, scrollable, text, vertical_space},
    Alignment, Element, Length,
};
use muzon_core::domain::Track;
use std::collections::BTreeMap;

pub type GroupKey = (String, String);
pub struct Group {
    pub key: GroupKey,
    pub title: String,
    pub subtitle: String,
    pub indices: Vec<usize>,
    search: String,
    year: Option<i32>,
}
pub fn is_grouped(screen: Screen) -> bool {
    matches!(screen, Screen::Albums | Screen::Artists | Screen::Genres)
}
pub fn build(library: &[Track], screen: Screen) -> Vec<Group> {
    let mut groups: BTreeMap<GroupKey, Group> = BTreeMap::new();
    for (index, track) in library.iter().enumerate() {
        let artist = track.artist.as_deref().unwrap_or("Неизвестный исполнитель");
        let album = track.album.as_deref().unwrap_or("Неизвестный альбом");
        let genre = track.genre.as_deref().unwrap_or("Без жанра");
        let (key, title, subtitle) = match screen {
            Screen::Albums => ((artist.to_owned(), album.to_owned()), album, artist),
            Screen::Artists => ((artist.to_owned(), String::new()), artist, ""),
            Screen::Genres => ((genre.to_owned(), String::new()), genre, ""),
            _ => return Vec::new(),
        };
        let group = groups.entry(key.clone()).or_insert_with(|| Group {
            key,
            title: title.to_owned(),
            subtitle: subtitle.to_owned(),
            indices: Vec::new(),
            search: format!("{title}\n{subtitle}").to_lowercase(),
            year: None,
        });
        group.indices.push(index);
        if let Some(year) = track.year {
            group.year = Some(group.year.map_or(year, |old| old.min(year)));
        }
    }
    let mut groups: Vec<Group> = groups.into_values().collect();
    for group in &mut groups {
        match screen {
            Screen::Albums => group
                .indices
                .sort_by_key(|&i| library[i].track_no.unwrap_or(0)),
            Screen::Artists => group.indices.sort_by(|&a, &b| {
                let a = &library[a];
                let b = &library[b];
                a.year
                    .unwrap_or(i32::MAX)
                    .cmp(&b.year.unwrap_or(i32::MAX))
                    .then_with(|| a.album.cmp(&b.album))
                    .then_with(|| a.track_no.unwrap_or(0).cmp(&b.track_no.unwrap_or(0)))
            }),
            _ => {}
        }
    }
    groups.sort_by(|a, b| {
        if screen == Screen::Albums {
            a.subtitle
                .to_lowercase()
                .cmp(&b.subtitle.to_lowercase())
                .then_with(|| a.year.unwrap_or(i32::MAX).cmp(&b.year.unwrap_or(i32::MAX)))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        } else {
            (screen == Screen::Genres && a.title == "Без жанра")
                .cmp(&(screen == Screen::Genres && b.title == "Без жанра"))
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        }
    });
    groups
}
impl Group {
    pub fn year_label(&self) -> Option<i32> {
        self.year
    }
    pub fn matches(&self, query: &str, search: &[String]) -> bool {
        query.is_empty()
            || self.search.contains(query)
            || self
                .indices
                .iter()
                .any(|&i| search.get(i).is_some_and(|s| s.contains(query)))
    }
    pub fn tracks(&self, query: &str, search: &[String]) -> Vec<usize> {
        let group_matches = query.is_empty() || self.search.contains(query);
        self.indices
            .iter()
            .copied()
            .filter(|&i| group_matches || search.get(i).is_some_and(|s| s.contains(query)))
            .collect()
    }
}
fn initials(name: &str) -> String {
    let parts: Vec<char> = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    if parts.is_empty() {
        "?".into()
    } else {
        parts.into_iter().collect::<String>().to_uppercase()
    }
}

fn artist_avatar<'a>(name: &str, size: f32) -> Element<'a, Message> {
    container(
        st::text_unicode(initials(name))
            .font(st::FONT_BOLD)
            .size((size * 0.34).round() as u16)
            .color(st::accent()),
    )
    .center(size)
    .style(|_| iced::widget::container::Style {
        background: Some(st::accent_soft().into()),
        border: iced::Border {
            color: st::divider(),
            width: 1.0,
            radius: st::radius::PILL.into(),
        },
        ..Default::default()
    })
    .into()
}

fn genre_shelves(app: &RealApp) -> Element<'_, Message> {
    let total_tracks = app.snapshot.library.len();
    let header = row![
        text("Жанры").font(st::FONT_BOLD).size(st::type_size::TITLE),
        text(format!(
            "{} жанров · {total_tracks} треков",
            app.group_rows.len()
        ))
        .font(st::FONT_MONO)
        .size(st::type_size::CAPTION)
        .color(st::muted()),
    ]
    .spacing(st::space::MD)
    .align_y(Alignment::Center);

    if app.group_rows.is_empty() {
        return column![
            header,
            container(
                text("Жанров пока нет.")
                    .size(st::type_size::BODY)
                    .color(st::muted())
            )
            .center(Length::Fill)
        ]
        .spacing(st::space::LG)
        .height(Length::Fill)
        .into();
    }

    let mut shelves = column![].spacing(st::space::XL).width(Length::Fill);
    for &index in app.group_rows.iter().take(24) {
        let group = &app.groups[index];
        let shelf_head = row![
            st::text_unicode(&group.title)
                .font(st::FONT_BOLD)
                .size(st::type_size::EMPHASIS),
            text(format!("{} треков", group.indices.len()))
                .font(st::FONT_MONO)
                .size(st::type_size::CAPTION)
                .color(st::muted())
                .width(Length::Fill),
            button(
                row![
                    super::icons::icon(super::icons::Icon::Play, 13., st::on_accent()),
                    text("Слушать всё").size(st::type_size::CAPTION)
                ]
                .spacing(st::space::XS)
                .align_y(Alignment::Center)
            )
            .padding([6, 12])
            .style(st::primary)
            .on_press(Message::PlayAlbum(group.key.clone())),
            button(text("Все треки").size(st::type_size::CAPTION))
                .padding([6, 12])
                .style(st::secondary)
                .on_press(Message::GroupSelected(index)),
        ]
        .spacing(st::space::SM)
        .align_y(Alignment::Center);

        // Deduplicate releases (albums) inside this genre, up to 4 cards per shelf
        let mut seen = std::collections::HashSet::new();
        let mut cards = row![].spacing(st::space::MD).width(Length::Fill);
        let mut shown = 0usize;
        for &track_idx in &group.indices {
            if shown >= 4 {
                break;
            }
            let Some(track) = app.snapshot.library.get(track_idx) else {
                continue;
            };
            let release = track
                .album
                .as_deref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&track.title);
            let artist = track.artist.as_deref().unwrap_or("Неизвестный исполнитель");
            if !seen.insert((artist.to_lowercase(), release.to_lowercase())) {
                continue;
            }
            shown += 1;
            let card = button(
                column![
                    app.track_covers.view_sized(&track.path, 120.0),
                    st::text_unicode(super::view::ellipsis(release, 20))
                        .font(st::FONT_SEMIBOLD)
                        .size(st::type_size::BODY)
                        .wrapping(iced::widget::text::Wrapping::None),
                    st::text_unicode(super::view::ellipsis(artist, 20))
                        .size(st::type_size::CAPTION)
                        .color(st::muted())
                        .wrapping(iced::widget::text::Wrapping::None),
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .padding(st::space::MD)
            .width(Length::FillPortion(1))
            .style(st::card_interactive)
            .on_press(Message::GroupSelected(index));
            cards = cards.push(card);
        }
        for _ in shown..4 {
            cards = cards.push(container(text("")).width(Length::FillPortion(1)));
        }
        shelves = shelves.push(column![shelf_head, cards].spacing(st::space::MD));
    }

    column![
        header,
        st::scrollable(shelves)
            .id(scrollable::Id::new("muzon-groups"))
            .on_scroll(|v| Message::GroupsScrolled(v.absolute_offset().y))
            .height(Length::Fill)
    ]
    .spacing(st::space::LG)
    .height(Length::Fill)
    .into()
}

pub fn view(app: &RealApp) -> Element<'_, Message> {
    if app.screen == Screen::Albums && app.album_grid.browsing {
        return super::album_grid::view(app);
    }
    if app.screen == Screen::Genres && app.album_grid.browsing {
        return genre_shelves(app);
    }
    let selected = app
        .selected_group
        .as_ref()
        .and_then(|key| app.groups.iter().find(|g| &g.key == key));
    let heading = selected
        .map(|g| g.title.as_str())
        .unwrap_or("Нет результатов");
    let subtitle = selected.map(|g| g.subtitle.as_str()).unwrap_or("");

    if app.screen == Screen::Albums || app.screen == Screen::Genres {
        let back_label = if app.screen == Screen::Albums {
            "Все альбомы"
        } else {
            "Все жанры"
        };
        let detail = column![
            row![button(
                row![
                    super::icons::icon(super::icons::Icon::ChevronLeft, 16., st::foreground()),
                    text(back_label).size(st::type_size::BODY)
                ]
                .spacing(st::space::XS)
                .align_y(Alignment::Center)
            )
            .style(st::secondary)
            .padding([7, 12])
            .on_press(Message::AlbumsBack),],
            row![
                selected
                    .and_then(|g| g.indices.first())
                    .and_then(|&i| app.snapshot.library.get(i))
                    .map(|t| app.track_covers.view_sized(&t.path, 80.0))
                    .unwrap_or_else(|| container(text("")).width(0).into()),
                column![
                    st::text_unicode(heading)
                        .font(st::FONT_BOLD)
                        .size(st::type_size::TITLE),
                    st::text_unicode(subtitle)
                        .size(st::type_size::BODY)
                        .color(st::muted()),
                    text(format!("{} треков", app.filtered.len()))
                        .font(st::FONT_MONO)
                        .size(st::type_size::CAPTION)
                        .color(st::muted()),
                ]
                .spacing(4)
                .width(Length::Fill),
                button(
                    row![
                        super::icons::icon(super::icons::Icon::Play, 15., st::on_accent()),
                        text("Слушать")
                            .font(st::FONT_SEMIBOLD)
                            .size(st::type_size::BODY)
                    ]
                    .spacing(st::space::SM)
                    .align_y(Alignment::Center)
                )
                .style(st::primary)
                .padding([9, 16])
                .on_press_maybe((!app.filtered.is_empty()).then_some(Message::PlayCollection)),
                button(text("В очередь").size(st::type_size::BODY))
                    .style(st::secondary)
                    .padding([9, 14])
                    .on_press_maybe(
                        (!app.filtered.is_empty()).then_some(Message::EnqueueCollection)
                    ),
            ]
            .spacing(st::space::LG)
            .align_y(Alignment::Center),
            library_rows(app)
        ]
        .spacing(st::space::LG)
        .height(Length::Fill);
        return detail.into();
    }

    // Screen::Artists — Variant B: Split-view (compact index left + live profile right)
    const ARTIST_ROW: f32 = 48.0;
    let window = visible_window(app.group_scroll, app.group_rows.len());
    let mut list = column![vertical_space().height(window.start as f32 * ARTIST_ROW)]
        .spacing(2)
        .width(Length::Fill);
    for visible in window.clone() {
        let index = app.group_rows[visible];
        let group = &app.groups[index];
        let is_selected = app.selected_group.as_ref() == Some(&group.key);
        list = list.push(
            button(
                row![
                    artist_avatar(&group.title, 34.0),
                    st::text_unicode(super::view::ellipsis(&group.title, 20))
                        .font(if is_selected {
                            st::FONT_SEMIBOLD
                        } else {
                            st::FONT
                        })
                        .size(st::type_size::BODY)
                        .color(if is_selected {
                            st::accent()
                        } else {
                            st::foreground()
                        })
                        .width(Length::Fill)
                        .wrapping(iced::widget::text::Wrapping::None),
                    text(group.indices.len())
                        .font(st::FONT_MONO)
                        .size(st::type_size::MICRO)
                        .color(st::muted())
                ]
                .spacing(st::space::SM)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(if is_selected { st::selected } else { st::quiet })
            .on_press(Message::GroupSelected(index)),
        );
    }
    list =
        list.push(vertical_space().height((app.group_rows.len() - window.end) as f32 * ARTIST_ROW));
    let artist_list = container(
        st::scrollable(list)
            .id(scrollable::Id::new("muzon-groups"))
            .height(Length::Fill)
            .on_scroll(|v| Message::GroupsScrolled(v.absolute_offset().y)),
    )
    .padding(st::space::SM)
    .width(248)
    .height(Length::Fill)
    .style(st::panel);

    // Collect distinct albums & total duration for the selected artist
    let mut artist_albums: Vec<(String, Option<i32>, String)> = Vec::new();
    let mut seen_albums = std::collections::HashSet::new();
    let mut total_secs = 0.0_f64;
    if let Some(group) = selected {
        for &i in &group.indices {
            if let Some(t) = app.snapshot.library.get(i) {
                total_secs += t.duration_secs.unwrap_or(0.0);
                if let Some(alb) = t.album.as_deref().filter(|s| !s.is_empty()) {
                    if seen_albums.insert(alb.to_lowercase()) && artist_albums.len() < 3 {
                        artist_albums.push((alb.to_owned(), t.year, t.path.clone()));
                    }
                }
            }
        }
    }
    let total_mins = (total_secs / 60.0).round() as u64;
    let album_count = seen_albums.len();

    let mut profile = column![row![
        artist_avatar(heading, 64.0),
        column![
            st::text_unicode(heading)
                .font(st::FONT_BOLD)
                .size(st::type_size::TITLE),
            text(format!(
                "{album_count} альб. · {} треков · {total_mins} мин",
                app.filtered.len()
            ))
            .font(st::FONT_MONO)
            .size(st::type_size::CAPTION)
            .color(st::muted()),
        ]
        .spacing(4)
        .width(Length::Fill),
        button(
            row![
                super::icons::icon(super::icons::Icon::Play, 15., st::on_accent()),
                text("Слушать всё")
                    .font(st::FONT_SEMIBOLD)
                    .size(st::type_size::BODY)
            ]
            .spacing(st::space::SM)
            .align_y(Alignment::Center)
        )
        .style(st::primary)
        .padding([9, 16])
        .on_press_maybe((!app.filtered.is_empty()).then_some(Message::PlayCollection)),
        button(text("В очередь").size(st::type_size::BODY))
            .style(st::secondary)
            .padding([9, 14])
            .on_press_maybe((!app.filtered.is_empty()).then_some(Message::EnqueueCollection)),
    ]
    .spacing(st::space::LG)
    .align_y(Alignment::Center)]
    .spacing(st::space::LG);

    if !artist_albums.is_empty() {
        let mut strip = row![].spacing(st::space::MD).width(Length::Fill);
        for (alb_name, year, cover_path) in artist_albums {
            strip = strip.push(
                container(
                    row![
                        app.track_covers.view_sized(&cover_path, 44.0),
                        column![
                            st::text_unicode(super::view::ellipsis(&alb_name, 22))
                                .font(st::FONT_SEMIBOLD)
                                .size(st::type_size::CAPTION)
                                .wrapping(iced::widget::text::Wrapping::None),
                            text(
                                year.map(|y| y.to_string())
                                    .unwrap_or_else(|| "Альбом".into())
                            )
                            .font(st::FONT_MONO)
                            .size(st::type_size::MICRO)
                            .color(st::muted()),
                        ]
                        .spacing(2)
                        .width(Length::Fill)
                    ]
                    .spacing(st::space::SM)
                    .align_y(Alignment::Center),
                )
                .padding(st::space::SM)
                .width(Length::FillPortion(1))
                .style(st::card),
            );
        }
        profile = profile.push(strip);
    }

    let detail = container(profile.push(library_rows(app)).height(Length::Fill))
        .padding(st::space::XL)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(st::panel);

    column![
        row![
            text("Исполнители")
                .font(st::FONT_BOLD)
                .size(st::type_size::TITLE),
            text(format!(
                "{} исполнителей · {} треков",
                app.group_rows.len(),
                app.snapshot.library.len()
            ))
            .font(st::FONT_MONO)
            .size(st::type_size::CAPTION)
            .color(st::muted()),
        ]
        .spacing(st::space::MD)
        .align_y(Alignment::Center),
        row![artist_list, detail]
            .spacing(st::space::LG)
            .height(Length::Fill)
    ]
    .spacing(st::space::LG)
    .height(Length::Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn track(id: i32, artist: &str, album: &str, number: i32) -> Track {
        Track {
            id,
            path: format!("/{id}"),
            title: format!("Song {id}"),
            artist: Some(artist.into()),
            album: Some(album.into()),
            duration_secs: Some(60.0),
            track_no: Some(number),
            genre: None,
            year: None,
            is_favorite: false,
            tempo: 1.0,
            play_count: 0,
            last_played_at: None,
            added_at: 0.0,
        }
    }
    #[test]
    fn album_keys_do_not_collide_and_tracks_follow_tag_numbers() {
        let library = vec![
            track(1, "A B", "C", 2),
            track(2, "A", "B C", 1),
            track(3, "A B", "C", 1),
        ];
        let groups = build(&library, Screen::Albums);
        assert_eq!(groups.len(), 2);
        assert_eq!(
            groups.iter().find(|g| g.subtitle == "A B").unwrap().indices,
            vec![2, 0]
        );
    }
    #[test]
    fn group_and_track_search_keep_library_indices() {
        let library = vec![
            track(1, "Artist", "Album", 1),
            track(2, "Artist", "Album", 2),
        ];
        let groups = build(&library, Screen::Albums);
        let search = vec!["first song".into(), "second song".into()];
        assert_eq!(groups[0].tracks("album", &search), vec![0, 1]);
        assert_eq!(groups[0].tracks("second", &search), vec![1]);
        assert!(!groups[0].matches("missing", &search));
    }
    #[test]
    fn unknown_genre_is_last_and_known_years_lead_discography() {
        let mut library = vec![
            track(1, "Artist", "Z", 1),
            track(2, "Artist", "A", 2),
            track(3, "Artist", "A", 1),
        ];
        library[0].genre = Some("Rock".into());
        library[1].year = Some(1999);
        library[2].year = Some(1999);
        let genres = build(&library, Screen::Genres);
        assert_eq!(genres.last().unwrap().title, "Без жанра");
        let artists = build(&library, Screen::Artists);
        assert_eq!(artists[0].indices, vec![2, 1, 0]);
    }
}
