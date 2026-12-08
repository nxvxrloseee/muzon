//! Views render immutable core snapshots. Only visible list rows become widgets.
use super::{
    collections, focus,
    icons::{icon, Icon},
    style as st,
};
use super::{
    message::Message,
    state::{RealApp, Screen, LIBRARY_LIST, QUEUE_LIST},
};
use crate::ui::{current_lyric_line, mmss, visible_window, ROW_HEIGHT};
use iced::alignment::Vertical;
use iced::widget::{
    button, column, container, hover, image, row, scrollable, slider, text, text_input, tooltip,
    vertical_space,
};
use iced::{Alignment, Element, Length};
use muzon_queue::RepeatMode;

pub(super) fn ellipsis(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let prefix: String = value.chars().take(limit.saturating_sub(1)).collect();
    format!("{prefix}…")
}
fn short_text<'a>(value: &'a str, limit: usize, size: u16) -> Element<'a, Message> {
    tooltip(
        st::text_unicode(ellipsis(value, limit))
            .size(size)
            .wrapping(iced::widget::text::Wrapping::None),
        st::text_unicode(value).size(st::type_size::BODY),
        tooltip::Position::Top,
    )
    .style(st::card)
    .into()
}
fn row_number(index: usize, current: bool) -> Element<'static, Message> {
    let normal: Element<'static, Message> = if current {
        container(icon(Icon::Play, 13., st::accent()))
            .center(26)
            .into()
    } else {
        container(
            text((index + 1).to_string())
                .font(st::FONT_MONO)
                .size(st::type_size::MICRO)
                .color(st::muted()),
        )
        .center(26)
        .into()
    };
    hover(
        normal,
        container(icon(Icon::Play, 14., st::foreground()))
            .center(26)
            .style(|_| iced::widget::container::Style {
                border: iced::Border {
                    radius: st::radius::CONTROL.into(),
                    ..Default::default()
                },
                ..st::surface(st::hover())
            }),
    )
}
fn format_badge<'a>(app: &'a RealApp, path: &'a str) -> Element<'a, Message> {
    let label = app
        .track_covers
        .format(path)
        .map(str::to_owned)
        .unwrap_or_else(|| {
            std::path::Path::new(path)
                .extension()
                .and_then(|v| v.to_str())
                .unwrap_or("—")
                .to_uppercase()
        });
    let compact = label
        .replace(" кГц / ", "/")
        .replace(" бит", "")
        .replace(" кГц", "k");
    tooltip(
        container(
            text(ellipsis(&compact, 12))
                .font(st::FONT_MONO)
                .wrapping(iced::widget::text::Wrapping::None)
                .size(st::type_size::MICRO)
                .color(st::muted()),
        )
        .padding([3, 7])
        .style(st::badge)
        .clip(true),
        text(label).size(st::type_size::CAPTION),
        tooltip::Position::Top,
    )
    .style(st::card)
    .into()
}
fn focused_icon_action(
    app: &RealApp,
    glyph: Icon,
    label: &'static str,
    message: Option<Message>,
) -> Element<'static, Message> {
    let child = collections::icon_action(app, glyph, label, message.clone());
    focus::action(child, if focus_enabled(app) { message } else { None })
}
fn focus_enabled(app: &RealApp) -> bool {
    app.editor.is_none()
        && app.palette.is_none()
        && app.collection_overlay.is_none()
        && app.hotkeys.capture.is_none()
        && !app.closing
}
fn nav<'a>(app: &'a RealApp, screen: Screen, label: &str, glyph: Icon) -> Element<'a, Message> {
    let active = app.screen == screen
        || (screen == Screen::LibrarySettings && super::settings::contains(app.screen));
    let button = button(
        row![
            icon(glyph, 17.0, if active { st::accent() } else { st::muted() }),
            text(label.to_owned())
                .font(if active { st::FONT_SEMIBOLD } else { st::FONT })
                .size(st::type_size::BODY)
                .color(if active {
                    st::accent()
                } else {
                    st::foreground()
                })
        ]
        .spacing(st::space::MD)
        .align_y(Alignment::Center),
    )
    .padding([9, 12])
    .width(Length::Fill)
    .style(if active { st::selected } else { st::quiet })
    .on_press(Message::ScreenSelected(screen));
    focus::action(
        button,
        focus_enabled(app).then_some(Message::ScreenSelected(screen)),
    )
}
pub fn view(app: &RealApp) -> Element<'_, Message> {
    let mut bottom_nav = column![].spacing(st::space::XS);
    if app.snapshot.sleep.end_of_track {
        bottom_nav = bottom_nav.push(
            container(
                text("Сон · после трека")
                    .font(st::FONT_MONO)
                    .size(st::type_size::MICRO)
                    .color(st::accent()),
            )
            .padding([4, 10]),
        );
    } else if let Some(seconds) = app.snapshot.sleep.remaining_secs {
        bottom_nav = bottom_nav.push(
            container(
                text(format!("Сон · {}:{:02}", seconds / 60, seconds % 60))
                    .font(st::FONT_MONO)
                    .size(st::type_size::MICRO)
                    .color(st::accent()),
            )
            .padding([4, 10]),
        );
    }
    bottom_nav = bottom_nav.push(nav(
        app,
        Screen::LibrarySettings,
        "Настройки",
        Icon::Settings,
    ));
    let sidebar = container(
        column![
            container(
                row![
                    icon(Icon::Music, 20., st::accent()),
                    text("Muzon")
                        .font(st::FONT_BOLD)
                        .size(st::type_size::HEADING)
                ]
                .spacing(st::space::SM)
                .align_y(Alignment::Center)
            )
            .padding([2, 8]),
            container(
                row![
                    icon(Icon::Search, 15., st::muted()),
                    text_input("Поиск…", &app.query)
                        .id(iced::widget::text_input::Id::new("muzon-search"))
                        .on_input(Message::SearchChanged)
                        .padding([6, 4])
                        .size(st::type_size::BODY)
                        .style(st::input),
                    button(
                        container(
                            text("Ctrl K")
                                .font(st::FONT_MONO)
                                .size(st::type_size::MICRO)
                                .color(st::muted())
                        )
                        .padding([2, 6])
                        .style(st::badge)
                    )
                    .padding(0)
                    .style(st::quiet)
                    .on_press(Message::Shortcut(super::shortcuts::Shortcut::Palette))
                ]
                .spacing(st::space::XS)
                .align_y(Alignment::Center)
            )
            .padding([2, 8])
            .style(st::card),
            st::scrollable(
                column![
                    container(
                        text("Медиатека")
                            .font(st::FONT_SEMIBOLD)
                            .size(st::type_size::MICRO)
                            .color(st::muted())
                    )
                    .padding([4, 10]),
                    nav(app, Screen::Library, "Библиотека", Icon::Library),
                    nav(app, Screen::Albums, "Альбомы", Icon::Album),
                    nav(app, Screen::Artists, "Исполнители", Icon::Artist),
                    nav(app, Screen::Genres, "Жанры", Icon::Genre),
                    vertical_space().height(st::space::MD),
                    container(
                        text("Коллекции")
                            .font(st::FONT_SEMIBOLD)
                            .size(st::type_size::MICRO)
                            .color(st::muted())
                    )
                    .padding([4, 10]),
                    nav(app, Screen::Favorites, "Избранное", Icon::Heart),
                    nav(app, Screen::Smart, "Подборки", Icon::Smart),
                    nav(app, Screen::Playlists, "Плейлисты", Icon::Playlist),
                ]
                .spacing(st::space::XS)
            )
            .height(Length::Fill),
            bottom_nav,
        ]
        .spacing(st::space::LG)
        .padding([18, 12])
        .width(224)
        .height(Length::Fill),
    )
    .style(|_| iced::widget::container::Style {
        border: iced::Border {
            color: st::divider(),
            width: 1.0,
            ..Default::default()
        },
        ..st::surface(st::sidebar())
    });
    let content = if super::settings::contains(app.screen) {
        super::settings::view(app)
    } else {
        match app.screen {
            Screen::Library => library(app),
            Screen::Albums | Screen::Artists | Screen::Genres => super::groups::view(app),
            Screen::Favorites => collections::favorites(app),
            Screen::Smart => smart(app),
            Screen::Playlists => collections::playlists(app),
            Screen::LibrarySettings => library_settings(app),
            Screen::Audio => super::audio_settings::view(app),
            Screen::Sleep => super::sleep::view(app),
            Screen::Shortcuts => super::hotkeys::view(app),
            Screen::Appearance => super::appearance::view(app),
            Screen::Cloud => super::services::cloud(app),
            Screen::Scrobble => super::services::scrobble(app),
            Screen::NowPlaying => now_playing(app),
            Screen::Queue => queue(app),
        }
    };
    let main: Element<'_, Message> = if app.screen == Screen::NowPlaying {
        container(
            column![
                button(
                    row![
                        icon(Icon::ChevronLeft, 16., st::foreground()),
                        text("Свернуть").size(st::type_size::BODY)
                    ]
                    .spacing(st::space::XS)
                    .align_y(Alignment::Center)
                )
                .padding([8, 14])
                .style(st::secondary)
                .on_press(Message::ScreenSelected(Screen::Library)),
                content
            ]
            .spacing(st::space::XL),
        )
        .padding(28)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| {
            st::art_background(if app.media.track_path == app.snapshot.current_path {
                app.media.dominant_color
            } else {
                None
            })
        })
        .into()
    } else {
        let mut shell = row![
            sidebar,
            container(content)
                .padding(if app.album_grid.viewport.width < 1040. {
                    [18, 18]
                } else {
                    [24, 28]
                })
                .width(Length::Fill)
                .height(Length::Fill)
        ]
        .height(Length::Fill);
        if app.queue_panel_visible() {
            shell = shell.push(queue_sidebar(app));
        }
        shell.into()
    };
    let main = if app.screen == Screen::NowPlaying
        && app.media.track_path.as_deref() == app.snapshot.current_path.as_deref()
    {
        if let Some(handle) = &app.cover {
            iced::widget::stack![
                image(handle.clone())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(iced::ContentFit::Cover),
                container(main)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(|_| st::surface(iced::Color {
                        a: 0.94,
                        ..st::background()
                    }))
            ]
            .into()
        } else {
            main
        }
    } else {
        main
    };
    let mut body = column![main].height(Length::Fill);
    if let Some(error) = app
        .ui_error
        .as_ref()
        .or(app.snapshot.error.as_ref())
        .or(app.snapshot.audio_error.as_ref())
    {
        let mut notice = row![text(error)
            .size(st::type_size::CAPTION)
            .color(st::danger())
            .width(Length::Fill)]
        .spacing(10)
        .align_y(Alignment::Center);
        if app.audio_close_failed && !app.closing {
            notice = notice
                .push(
                    button(text("Повторить").size(st::type_size::CAPTION))
                        .style(st::secondary)
                        .padding([7, 10])
                        .on_press(Message::Quit),
                )
                .push(
                    button(text("Закрыть всё равно").size(st::type_size::CAPTION))
                        .style(st::quiet)
                        .padding([7, 10])
                        .on_press(Message::DiscardAudioAndQuit),
                );
        }
        body = body.push(container(notice).padding([6, 18]));
    }
    let base: Element<'_, Message> = container(
        body.push(player_bar(app))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .style(|_| st::surface(st::background()))
    .into();
    if let Some(overlay) = super::editor::overlay(app) {
        iced::widget::stack![base, iced::widget::opaque(overlay)].into()
    } else if let Some(overlay) = super::palette::overlay(app) {
        iced::widget::stack![base, iced::widget::opaque(overlay)].into()
    } else if let Some(overlay) = collections::overlay(app) {
        iced::widget::stack![base, iced::widget::opaque(overlay)].into()
    } else {
        base
    }
}
fn library(app: &RealApp) -> Element<'_, Message> {
    let header = row![
        text("Библиотека")
            .font(st::FONT_BOLD)
            .size(st::type_size::TITLE),
        text(format!("{} треков", app.filtered.len()))
            .font(st::FONT_MONO)
            .size(st::type_size::CAPTION)
            .color(st::muted())
    ]
    .spacing(st::space::MD)
    .align_y(Alignment::Center);

    if app.snapshot.library.is_empty() && app.query.trim().is_empty() {
        let onboarding = container(
            column![
                container(icon(Icon::FolderOpen, 32., st::accent()))
                    .center(64)
                    .style(st::card),
                text("Добавьте папку с музыкой")
                    .font(st::FONT_BOLD)
                    .size(st::type_size::HEADING),
                text("Укажите папку для первого сканирования. Позже управление папками и обновление будут доступны в Настройках → Библиотека.")
                    .size(st::type_size::BODY)
                    .color(st::muted()),
                text_input("Путь к папке с музыкой", &app.folder_input)
                    .on_input(Message::FolderInputChanged)
                    .on_submit(Message::AddFolder)
                    .padding(10)
                    .size(st::type_size::BODY)
                    .style(st::input),
                row![
                    button(
                        row![
                            icon(Icon::FolderOpen, 16., st::on_accent()),
                            text(if app.folder_picker_open {
                                "Выбор папки…"
                            } else {
                                "Выбрать папку…"
                            })
                            .font(st::FONT_SEMIBOLD)
                            .size(st::type_size::BODY)
                        ]
                        .spacing(st::space::SM)
                        .align_y(Alignment::Center)
                    )
                    .padding([10, 16])
                    .style(st::primary)
                    .on_press_maybe((!app.folder_picker_open).then_some(Message::PickFolder)),
                    button(text("Добавить путь").size(st::type_size::BODY))
                        .padding([10, 16])
                        .style(st::secondary)
                        .on_press_maybe(
                            (!app.folder_input.trim().is_empty()).then_some(Message::AddFolder)
                        ),
                ]
                .spacing(st::space::SM)
            ]
            .spacing(st::space::LG)
            .max_width(480),
        )
        .padding(st::space::XXL)
        .style(st::panel);
        return column![header, container(onboarding).center(Length::Fill)]
            .spacing(st::space::XL)
            .height(Length::Fill)
            .into();
    }

    let content = column![header].spacing(st::space::LG);
    if app.filtered.is_empty() {
        return content
            .push(
                container(
                    text("По запросу ничего не найдено.")
                        .size(st::type_size::BODY)
                        .color(st::muted()),
                )
                .center(Length::Fill),
            )
            .height(Length::Fill)
            .into();
    }
    content.push(library_rows(app)).height(Length::Fill).into()
}
pub(super) fn library_settings(app: &RealApp) -> Element<'_, Message> {
    let mut card = column![
        text("Папки и сканирование")
            .font(st::FONT_SEMIBOLD)
            .size(st::type_size::EMPHASIS),
        text(format!(
            "В библиотеке сейчас {} треков.",
            app.snapshot.library.len()
        ))
        .font(st::FONT_MONO)
        .size(st::type_size::CAPTION)
        .color(st::muted()),
        text_input("Путь к папке с музыкой", &app.folder_input)
            .on_input(Message::FolderInputChanged)
            .on_submit(Message::AddFolder)
            .padding(10)
            .size(st::type_size::BODY)
            .style(st::input),
        row![
            button(
                row![
                    icon(Icon::FolderOpen, 16., st::on_accent()),
                    text(if app.folder_picker_open {
                        "Выбор папки…"
                    } else {
                        "Выбрать папку…"
                    })
                    .size(st::type_size::BODY)
                ]
                .spacing(st::space::SM)
                .align_y(Alignment::Center)
            )
            .padding([10, 14])
            .style(st::primary)
            .on_press_maybe((!app.folder_picker_open).then_some(Message::PickFolder)),
            button(text("Добавить путь").size(st::type_size::BODY))
                .padding([10, 14])
                .style(st::secondary)
                .on_press_maybe(
                    (!app.folder_input.trim().is_empty()).then_some(Message::AddFolder)
                ),
            button(
                row![
                    icon(Icon::Refresh, 15., st::foreground()),
                    text(if app.snapshot.scanning {
                        "Сканирование…"
                    } else {
                        "Обновить библиотеку"
                    })
                    .size(st::type_size::BODY)
                ]
                .spacing(st::space::SM)
                .align_y(Alignment::Center)
            )
            .padding([10, 14])
            .style(st::secondary)
            .on_press_maybe((!app.snapshot.scanning).then_some(Message::Rescan)),
        ]
        .spacing(st::space::SM)
    ]
    .spacing(st::space::MD);
    if let Some(message) = &app.snapshot.message {
        card = card.push(
            text(message)
                .font(st::FONT_MONO)
                .size(st::type_size::CAPTION)
                .color(st::muted()),
        );
    }
    st::scrollable(
        column![container(card).padding(st::space::XL).style(st::card)].spacing(st::space::LG),
    )
    .height(Length::Fill)
    .into()
}
pub(super) fn library_rows(app: &RealApp) -> Element<'_, Message> {
    let total = app.filtered.len();
    let window = visible_window(app.library_scroll, total);
    let mut rows =
        column![vertical_space().height(window.start as f32 * ROW_HEIGHT)].width(Length::Fill);
    for visible in window.clone() {
        let track = &app.snapshot.library[app.filtered[visible]];
        let current = app.snapshot.current_path.as_deref() == Some(track.path.as_str());
        let subtitle = match (track.artist.as_deref(), track.album.as_deref()) {
            (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => format!("{a} · {b}"),
            (Some(a), _) if !a.is_empty() => a.to_owned(),
            (_, Some(b)) if !b.is_empty() => b.to_owned(),
            _ => "Неизвестный исполнитель".to_owned(),
        };
        let label = row![
            row_number(visible, current),
            app.track_covers.view(&track.path),
            column![
                st::text_unicode(ellipsis(&track.title, 48))
                    .font(if current { st::FONT_SEMIBOLD } else { st::FONT })
                    .size(st::type_size::BODY)
                    .color(if current {
                        st::accent()
                    } else {
                        st::foreground()
                    })
                    .wrapping(iced::widget::text::Wrapping::None),
                st::text_unicode(ellipsis(&subtitle, 56))
                    .size(st::type_size::CAPTION)
                    .color(st::muted())
                    .wrapping(iced::widget::text::Wrapping::None),
            ]
            .spacing(3)
            .width(Length::Fill),
            format_badge(app, &track.path),
            text(mmss(track.duration_secs.unwrap_or(0.0)))
                .font(st::FONT_MONO)
                .width(46)
                .align_x(iced::alignment::Horizontal::Right)
                .size(st::type_size::CAPTION)
                .color(st::muted())
        ]
        .spacing(st::space::MD)
        .align_y(Alignment::Center);
        let play = button(
            container(label)
                .clip(true)
                .height(ROW_HEIGHT)
                .align_y(Vertical::Center)
                .padding([6, 10]),
        )
        .width(Length::Fill)
        .padding(0)
        .style(move |_, status| st::track(current, status))
        .on_press(Message::TrackRowClicked(visible));
        let mut actions = row![
            play,
            collections::favorite_button(app, track),
            focused_icon_action(
                app,
                Icon::Edit,
                "Редактор тегов / LRC",
                Some(Message::OpenEditor(track.id))
            ),
            focused_icon_action(
                app,
                Icon::ListPlus,
                "В плейлист",
                (!app.playlist_busy).then_some(Message::OpenPlaylistPicker(track.id))
            ),
            focused_icon_action(
                app,
                Icon::Plus,
                "Добавить в очередь",
                Some(Message::EnqueueRow(visible))
            )
        ]
        .spacing(st::space::XS)
        .align_y(Alignment::Center);
        if app.screen == Screen::Playlists {
            if let Some(id) = app.selected_playlist {
                actions = actions
                    .push(focused_icon_action(
                        app,
                        Icon::Up,
                        "Выше в плейлисте",
                        (!app.playlist_busy).then_some(Message::EditPlaylist(
                            muzon_core::controller::PlaylistEdit::Move {
                                id,
                                track: track.id,
                                offset: -1,
                            },
                        )),
                    ))
                    .push(focused_icon_action(
                        app,
                        Icon::Down,
                        "Ниже в плейлисте",
                        (!app.playlist_busy).then_some(Message::EditPlaylist(
                            muzon_core::controller::PlaylistEdit::Move {
                                id,
                                track: track.id,
                                offset: 1,
                            },
                        )),
                    ))
                    .push(focused_icon_action(
                        app,
                        Icon::Close,
                        "Убрать из плейлиста",
                        (!app.playlist_busy).then_some(Message::EditPlaylist(
                            muzon_core::controller::PlaylistEdit::Remove {
                                id,
                                track: track.id,
                            },
                        )),
                    ));
            }
        }
        rows = rows.push(actions);
    }
    rows = rows.push(vertical_space().height((total - window.end) as f32 * ROW_HEIGHT));
    st::scrollable(rows)
        .id(scrollable::Id::new(LIBRARY_LIST))
        .on_scroll(|v| Message::LibraryScrolled(v.absolute_offset().y))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
fn queue(app: &RealApp) -> Element<'_, Message> {
    let controls = column![
        text("Очередь").size(st::type_size::TITLE),
        row![
            button(if app.snapshot.shuffle {
                "Перемешивание: вкл."
            } else {
                "Перемешивание: выкл."
            })
            .style(if app.snapshot.shuffle {
                st::selected
            } else {
                st::quiet
            })
            .padding([9, 12])
            .on_press(Message::ToggleShuffle),
            button(match app.snapshot.repeat {
                RepeatMode::Off => "Без повтора",
                RepeatMode::All => "Повтор очереди",
                RepeatMode::One => "Повтор трека",
            })
            .style(st::secondary)
            .padding([9, 12])
            .on_press(Message::CycleRepeat)
        ]
        .spacing(st::space::SM)
    ]
    .spacing(10);
    let total = app.snapshot.display.len();
    let window = visible_window(app.queue_scroll, total);
    let mut rows =
        column![vertical_space().height(window.start as f32 * ROW_HEIGHT)].width(Length::Fill);
    for visible in window.clone() {
        let index = app.snapshot.display[visible];
        let track = &app.snapshot.queue[index];
        let label = format!(
            "{}{} — {}",
            if app.snapshot.cursor == Some(index) {
                ">  "
            } else {
                ""
            },
            track.title,
            track.artist.as_deref().unwrap_or("—")
        );
        rows = rows.push(
            iced::widget::mouse_area(
                row![
                    iced::widget::mouse_area(
                        container(icon(Icon::Queue, 16., st::muted()))
                            .width(24)
                            .height(ROW_HEIGHT)
                            .align_y(Vertical::Center)
                    )
                    .on_press(Message::QueueDragStart(visible))
                    .interaction(iced::mouse::Interaction::Grab),
                    button(
                        container(
                            tooltip(
                                st::text_unicode(ellipsis(
                                    &label,
                                    if app.album_grid.viewport.width < 1040. {
                                        32
                                    } else {
                                        64
                                    }
                                ))
                                .size(st::type_size::BODY)
                                .wrapping(iced::widget::text::Wrapping::None),
                                st::text_unicode(label).size(st::type_size::BODY),
                                tooltip::Position::Top
                            )
                            .style(st::card)
                        )
                        .height(ROW_HEIGHT)
                        .align_y(Vertical::Center)
                    )
                    .padding(0)
                    .width(Length::Fill)
                    .style(move |_, status| st::track(
                        app.snapshot.cursor == Some(index)
                            || app.queue_drag.as_ref().is_some_and(|d| d.to == visible),
                        status
                    ))
                    .on_press(Message::QueueRowClicked(visible)),
                    button("Выше")
                        .style(st::quiet)
                        .padding([4, 6])
                        .height(ROW_HEIGHT)
                        .on_press_maybe(
                            (visible > 0)
                                .then_some(Message::QueueMove(visible, visible.saturating_sub(1)))
                        ),
                    button("Ниже")
                        .style(st::quiet)
                        .padding([4, 6])
                        .height(ROW_HEIGHT)
                        .on_press_maybe(
                            (visible + 1 < total)
                                .then_some(Message::QueueMove(visible, visible + 1))
                        ),
                    button("×")
                        .style(st::quiet)
                        .width(32)
                        .height(ROW_HEIGHT)
                        .on_press(Message::QueueRemove(visible))
                ]
                .spacing(6),
            )
            .on_enter(Message::QueueDragHover(visible)),
        );
    }
    rows = rows.push(vertical_space().height((total - window.end) as f32 * ROW_HEIGHT));
    column![
        controls,
        st::scrollable(rows)
            .id(scrollable::Id::new(QUEUE_LIST))
            .on_scroll(|v| Message::QueueScrolled(v.absolute_offset().y))
            .height(Length::Fill)
            .width(Length::Fill)
    ]
    .spacing(15)
    .height(Length::Fill)
    .into()
}
fn now_playing(app: &RealApp) -> Element<'_, Message> {
    let Some(track) = app.snapshot.current_track() else {
        return container(text("Выберите трек в библиотеке").size(st::type_size::TITLE))
            .center(Length::Fill)
            .into();
    };
    let art_size = ((app.album_grid.viewport.width - 112.) * 0.40)
        .min(app.album_grid.viewport.height - 300.)
        .clamp(96., 400.);
    let media_matches = app.media.track_path.as_deref() == Some(track.path.as_str());
    let cover: Element<'_, Message> = if media_matches {
        if let Some(handle) = &app.cover {
            image(handle.clone())
                .width(art_size)
                .height(art_size)
                .content_fit(iced::ContentFit::Contain)
                .into()
        } else {
            container(icon(Icon::Music, 72.0, st::muted()))
                .center(art_size)
                .style(st::card)
                .into()
        }
    } else {
        container(icon(Icon::Music, 72.0, st::muted()))
            .center(art_size)
            .style(st::card)
            .into()
    };
    let mut details = column![
        cover,
        row![
            container(short_text(&track.title, 26, st::type_size::TITLE))
                .width(Length::Fill)
                .clip(true),
            collections::favorite_button(app, track)
        ]
        .align_y(Alignment::Center),
        st::text_unicode(track.artist.as_deref().unwrap_or("Неизвестный исполнитель"))
            .size(st::type_size::EMPHASIS)
            .color(st::muted()),
        st::text_unicode(track.album.as_deref().unwrap_or(""))
            .size(st::type_size::BODY)
            .color(st::muted()),
        focus::action(
            button(
                container(icon(
                    if app.snapshot.is_playing {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    22.0,
                    st::foreground()
                ))
                .center(24)
            )
            .padding(st::space::MD)
            .style(st::primary)
            .on_press(Message::TogglePlay),
            focus_enabled(app).then_some(Message::TogglePlay)
        )
    ]
    .spacing(14)
    .width(Length::Fill);
    let output = &app.snapshot.output_status;
    if output.mode == muzon_core::domain::playback_settings::OutputMode::BitPerfect {
        let label = if let Some(format) = &output.negotiated_format {
            format!(
                "ALSA · {} Гц · {} · {} кан.",
                format.rate, format.format, format.channels
            )
        } else {
            "ALSA · формат выхода не получен".to_owned()
        };
        let status = output
            .error
            .as_deref()
            .unwrap_or(if output.bit_perfect_verified {
                "Bit-perfect подтверждён"
            } else {
                "Bit-perfect не подтверждён"
            });
        details = details
            .push(text(label).size(st::type_size::CAPTION).color(st::muted()))
            .push(
                tooltip(
                    text(status)
                        .size(st::type_size::CAPTION)
                        .color(if output.error.is_some() {
                            st::danger()
                        } else {
                            st::muted()
                        }),
                    text(output.device.as_deref().unwrap_or("Устройство не выбрано")),
                    tooltip::Position::Top,
                )
                .style(st::card),
            );
    }
    if app.appearance.prefs.spectrum {
        let mut bars = row![].spacing(2).height(64).align_y(Alignment::End);
        for index in 0..48 {
            let value = if app.snapshot.is_playing {
                app.spectrum.get(index).copied().unwrap_or(0.).clamp(0., 1.)
            } else {
                0.
            };
            bars = bars.push(
                container(vertical_space().height((value * 60.).max(2.)))
                    .width(Length::FillPortion(1))
                    .style(|_| st::surface(st::accent())),
            );
        }
        details = details.push(bars);
    }
    let details = st::scrollable(
        container(details)
            .padding(st::space::LG)
            .width(art_size + 32.)
            .style(|theme| {
                let mut style = st::card(theme);
                style.border.radius = st::radius::PANEL.into();
                style
            }),
    )
    .width(art_size + 32.)
    .height(Length::Fill)
    .style(st::scroll);
    let mut lines = column![text("Текст песни")
        .size(st::type_size::CAPTION)
        .color(st::muted())]
    .spacing(14)
    .width(Length::Fill);
    if media_matches && !app.media.lyrics.is_empty() {
        let times: Vec<f64> = app.media.lyrics.iter().map(|line| line.time_secs).collect();
        let active = current_lyric_line(&times, app.snapshot.position_secs);
        // Bound the displayed lyric window too; keep the active line in view.
        let start = active.unwrap_or(0).saturating_sub(2);
        for (index, line) in app.media.lyrics.iter().enumerate().skip(start).take(12) {
            lines = lines.push(
                st::text_unicode(&line.text)
                    .size(if Some(index) == active {
                        st::type_size::TITLE
                    } else {
                        st::type_size::EMPHASIS
                    })
                    .color(if Some(index) == active {
                        st::foreground()
                    } else {
                        st::muted()
                    }),
            );
        }
    } else {
        lines = lines.push(
            text(if media_matches && app.media.loaded {
                "Локальный текст не найден"
            } else {
                "Загрузка обложки и текста…"
            })
            .size(st::type_size::BODY),
        );
    }
    let right: Element<'_, Message> =
        if media_matches && app.media.loaded && app.media.lyrics.is_empty() {
            let mut preview = column![text("Далее в очереди").size(st::type_size::EMPHASIS)]
                .spacing(st::space::SM);
            for (visible, &index) in app.snapshot.display.iter().enumerate().take(12) {
                let queued = &app.snapshot.queue[index];
                preview = preview.push(
                    button(
                        container(short_text(&queued.title, 30, st::type_size::BODY))
                            .width(Length::Fill)
                            .clip(true),
                    )
                    .style(st::quiet)
                    .padding(st::space::SM)
                    .width(Length::Fill)
                    .on_press(Message::QueueRowClicked(visible)),
                );
            }
            preview = preview.push(
                button("Вся очередь")
                    .style(st::secondary)
                    .padding(st::space::SM)
                    .on_press(Message::ScreenSelected(Screen::Queue)),
            );
            st::scrollable(preview).height(Length::Fill).into()
        } else {
            st::scrollable(lines).height(Length::Fill).into()
        };
    row![
        details,
        container(right)
            .padding(st::space::LG)
            .height(Length::Fill)
            .width(Length::Fill)
            .style(st::card)
    ]
    .spacing(st::space::XL)
    .align_y(Alignment::Center)
    .height(Length::Fill)
    .into()
}
fn control<'a>(
    app: &RealApp,
    glyph: Icon,
    message: Message,
    filled: bool,
    label: &'a str,
) -> Element<'a, Message> {
    let button = button(container(icon(glyph, 17.0, st::foreground())).center(18))
        .padding(10)
        .style(move |theme, status| {
            let mut style = if filled {
                st::secondary(theme, status)
            } else {
                st::quiet(theme, status)
            };
            style.border.radius = 24.0.into();
            style
        })
        .on_press(message.clone());
    let button = focus::action(button, focus_enabled(app).then_some(message));
    if app.collection_overlay.is_some() {
        button
    } else {
        iced::widget::tooltip(
            button,
            text(label).size(st::type_size::CAPTION),
            iced::widget::tooltip::Position::Top,
        )
        .into()
    }
}

