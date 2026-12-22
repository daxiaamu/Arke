//! The row above the tab strip. A bar drag only changes bookmark
//! order. File drags use the same policy and shell operations as list rows.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Context, MouseButton, MouseDownEvent, Pixels, ScrollHandle,
    SharedString, Window, div, prelude::*, px,
};
use rust_i18n::t;

use super::{Workspace, tooltip};
use crate::a11y::A11yExt as _;
use crate::assets::{Icon, tinted};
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
            Added::Favorites { .. } | Added::Shelf(_) => {}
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
            DropPlace::folder(path.as_path(), Role::Favorite, tab)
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
            m.want(owner, keys.iter().flatten().cloned().collect(), cx);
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
