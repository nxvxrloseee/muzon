//! Virtual album cards and one bounded background thumbnail batch at a time.
use super::{
    groups::GroupKey,
    message::Message,
    state::{RealApp, Screen},
    style as st,
};
use iced::{
    widget::{button, column, container, hover, image, row, scrollable, text, vertical_space},
    Alignment, Element, Length, Size, Task,
};
use std::{collections::HashMap, ops::Range, path::PathBuf};
const GAP: f32 = 16.;
const CARD_HEIGHT: f32 = 252.;
const CACHE_LIMIT: usize = 256;
pub type Loaded = Vec<(GroupKey, Option<Vec<u8>>)>;
pub struct Grid {
    pub browsing: bool,
    pub viewport: Size,
    cache: HashMap<GroupKey, Option<image::Handle>>,
    directory: PathBuf,
    epoch: u64,
    busy: bool,
}
impl Grid {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            browsing: true,
            viewport: Size::new(1180., 760.),
            cache: HashMap::new(),
            directory,
            epoch: 0,
            busy: false,
        }
    }
    pub fn invalidate(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.cache.clear();
    }
    pub fn finish(&mut self, epoch: u64, loaded: Loaded) {
        self.busy = false;
        if epoch != self.epoch {
            return;
        }
        for (key, bytes) in loaded {
            self.cache.insert(key, bytes.map(image::Handle::from_bytes));
        }
    }
    pub fn columns(&self) -> usize {
        self.columns_for(false)
    }
    pub fn columns_for(&self, queue_open: bool) -> usize {
        let chrome = 224. + if queue_open { 280. } else { 0. } + 56. + st::SCROLL_GUTTER;
        columns((self.viewport.width - chrome).max(1.))
    }
    pub fn window(&self, offset: f32, total: usize) -> Range<usize> {
        self.window_for(offset, total, false)
    }
    pub fn window_for(&self, offset: f32, total: usize, queue_open: bool) -> Range<usize> {
        window(
            offset,
            total,
            self.columns_for(queue_open),
            self.viewport.height,
        )
    }
}
pub fn columns(width: f32) -> usize {
    (((width.max(0.) + GAP) / (184. + GAP)).floor() as usize).clamp(1, 12)
}
pub fn window(offset: f32, total: usize, columns: usize, height: f32) -> Range<usize> {
    let columns = columns.max(1);
    let rows = total.div_ceil(columns);
    let first = ((offset.max(0.) / CARD_HEIGHT).floor() as usize)
        .min(rows)
        .saturating_sub(1);
    let count = (((height.max(0.) / CARD_HEIGHT).ceil() as usize) + 3).clamp(3, 20);
    first * columns
        ..first
            .saturating_add(count)
            .min(rows)
            .saturating_mul(columns)
            .min(total)
}
pub fn load(app: &mut RealApp) -> Task<Message> {
    if app.screen != Screen::Albums || !app.album_grid.browsing || app.hidden || app.album_grid.busy
    {
        return Task::none();
    }
    let window = app.album_grid.window_for(
        app.group_scroll,
        app.group_rows.len(),
        app.queue_panel_visible(),
    );
    let visible: Vec<_> = app.group_rows[window]
        .iter()
        .map(|&i| app.groups[i].key.clone())
        .collect();
    if app.album_grid.cache.len() + 4 > CACHE_LIMIT {
        app.album_grid.cache.retain(|key, _| visible.contains(key));
    }
    let jobs: Vec<_> = visible
        .into_iter()
        .filter(|key| !app.album_grid.cache.contains_key(key))
        .take(4)
        .filter_map(|key| {
            let group = app.groups.iter().find(|g| g.key == key)?;
            let paths = group
                .indices
                .iter()
                .take(4)
                .filter_map(|&i| app.snapshot.library.get(i).map(|t| PathBuf::from(&t.path)))
                .collect::<Vec<_>>();
            Some((key, paths))
        })
        .collect();
    if jobs.is_empty() {
        return Task::none();
    }
    app.album_grid.busy = true;
    let failed: Loaded = jobs.iter().map(|(key, _)| (key.clone(), None)).collect();
    let epoch = app.album_grid.epoch;
    let directory = app.album_grid.directory.clone();
    Task::perform(
        async move {
            let loaded = tokio::task::spawn_blocking(move || {
                jobs.into_iter()
                    .map(|(key, paths)| {
                        let cover = paths
                            .iter()
                            .find_map(|path| {
                                muzon_core::data::covers::read_cover_thumbnail(&directory, path)
                                    .map(|(_, bytes)| bytes)
                            })
                            .filter(|bytes| bytes.len() <= 2 * 1024 * 1024);
                        (key, cover)
                    })
                    .collect::<Loaded>()
            })
            .await
            .unwrap_or(failed);
            (epoch, loaded)
        },
        |(epoch, loaded)| Message::AlbumCovers(epoch, loaded),
    )
}
pub fn view(app: &RealApp) -> Element<'_, Message> {
    let queue_open = app.queue_panel_visible();
    let columns = app.album_grid.columns_for(queue_open);
    let window = app
        .album_grid
        .window_for(app.group_scroll, app.group_rows.len(), queue_open);
    let rows = app.group_rows.len().div_ceil(columns);
    let mut content =
        column![vertical_space().height((window.start / columns) as f32 * CARD_HEIGHT)]
            .spacing(GAP)
            .width(Length::Fill);
    let avail_width =
        (app.album_grid.viewport.width - 224. - if queue_open { 280. } else { 0. } - 84.).max(200.);
    let label_limit = ((avail_width / columns as f32) / 9.5).max(12.) as usize;

    for chunk in app.group_rows[window.clone()].chunks(columns) {
        let mut cards = row![].spacing(GAP).width(Length::Fill);
        for &index in chunk {
            let group = &app.groups[index];
            let handle = app.album_grid.cache.get(&group.key).and_then(|h| h.clone());
            let make_art = |handle: Option<image::Handle>| -> Element<'_, Message> {
                let inner: Element<'_, Message> = if let Some(h) = handle {
                    image(h)
                        .width(Length::Fill)
                        .height(156.)
                        .content_fit(iced::ContentFit::Cover)
                        .into()
                } else {
                    container(super::icons::icon(
                        super::icons::Icon::Album,
                        44.,
                        st::muted(),
                    ))
                    .center(Length::Fill)
                    .style(|_| st::surface(st::hover()))
                    .into()
                };
                container(inner)
                    .height(156.)
                    .width(Length::Fill)
                    .clip(true)
                    .style(|_| iced::widget::container::Style {
                        border: iced::Border {
                            radius: st::radius::CONTROL.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    })
                    .into()
            };
            let make_caption = || -> Element<'_, Message> {
                button(
                    column![
                        st::text_unicode(super::view::ellipsis(&group.title, label_limit))
                            .font(st::FONT_SEMIBOLD)
                            .size(st::type_size::BODY)
                            .wrapping(iced::widget::text::Wrapping::None),
                        st::text_unicode(super::view::ellipsis(&group.subtitle, label_limit))
                            .size(st::type_size::CAPTION)
                            .color(st::muted())
                            .wrapping(iced::widget::text::Wrapping::None),
                        text(format!(
                            "{}{} треков",
                            group
                                .year_label()
                                .map(|y| format!("{y} · "))
                                .unwrap_or_default(),
                            group.indices.len()
                        ))
                        .font(st::FONT_MONO)
                        .size(st::type_size::MICRO)
                        .color(st::muted())
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                )
                .padding([4, 2])
                .width(Length::Fill)
                .style(st::quiet)
                .on_press(Message::AlbumSelected(group.key.clone()))
                .into()
            };

            let normal_card = container(
                column![
                    button(make_art(handle.clone()))
                        .padding(0)
                        .width(Length::Fill)
                        .style(st::quiet)
                        .on_press(Message::PlayAlbum(group.key.clone())),
                    make_caption(),
                ]
                .spacing(st::space::SM),
            )
            .padding(st::space::MD)
            .width(Length::Fill)
            .style(st::card);

            let hovered_art = iced::widget::stack![
                make_art(handle),
                container(
                    button(
                        container(super::icons::icon(
                            super::icons::Icon::Play,
                            18.,
                            st::on_accent(),
                        ))
                        .center(46)
                    )
                    .padding(0)
                    .style(st::circle_play)
                    .on_press(Message::PlayAlbum(group.key.clone()))
                )
                .center(Length::Fill)
                .style(|_| iced::widget::container::Style {
                    background: Some(iced::Color::from_rgba(0., 0., 0., 0.42).into()),
                    border: iced::Border {
                        radius: st::radius::CONTROL.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
            ];

            let hovered_card =
                container(column![hovered_art, make_caption()].spacing(st::space::SM))
                    .padding(st::space::MD)
                    .width(Length::Fill)
                    .style(|_| iced::widget::container::Style {
                        border: iced::Border {
                            color: st::accent(),
                            width: 1.0,
                            radius: st::radius::CARD.into(),
                        },
                        ..st::surface(st::hover())
                    });

            cards = cards
                .push(container(hover(normal_card, hovered_card)).width(Length::FillPortion(1)));
        }
        for _ in chunk.len()..columns {
            cards = cards.push(container(text("")).width(Length::FillPortion(1)));
        }
        content = content.push(
            container(cards)
                .height(CARD_HEIGHT)
                .align_y(iced::alignment::Vertical::Top),
        );
    }
    let end = window.end.div_ceil(columns);
    content = content.push(vertical_space().height(rows.saturating_sub(end) as f32 * CARD_HEIGHT));
    let mut heading = column![
        text("Альбомы").size(st::type_size::TITLE),
        text(format!("Альбомов: {}", app.group_rows.len()))
            .size(st::type_size::CAPTION)
            .color(st::muted())
    ]
    .spacing(st::space::SM);
    if app.group_rows.is_empty() {
        heading = heading.push(
            column![
                text("Альбомы не найдены"),
                button("Выбрать папку…")
                    .style(st::primary)
                    .padding(st::space::SM)
                    .on_press_maybe((!app.folder_picker_open).then_some(Message::PickFolder))
            ]
            .spacing(st::space::SM),
        );
    }
    heading
        .push(
            container(
                st::scrollable(content)
                    .id(scrollable::Id::new("muzon-groups"))
                    .height(Length::Fill)
                    .on_scroll(|v| Message::GroupsScrolled(v.absolute_offset().y))
                    .style(st::scroll),
            )
            .height(Length::Fill)
            .width(Length::Fill)
            .clip(true),
        )
        .spacing(18)
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .into()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn virtual_window_is_aligned_bounded_and_covers_bottom() {
        for total in [0, 1, 2, 37, 5000] {
            for columns in 1..=12 {
                for offset in [0., 235., 236., 5000., 10000000.] {
                    let r = window(offset, total, columns, 760.);
                    assert!(r.start <= r.end && r.end <= total);
                    assert_eq!(r.start % columns, 0);
                    assert!(r.len() <= 20 * columns);
                }
            }
        }
        assert_eq!(columns(480.), 2);
        assert_eq!(columns(884.), 4);
        assert_eq!(columns(984.), 5);
        let grid = Grid::new(PathBuf::new());
        assert!(grid.columns_for(true) <= grid.columns_for(false));
    }
    #[test]
    fn stale_thumbnails_are_ignored_and_cache_can_reload() {
        let mut grid = Grid::new(PathBuf::new());
        grid.busy = true;
        grid.invalidate();
        grid.finish(0, vec![(("a".into(), "b".into()), None)]);
        assert!(!grid.busy);
        assert!(grid.cache.is_empty());
    }
}
