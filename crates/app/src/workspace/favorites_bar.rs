// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The row above the tab strip. A bar drag only changes bookmark
//! order. File drags use the same policy and shell operations as list rows.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, MouseButton, MouseDownEvent, Pixels,
    ScrollHandle, SharedString, Window, div, prelude::*, px,
};
use rust_i18n::t;

use super::{Workspace, tooltip};
use crate::a11y::A11yExt as _;
use crate::assets::{Icon, tinted};
use crate::components::MenuRow;
use crate::explorer::drop_policy::{Role, Target};
use crate::explorer::{Added, DropPlace, TakesDrops as _, runs_dropped_files};
use crate::settings::SettingsStore;
use crate::theme;

#[derive(Clone)]
struct BarDrag {
    path: PathBuf,
    label: SharedString,
    icon: Icon,
    image: Option<Arc<gpui::RenderImage>>,
}

fn bar_image(image: Arc<gpui::RenderImage>) -> gpui::Img {
    gpui::img(image)
        .size(theme::icon())
        .flex_none()
        .object_fit(gpui::ObjectFit::Contain)
}

fn bar_icon(
    ix: usize,
    path: &Path,
    icon: Icon,
    image: Option<&Arc<gpui::RenderImage>>,
    file: bool,
    here: bool,
) -> AnyElement {
    if let Some(image) = image {
        bar_image(Arc::clone(image))
            .debug_selector(move || format!("bar-file-icon-{ix}"))
            .into_any_element()
    } else if file {
        crate::explorer::path_icon(path, theme::icon())
    } else {
        tinted(
            icon,
            theme::icon(),
            if here {
                theme::signal()
            } else {
                theme::text_muted()
            },
        )
    }
}

impl Render for BarDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(theme::s_6())
            .px(theme::s_8())
            .h(theme::h_row_side())
            .rounded(theme::r_8())
            .bg(theme::paper())
            .shadow(theme::elev_tooltip())
            .text_color(theme::text())
            .text_size(theme::fs_13())
            .child(match &self.image {
                Some(image) => bar_image(Arc::clone(image)).into_any_element(),
                None => tinted(self.icon, theme::icon(), theme::signal()),
            })
            .child(self.label.clone())
    }
}

fn after(scroll: &ScrollHandle, ix: usize, window: &Window) -> bool {
    scroll
        .bounds_for_item(ix)
        .is_some_and(|b| window.mouse_position().x > b.center().x + scroll.offset().x)
}

impl Workspace {
    pub(super) fn bar_enabled(cx: &App) -> bool {
        SettingsStore::try_global(cx).is_some_and(|s| s.read(cx).settings.favorites_bar)
    }

    pub(super) fn bar_height(cx: &App) -> Pixels {
        if Self::bar_enabled(cx) {
            theme::h_row_side() + theme::s_4()
        } else {
            px(0.)
        }
    }