fn queue_sidebar(app: &RealApp) -> Element<'_, Message> {
    let total = app.snapshot.order.len();
    let header = row![
        text("Очередь")
            .font(st::FONT_SEMIBOLD)
            .size(st::type_size::EMPHASIS)
            .width(Length::Fill),
        text(format!("{total}"))
            .font(st::FONT_MONO)
            .size(st::type_size::CAPTION)
            .color(st::muted()),
        focused_icon_action(
            app,
            Icon::Expand,
            "Открыть очередь полностью",
            Some(Message::ScreenSelected(Screen::Queue))
        )
    ]
    .spacing(st::space::SM)
    .align_y(Alignment::Center);

    let list_body: Element<'_, Message> = if total == 0 {
        container(
            column![
                icon(Icon::Queue, 24., st::muted()),
                text("Очередь пуста")
                    .font(st::FONT_SEMIBOLD)
                    .size(st::type_size::BODY),
                text("Выберите трек или альбом")
                    .size(st::type_size::CAPTION)
                    .color(st::muted()),
            ]
            .spacing(st::space::SM)
            .align_x(Alignment::Center),
        )
        .center(Length::Fill)
        .into()
    } else {
        let window = visible_window(app.queue_scroll, total);
        let mut rows = column![vertical_space().height(window.start as f32 * 52.0)]
            .spacing(2)
            .width(Length::Fill);
        for display_index in window.clone() {
            let queue_pos = app.snapshot.order[display_index];
            let Some(track) = app.snapshot.queue.get(queue_pos) else {
                continue;
            };
            let current = app.snapshot.current_path.as_deref() == Some(track.path.as_str());
            let item = button(
                row![
                    app.track_covers.view_sized(&track.path, 38.0),
                    column![
                        st::text_unicode(ellipsis(&track.title, 22))
                            .font(if current { st::FONT_SEMIBOLD } else { st::FONT })
                            .size(st::type_size::CAPTION)
                            .color(if current {
                                st::accent()
                            } else {
                                st::foreground()
                            })
                            .wrapping(iced::widget::text::Wrapping::None),
                        st::text_unicode(ellipsis(track.artist.as_deref().unwrap_or("—"), 22))
                            .size(st::type_size::MICRO)
                            .color(st::muted())
                            .wrapping(iced::widget::text::Wrapping::None),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    text(mmss(track.duration_secs.unwrap_or(0.0)))
                        .font(st::FONT_MONO)
                        .size(st::type_size::MICRO)
                        .color(st::muted()),
                ]
                .spacing(st::space::SM)
                .align_y(Alignment::Center),
            )
            .padding([6, 8])
            .width(Length::Fill)
            .style(move |_, status| st::track(current, status))
            .on_press(Message::QueueRowClicked(display_index));
            rows = rows.push(
                row![
                    item,
                    focused_icon_action(
                        app,
                        Icon::Close,
                        "Убрать из очереди",
                        Some(Message::QueueRemove(display_index))
                    )
                ]
                .spacing(2)
                .align_y(Alignment::Center),
            );
        }
        rows = rows.push(vertical_space().height((total - window.end) as f32 * 52.0));
        st::scrollable(rows)
            .id(scrollable::Id::new(QUEUE_LIST))
            .on_scroll(|v| Message::QueueScrolled(v.absolute_offset().y))
            .height(Length::Fill)
            .into()
    };

    container(
        column![header, list_body]
            .spacing(st::space::MD)
            .padding([18, 12])
            .width(280)
            .height(Length::Fill),
    )
    .style(|_| iced::widget::container::Style {
        border: iced::Border {
            color: st::divider(),
            width: 1.0,
            ..Default::default()
        },
        ..st::surface(st::sidebar())
    })
    .into()
}

