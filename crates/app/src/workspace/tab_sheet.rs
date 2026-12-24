// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The selected tab is a single open contour. Draw it over the paper's shadow,
//! before the label and buttons. Swapping axes puts the same tab on the left.
use gpui::{Bounds, PathBuilder, Pixels, SharedString, Styled, canvas, div, point, prelude::*, px};

use crate::theme;

/// Leave enough space for the two outward curves between neighbouring tabs.
pub(super) fn spacing() -> Pixels {
    theme::r_8()
}

/// Width reserved for the sidebar scrollbar.
pub(super) fn gutter() -> Pixels {
    theme::s_8()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Edge {
    Top,
    Side,
    Detached,
}

impl Edge {
    pub(super) fn inset(self) -> Pixels {
        if self == Self::Top {
            theme::s_8()
        } else {
            px(0.)
        }
    }

    /// Only the paint reaches through the scrollbar gutter. The tab's hit target
    /// and drag bounds end before it.
    fn surface(self) -> gpui::Div {
        let right = if self == Self::Side {
            -gutter()
        } else {
            px(0.)
        };
        div().absolute().inset_0().top(self.inset()).right(right)
    }

    /// The paper already draws its edge. Leave that side open and square so the
    /// tab's fill reaches the paper without a second stroke along the seam.
    pub(super) fn inactive(self, group: SharedString) -> gpui::Div {
        let mut card = self.surface().rounded(theme::r_8()).border_1();
        let style = card.style();
        match self {
            Self::Top => {
                style.border_widths.bottom = None;
                style.corner_radii.bottom_left = None;
                style.corner_radii.bottom_right = None;
            }
            Self::Side => {
                style.border_widths.right = None;
                style.corner_radii.top_right = None;
                style.corner_radii.bottom_right = None;
            }
            Self::Detached => {}
        }
        card.border_color(theme::line_strong())
            .bg(if theme::is_dark() {
                theme::scrim()
            } else {
                theme::wash()
            })
            .group_hover(group, |s| s.bg(theme::wash_strong()))
    }

    pub(super) fn face(self) -> gpui::Div {
        let side = self == Self::Side;
        self.surface().child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    let mut fill = PathBuilder::fill();
                    contour(&mut fill, bounds, side);
                    fill.close();
                    if let Ok(path) = fill.build() {
                        window.paint_path(path, theme::paper());
                    }
                    let mut outline = PathBuilder::stroke(px(1.));
                    contour(&mut outline, bounds, side);
                    if let Ok(path) = outline.build() {
                        window.paint_path(path, theme::line_strong());
                    }
                },
            )
            .size_full(),
        )
    }
}

fn contour(path: &mut PathBuilder, bounds: Bounds<Pixels>, side: bool) {
    let (width, depth) = if side {
        (bounds.size.height, bounds.size.width)
    } else {
        (bounds.size.width, bounds.size.height)
    };
    let at = |x, y| bounds.origin + if side { point(y, x) } else { point(x, y) };
    let left = px(0.5);
    let right = width - left;
    let top = left;
    let r = theme::r_8().min((right - left) / 2.);
    // Quarter circles with horizontal tangents at the paper and vertical tangents
    // on the sides. Leave the base open so there's no stroke across the page.
    let k = r * 0.552_284_8;
    path.move_to(at(left - r, depth));
    path.cubic_bezier_to(
        at(left, depth - r),
        at(left - r + k, depth),
        at(left, depth - r + k),
    );
    path.line_to(at(left, top + r));
    path.cubic_bezier_to(
        at(left + r, top),
        at(left, top + r - k),
        at(left + r - k, top),
    );
    path.line_to(at(right - r, top));
    path.cubic_bezier_to(
        at(right, top + r),
        at(right - r + k, top),
        at(right, top + r - k),
    );
    path.line_to(at(right, depth - r));
    path.cubic_bezier_to(
        at(right + r, depth),
        at(right, depth - r + k),
        at(right + r - k, depth),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_tabs_omit_only_the_edge_against_the_paper() {
        for (edge, right, bottom) in [
            (Edge::Top, true, false),
            (Edge::Side, false, true),
            (Edge::Detached, true, true),
        ] {
            let mut card = edge.inactive("tab".into());
            let border = &card.style().border_widths;
            assert!(border.top.is_some() && border.left.is_some());
            assert_eq!(border.right.is_some(), right);
            assert_eq!(border.bottom.is_some(), bottom);
        }
    }

    #[test]
    fn inactive_tabs_have_square_corners_towards_the_page() {
        let mut top = Edge::Top.inactive("top".into());
        let corners = &top.style().corner_radii;
        assert!(corners.top_left.is_some() && corners.top_right.is_some());
        assert!(corners.bottom_left.is_none() && corners.bottom_right.is_none());

        let mut side = Edge::Side.inactive("side".into());
        let corners = &side.style().corner_radii;
        assert!(corners.top_left.is_some() && corners.bottom_left.is_some());
        assert!(corners.top_right.is_none() && corners.bottom_right.is_none());
    }
}