    fn add_bar_items(&self, items: Vec<(PathBuf, bool)>, cx: &mut Context<Self>) {
        if items.is_empty() {
            return;
        }
        let places = Arc::clone(&self.active_view().read(cx).places);
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |s| {
                    s.append_to_bar(items, &places);
                    self.bar_scroll
                        .scroll_to_item(s.bar_paths(&places).len().saturating_sub(1));
                },
                cx,
            );
        });
        cx.notify();
    }

    fn bar_drop(&self, added: Added, cx: &mut Context<Self>) {
        match added {
            Added::Bar(items) => self.add_bar_items(items, cx),
            Added::BarPaths(paths) => {
                // External paths can be on slow shares. Never stat them on the UI thread.
                let fs = Arc::clone(&self.services.fs);
                let (tx, rx) = flume::bounded(1);
                crate::explorer::spawn_thread("bar-metadata", move || {
                    let items = paths
                        .into_iter()
                        .filter_map(|path| {
                            let folder =
                                path.parent().is_none() || fs.stat(&path).ok()?.is_dir_like();
                            Some((path, folder))
                        })
                        .collect::<Vec<_>>();
                    let _ = tx.send(items);
                });
                cx.spawn(async move |ws, cx| {
                    if let Ok(items) = rx.recv_async().await {
                        let _ = ws.update(cx, |ws, cx| ws.add_bar_items(items, cx));
                    }
                })
                .detach();
            }
            Added::Favorites { .. }
            | Added::Shelf(_)
            | Added::Tagged(_)
            | Added::Icon(_)
            | Added::Beside(_) => {}
        }
    }

    fn reorder_bar(&self, drag: &BarDrag, at: usize, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let places = Arc::clone(&self.active_view().read(cx).places);
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(|s| s.move_on_bar(&drag.path, at, &places), cx);
        });
        cx.notify();
    }

    fn bar_item(
        &self,
        ix: usize,
        (path, label, icon): (PathBuf, String, Icon),
        image: Option<Arc<gpui::RenderImage>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let store = SettingsStore::global(cx);
        let file = store.read(cx).settings.is_favorite_file(&path);
        let program = file && runs_dropped_files(&path.to_string_lossy());
        let icon = if file { Icon::PageLine } else { icon };
        let here = !file
            && !self.active_shows_page()
            && self.active_view().read(cx).display_path() == Some(&path);
        let item = div()
            .id(SharedString::from(format!("bar:{}", path.display())))
            .debug_selector(move || format!("bar-item-{ix}"))
            .a11y_lazy(gpui::Role::Button, || label.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_6())
            .h(theme::h_row_side())
            .px(theme::s_8())
            .rounded(theme::r_8())
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .when(here, |d| d.bg(theme::signal_wash()))
            .child(bar_icon(ix, &path, icon, image.as_ref(), file, here));
        if let Some(input) = self.sidebar.read(cx).favorite_rename_box(&path) {
            self.bar_scroll.scroll_to_item(ix);
            return item
                .w(theme::scaled_px(180.))
                .child(crate::place_names::rename_box(input))
                .into_any_element();
        }

        let tab = Self::tab_target(&cx.entity().downgrade());
        let place = if !file {
            DropPlace::folder(path.as_path(), Role::BarFolder, tab)
        } else if program {
            DropPlace::program(path.as_path(), tab)
        } else if let Some(zip) = crate::explorer::enter::into_zip(&path) {
            DropPlace::folder(zip.as_path(), Role::FavoriteZip, tab)
        } else {
            DropPlace::new(Target::Nothing, tab)
        };
        let open = path.clone();
        let middle = path.clone();
        let drag = BarDrag {
            path: path.clone(),
            label: label.clone().into(),
            icon,
            image,
        };
        let scroll = self.bar_scroll.clone();
        item.cursor_pointer()
            .hover(|s| s.bg(theme::wash_strong()))
            .child(div().max_w(theme::scaled_px(145.)).truncate().child(label))
            .tooltip(tooltip(path.display().to_string()))
            .children(place.spring_bar(cx))
            .drop_target(place)
            .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
            .drag_over::<BarDrag>(move |s, _, window, _| {
                let s = s.bg(theme::signal_wash()).border_color(theme::signal());
                if after(&scroll, ix, window) {
                    s.border_r_2()
                } else {
                    s.border_l_2()
                }
            })
            .on_drop(cx.listener(move |ws, drag: &BarDrag, window, cx| {
                let at = ix + usize::from(after(&ws.bar_scroll, ix, window));
                ws.reorder_bar(drag, at, cx);
            }))
            .on_click(cx.listener(move |ws, e: &ClickEvent, window, cx| {
                if e.click_count() <= 1 {
                    ws.open_clicked(open.clone(), e.modifiers(), window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |ws, e: &MouseDownEvent, window, cx| {
                    ws.open_middle_clicked(middle.clone(), e.modifiers, window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |ws, e: &MouseDownEvent, window, cx| {
                    let menu = ws.favorite_menu(&path, cx);
                    ws.open_folder_menu(e.position, menu, false, window, cx);
                }),
            )
            .into_any_element()
    }

    fn bar_items(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let entries = self.named_bar_items(cx);
        // A bookmark may point outside the current listing. Request its own icon by path
        // at the display's physical size, keeping the theme glyph until the loader answers.
        let media = self.active_view().read(cx).media.clone();
        let owner = cx.entity_id();
        let px = crate::media::icon_source_px(f32::from(theme::icon()), window.scale_factor());
        let images = media.update(cx, |m, cx| {
            let store = SettingsStore::global(cx);
            let settings = &store.read(cx).settings;
            let keys: Vec<_> = entries
                .iter()
                .map(|(path, ..)| {
                    crate::media::MediaKey::favorite_file_icon(path, px)
                        .filter(|_| settings.is_favorite_file(path) && m.media_allowed(path))
                })
                .collect();
            let mut wanted: Vec<_> = keys.iter().flatten().cloned().collect();
            if let Some(menu) = &self.bar_menu {
                wanted.extend(menu.visible_rows().filter_map(|(_, row)| {
                    row.icon_key(px).filter(|_| m.media_allowed(&row.path))
                }));
            }
            m.want(owner, wanted, cx);
            keys.into_iter()
                .map(|key| key.and_then(|k| m.get(&k)))
                .collect::<Vec<_>>()
        });
        entries
            .into_iter()
            .zip(images)
            .enumerate()
            .map(|(ix, (item, image))| self.bar_item(ix, item, image, cx))
            .collect::<Vec<_>>()
    }

    pub(super) fn render_favorites_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ws = cx.entity().downgrade();
        let gap = DropPlace::new(Target::FavoritesBar, Self::tab_target(&ws)).on_add(
            move |added, _, cx| {
                let _ = ws.update(cx, |ws, cx| ws.bar_drop(added, cx));
            },
        );
        let items = self.bar_items(window, cx);
        let count = items.len();
        let current = self
            .active_view()
            .read(cx)
            .current_path()
            .map(Path::to_path_buf);
        let can_add = !self.active_shows_page()
            && current.as_ref().is_some_and(|p| {
                !SettingsStore::global(cx)
                    .read(cx)
                    .settings
                    .is_pinned(p, &self.active_view().read(cx).places)
            });
        div()
            .id("favorites-bar")
            .debug_selector(|| "favorites-bar".to_owned())
            .a11y(gpui::Role::Toolbar, t!("sidebar.favorites_bar"))
            .flex()
            .flex_none()
            .items_center()
            .h(Self::bar_height(cx))
            .min_w_0()
            .child(
                div()
                    .id("bar-add")
                    .debug_selector(|| "bar-add".to_owned())
                    .when(can_add, |d| {
                        d.a11y(gpui::Role::Button, t!("sidebar.add_favorite"))
                    })
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .h(theme::h_row_side())
                    .px(theme::s_8())
                    .gap(theme::s_4())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(t!("sidebar.favorites_bar").into_owned())
                    .rounded(theme::r_8())
                    .child(tinted(
                        if can_add { Icon::Plus } else { Icon::Pin },
                        theme::icon(),
                        theme::text_muted(),
                    ))
                    .when(can_add, |d| {
                        d.cursor_pointer()
                            .hover(|s| s.bg(theme::wash_strong()))
                            .tooltip(tooltip(t!("sidebar.add_favorite").into_owned()))
                            .on_click(cx.listener(move |ws, _: &ClickEvent, _, cx| {
                                if let Some(path) = &current {
                                    ws.add_bar_items(vec![(path.clone(), true)], cx);
                                }
                            }))
                    })
                    .when(!can_add, |d| {
                        d.tooltip(tooltip(t!("sidebar.favorites_bar").into_owned()))
                    }),
            )
            .child(
                div()
                    .id("bar-items")
                    .flex()
                    .min_w_0()
                    .items_center()
                    .overflow_x_scroll()
                    .track_scroll(&self.bar_scroll)
                    .children(items),
            )
            .children(crate::explorer::edge_scroller(
                self.bar_scroll.clone(),
                crate::explorer::ScrollAxis::Horizontal,
                cx,
            ))
            .child(
                div()
                    .id("bar-gap")
                    .debug_selector(|| "bar-gap".to_owned())
                    .flex()
                    .flex_1()
                    .min_w(theme::s_32())
                    .h_full()
                    .items_center()
                    .rounded(theme::r_8())
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .drop_target(gap)
                    .drag_over::<BarDrag>(|s, _, _, _| s.bg(theme::signal_wash()))
                    .on_drop(cx.listener(move |ws, drag: &BarDrag, _, cx| {
                        ws.reorder_bar(drag, count, cx);
                    })),
            )
            .into_any_element()
    }
}

// A separate window cannot receive mouse events while the dragging window holds capture.
// Keep the menu on this window's drop surface, touching its bookmark.
pub(super) struct BarMenu {
    folder: PathBuf,
    anchor: Bounds<Pixels>,
    panel: Bounds<Pixels>,
    scroll: ScrollHandle,
    rows: Option<std::io::Result<Vec<BarRow>>>,
    // Dropping the menu cancels the receiver, including on a switch between bookmarks.
    _load: gpui::Task<()>,
}

struct BarRow {
    path: PathBuf,
    name: SharedString,
    folder: bool,
}

impl BarRow {
    fn list(fs: &dyn arke_core::Fs, dir: &Path, hidden: bool) -> std::io::Result<Vec<Self>> {
        let mut items: Vec<_> = fs
            .read_dir(dir)?
            .filter_map(Result::ok)
            .filter(|e| !e.concealed(hidden) && (e.is_dir_like() || runs_dropped_files(&e.name)))
            .collect();
        items.sort_by(|a, b| {
            a.is_dir_like()
                .cmp(&b.is_dir_like())
                .then_with(|| arke_core::sort::natural_cmp(&a.sort_key, &b.sort_key))
        });
        Ok(items
            .into_iter()
            .map(|entry| Self {
                path: dir.join(&*entry.name),
                name: entry.name.to_string().into(),
                folder: entry.is_dir_like(),
            })
            .collect())
    }

    fn icon_key(&self, pixels: u32) -> Option<crate::media::MediaKey> {
        if self.folder {
            return None;
        }
        crate::media::MediaKey::favorite_file_icon(&self.path, pixels)
    }
}

impl BarMenu {
    fn rows(&self) -> &[BarRow] {
        self.rows
            .as_ref()
            .and_then(|r| r.as_deref().ok())
            .unwrap_or_default()
    }

    fn layout(&mut self, window: &Window) {
        let view = window.viewport_size();
        let width = theme::scaled_px(300.).min(view.width);
        let height = theme::h_ctl_md() * self.rows().len().clamp(1, 12) as f32 + theme::s_4() * 2.;
        let x = self.anchor.left().clamp(px(0.), view.width - width);
        let y = self.anchor.bottom();
        self.panel = Bounds::new(
            gpui::point(x, y),
            gpui::size(width, height.min((view.height - y).max(px(0.)))),
        );
    }

    // A diagonal move from a narrow bookmark to a wide row can briefly cross the
    // neighboring bookmark. Keep the menu open on that path without taking its drops.
    fn keeps_open(&self, pos: gpui::Point<Pixels>) -> bool {
        if self.anchor.contains(&pos) || self.panel.contains(&pos) {
            return true;
        }
        let mid = self.anchor.center().y;
        if pos.y <= mid || pos.y >= self.panel.top() {
            return false;
        }
        let t = (pos.y - mid) / (self.panel.top() - mid);
        let left = self.anchor.left() + (self.panel.left() - self.anchor.left()) * t;
        let right = self.anchor.right() + (self.panel.right() - self.anchor.right()) * t;
        pos.x >= left && pos.x < right
    }

    // Only build drop targets and request program icons for the visible slice.
    fn visible_rows(&self) -> impl Iterator<Item = (usize, &BarRow)> {
        let height = theme::h_ctl_md();
        let start = (-self.scroll.offset().y / height).floor() as usize;
        let count = (self.panel.size.height / height).ceil() as usize + 1;
        self.rows().iter().enumerate().skip(start).take(count)
    }

    fn content(
        &self,
        ws: &Workspace,
        window: &Window,
        cx: &Context<Workspace>,
    ) -> gpui::Stateful<gpui::Div> {
        let mut list = div()
            .id("bar-menu-list")
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        let note = match &self.rows {
            None => Some(t!("info.loading")),
            Some(Err(_)) => Some(t!("filter.contents_unavailable")),
            Some(Ok(rows)) if rows.is_empty() => Some(t!("menu.submenu_empty")),
            Some(Ok(_)) => None,
        };
        if let Some(note) = note {
            return list.child(
                MenuRow::new("bar-menu-note", note.into_owned())
                    .disabled(true)
                    .into_div(),
            );
        }
        let pixels = crate::media::icon_source_px(f32::from(theme::icon()), window.scale_factor());
        let media = ws.active_view().read(cx).media.read(cx);
        let tab = Workspace::tab_target(&cx.entity().downgrade());
        let mut end = 0;
        let spacer = |rows: usize| div().flex_none().h(theme::h_ctl_md() * rows as f32);
        for (ix, row) in self.visible_rows() {
            if end == 0 {
                list = list.child(spacer(ix));
            }
            end = ix + 1;
            let item = MenuRow::new(("bar-menu-row", ix), row.name.clone())
                .selector(format!("bar-menu-row-{ix}"));
            let (item, place) = if row.folder {
                (
                    item.icon(crate::assets::folder_glyph(&row.path)),
                    DropPlace::folder(row.path.as_path(), Role::Levels, tab.clone()),
                )
            } else {
                let icon = row
                    .icon_key(pixels)
                    .and_then(|k| media.get(&k))
                    .map_or_else(
                        || crate::explorer::path_icon(&row.path, theme::icon()),
                        |image| bar_image(image).into_any_element(),
                    );
                (
                    item.icon_element(icon),
                    DropPlace::program(row.path.as_path(), tab.clone()),
                )
            };
            list = list.child(item.into_div().drop_target(place.in_bar_menu()));
        }
        list.child(spacer(self.rows().len() - end))
    }
}

impl Workspace {
    pub(crate) fn open_bar_menu(
        &mut self,
        path: &Path,
        anchor: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self
            .bar_menu
            .as_ref()
            .is_some_and(|menu| menu.folder == path)
        {
            return;
        }
        let fs = Arc::clone(&self.services.fs);
        let hidden = SettingsStore::global(cx).read(cx).settings.show_hidden;
        let dir = path.to_path_buf();
        let (tx, rx) = flume::bounded(1);
        crate::explorer::spawn_thread("bar-folder", move || {
            let _ = tx.send(BarRow::list(&*fs, &dir, hidden));
        });
        let load = cx.spawn(async move |ws, cx| {
            if let Ok(rows) = rx.recv_async().await {
                let _ = ws.update(cx, |ws, cx| {
                    if let Some(menu) = &mut ws.bar_menu {
                        menu.rows = Some(rows);
                        cx.notify();
                    }
                });
            }
        });
        self.bar_menu = Some(BarMenu {
            folder: path.to_path_buf(),
            anchor,
            panel: Bounds::default(),
            scroll: ScrollHandle::new(),
            rows: None,
            _load: load,
        });
        cx.notify();
    }

    pub(crate) fn bar_menu_contains(&self, pos: gpui::Point<Pixels>) -> bool {
        self.bar_menu
            .as_ref()
            .is_some_and(|menu| menu.panel.contains(&pos))
    }

    pub(super) fn render_bar_menu(
        &mut self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let menu = self.bar_menu.as_mut()?;
        menu.layout(window);
        let pos = window.mouse_position();
        if !cx.has_active_drag() || !Self::bar_enabled(cx) || !menu.keeps_open(pos) {
            self.bar_menu = None;
            return None;
        }
        let menu = self.bar_menu.as_ref()?;
        let panel = div()
            .id("bar-menu")
            .debug_selector(|| "bar-menu".to_owned())
            .role(gpui::Role::Menu)
            .occlude()
            .flex()
            .flex_col()
            .w(menu.panel.size.width)
            .h(menu.panel.size.height)
            .py(theme::s_4())
            .rounded(theme::r_12())
            .bg(theme::overlay())
            .shadow(theme::elev_menu())
            .child(menu.content(self, window, cx))
            .children(crate::explorer::edge_scroller(
                menu.scroll.clone(),
                crate::explorer::ScrollAxis::Vertical,
                cx,
            ));
        Some(
            gpui::deferred(gpui::anchored().position(menu.panel.origin).child(panel))
                .with_priority(2)
                .into_any_element(),
        )
    }
}