fn player_bar(app: &RealApp) -> Element<'_, Message> {
    let duration = app.snapshot.display_duration().max(0.1);
    let position = app
        .seek_preview
        .unwrap_or(app.snapshot.position_secs)
        .clamp(0.0, duration);
    let track = app.snapshot.current_track();
    let title = track
        .map(|t| t.title.as_str())
        .unwrap_or("Ничего не играет");
    let art: Element<'_, Message> = if let Some(handle) = app
        .cover
        .as_ref()
        .filter(|_| app.media.track_path.as_deref() == app.snapshot.current_path.as_deref())
    {
        container(
            image(handle.clone())
                .width(52)
                .height(52)
                .content_fit(iced::ContentFit::Cover),
        )
        .width(52)
        .height(52)
        .clip(true)
        .style(|_| iced::widget::container::Style {
            border: iced::Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
    } else {
        container(icon(Icon::Music, 22.0, st::muted()))
            .center(52)
            .style(st::card)
            .into()
    };
    let mut sub_row = row![st::text_unicode(ellipsis(
        track
            .map(|t| t.artist.as_deref().unwrap_or("Без исполнителя"))
            .unwrap_or("Выберите музыку"),
        22
    ))
    .size(st::type_size::CAPTION)
    .wrapping(iced::widget::text::Wrapping::None)
    .color(st::muted())]
    .spacing(st::space::SM)
    .align_y(Alignment::Center);
    if let Some(t) = track {
        sub_row = sub_row.push(format_badge(app, &t.path));
    }
    let info = button(
        row![
            art,
            column![
                st::text_unicode(ellipsis(title, 28))
                    .font(st::FONT_SEMIBOLD)
                    .size(st::type_size::BODY)
                    .wrapping(iced::widget::text::Wrapping::None),
                sub_row
            ]
            .spacing(4)
            .width(Length::Fill)
        ]
        .spacing(st::space::MD)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([4, 6])
    .style(st::quiet)
    .on_press(Message::ScreenSelected(Screen::NowPlaying));
    let info = focus::action(
        info,
        focus_enabled(app).then_some(Message::ScreenSelected(Screen::NowPlaying)),
    );
    let left = row![
        info,
        track
            .map(|track| collections::favorite_button(app, track))
            .unwrap_or_else(|| container(text("")).width(30).into())
    ]
    .spacing(st::space::XS)
    .align_y(Alignment::Center)
    .width(Length::FillPortion(3));

    let play_btn = button(
        container(icon(
            if app.snapshot.is_playing {
                Icon::Pause
            } else {
                Icon::Play
            },
            18.,
            st::on_accent(),
        ))
        .center(38),
    )
    .padding(0)
    .style(st::circle_play)
    .on_press(Message::TogglePlay);

    let repeat_icon = match app.snapshot.repeat {
        RepeatMode::One => Icon::RepeatOne,
        _ => Icon::Repeat,
    };
    let transport = row![
        control(
            app,
            Icon::Shuffle,
            Message::ToggleShuffle,
            app.snapshot.shuffle,
            "Перемешать"
        ),
        control(
            app,
            Icon::Previous,
            Message::Previous,
            false,
            "Предыдущий трек"
        ),
        play_btn,
        control(app, Icon::Next, Message::Next, false, "Следующий трек"),
        control(
            app,
            repeat_icon,
            Message::CycleRepeat,
            app.snapshot.repeat != RepeatMode::Off,
            match app.snapshot.repeat {
                RepeatMode::Off => "Повтор выключен",
                RepeatMode::All => "Повтор очереди",
                RepeatMode::One => "Повтор трека",
            }
        ),
    ]
    .spacing(st::space::SM)
    .align_y(Alignment::Center);

    let progress = row![
        text(mmss(position))
            .font(st::FONT_MONO)
            .size(st::type_size::MICRO)
            .color(st::muted())
            .width(38)
            .align_x(iced::alignment::Horizontal::Right),
        slider(0.0..=duration, position, Message::SeekChanged)
            .step(0.1)
            .on_release(Message::SeekCommit)
            .style(st::progress)
            .width(Length::Fill),
        text(mmss(duration.round()))
            .font(st::FONT_MONO)
            .size(st::type_size::MICRO)
            .color(st::muted())
            .width(38),
    ]
    .spacing(st::space::SM)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let center = column![transport, progress]
        .spacing(6)
        .align_x(Alignment::Center)
        .width(Length::FillPortion(4));

    let vol_icon = if app.snapshot.volume <= 0.001 {
        Icon::VolumeMuted
    } else {
        Icon::Volume
    };
    let right = row![
        control(
            app,
            Icon::Lyrics,
            Message::ScreenSelected(Screen::NowPlaying),
            app.screen == Screen::NowPlaying,
            "Текст песни"
        ),
        control(
            app,
            Icon::Effects,
            Message::ScreenSelected(Screen::Audio),
            app.screen == Screen::Audio,
            "Звук и эквалайзер"
        ),
        icon(vol_icon, 17., st::muted()),
        slider(0.0..=1.0, app.snapshot.volume, Message::VolumeChanged)
            .step(0.01)
            .style(st::progress)
            .width(80),
        control(
            app,
            Icon::Queue,
            Message::AppearanceChanged(super::appearance::Change::QueueOpen(
                !app.appearance.prefs.queue_open
            )),
            app.queue_panel_visible() || app.screen == Screen::Queue,
            "Панель очереди"
        ),
        control(
            app,
            Icon::Expand,
            Message::ScreenSelected(Screen::NowPlaying),
            app.screen == Screen::NowPlaying,
            "Сейчас играет"
        ),
    ]
    .spacing(st::space::XS)
    .align_y(Alignment::Center)
    .width(Length::FillPortion(3));

    container(
        row![
            left,
            center,
            container(right)
                .width(Length::FillPortion(3))
                .align_x(iced::alignment::Horizontal::Right)
        ]
        .spacing(st::space::LG)
        .align_y(Alignment::Center),
    )
    .padding([10, 20])
    .height(88)
    .width(Length::Fill)
    .style(|_| iced::widget::container::Style {
        border: iced::Border {
            color: st::divider(),
            width: 1.0,
            ..Default::default()
        },
        ..st::surface(st::player())
    })
    .into()
}

fn smart(app: &RealApp) -> Element<'_, Message> {
    let mut tabs = column![].spacing(6);
    for chunk in super::smart::Smart::ALL.chunks(3) {
        let mut line = row![].spacing(6);
        for &kind in chunk {
            line = line.push(
                button(text(kind.title()).size(st::type_size::CAPTION))
                    .style(if app.smart == kind {
                        st::primary
                    } else {
                        st::secondary
                    })
                    .padding([8, 6])
                    .on_press(Message::SmartSelected(kind)),
            );
        }
        tabs = tabs.push(line);
    }
    column![
        text("Умные подборки").size(st::type_size::DISPLAY),
        tabs,
        text(app.smart.description())
            .size(st::type_size::CAPTION)
            .color(st::muted()),
        row![
            button("Слушать")
                .style(st::primary)
                .padding([8, 14])
                .on_press_maybe((!app.filtered.is_empty()).then_some(Message::PlayCollection)),
            button("В очередь")
                .style(st::secondary)
                .padding([8, 14])
                .on_press_maybe((!app.filtered.is_empty()).then_some(Message::EnqueueCollection)),
            text(format!("Треков: {}", app.filtered.len())).size(st::type_size::CAPTION)
        ]
        .spacing(st::space::MD)
        .align_y(Alignment::Center),
        library_rows(app)
    ]
    .spacing(st::space::LG)
    .height(Length::Fill)
    .into()
}
