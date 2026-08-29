//! The [`BoxPlot`] widget and its related types (e.g. [`BoxPlotItem`]).

use alloc::vec::Vec;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Style, Styled};
use ratatui_core::symbols;
use ratatui_core::widgets::Widget;

pub use self::item::BoxPlotItem;
use crate::block::{Block, BlockExt};
#[cfg(not(feature = "std"))]
use crate::polyfills::F64Polyfills;

mod item;

/// A chart showing one or more distributions as [boxes and whiskers](BoxPlotItem).
///
/// Here is a possible `BoxPlot` output.
/// ```plain
///     ┬                       ┬
///     │                       │
///   ┌─┴─┐                   ┌─┴─┐
///   │   │         ┬         │   │
///   ├───┤       ┌─┴─┐       ├───┤
///   │   │       ├───┤       │   │
///   └─┬─┘       └─┬─┘       └─┬─┘
///     │           │           │
///     ┴           ┴           ┴
///                 •
///     A           B           C
/// ```
///
/// A `BoxPlot` is composed of a set of [`BoxPlotItem`], each one drawn as a box-and-whisker glyph
/// showing the five-number summary (minimum, first quartile, median, third quartile and maximum)
/// of a distribution, plus any statistical outliers.
///
/// Each item can be built from a pre-computed summary using [`BoxPlotItem::new`], or computed
/// automatically from raw sample data using [`BoxPlotItem::from_samples`].
///
/// Boxes can be styled globally ([`BoxPlot::box_style`], [`BoxPlot::whisker_style`],
/// [`BoxPlot::median_style`], [`BoxPlot::outlier_style`]) or individually ([`BoxPlotItem::style`]
/// is patched over the widget styles).
///
/// # Examples
///
/// ```
/// use ratatui::style::{Style, Stylize};
/// use ratatui::widgets::{Block, BoxPlot, BoxPlotItem};
///
/// BoxPlot::default()
///     .block(Block::bordered().title("BoxPlot"))
///     .box_width(5)
///     .box_gap(3)
///     .box_style(Style::new().cyan())
///     .median_style(Style::new().yellow().bold())
///     .data(BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A"))
///     .data(BoxPlotItem::from_samples(&[1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 100.0]).label("B"));
/// ```
///
/// For simpler usages, you can also create a `BoxPlot` simply by
///
/// ```rust
/// use ratatui::widgets::{BoxPlot, BoxPlotItem};
///
/// BoxPlot::new([BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A")]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct BoxPlot<'a> {
    /// Block to wrap the widget in
    block: Option<Block<'a>>,
    /// The width of each box (whiskers and outliers are centered within this width)
    box_width: u16,
    /// The gap between each box
    box_gap: u16,
    /// Style for the widget
    style: Style,
    /// Style of the box (the rectangle spanning Q1 to Q3)
    box_style: Style,
    /// Style of the median line
    median_style: Style,
    /// Style of the whiskers (and their caps at min/max)
    whisker_style: Style,
    /// Style of the outlier markers
    outlier_style: Style,
    /// Symbol used to mark an outlier
    outlier_symbol: &'a str,
    /// Style of the labels printed under each box
    label_style: Style,
    /// The boxes to render
    data: Vec<BoxPlotItem<'a>>,
    /// Lower bound of the value axis (if not set, computed from the data)
    min: Option<f64>,
    /// Upper bound of the value axis (if not set, computed from the data)
    max: Option<f64>,
}

impl Default for BoxPlot<'_> {
    fn default() -> Self {
        Self {
            block: None,
            box_width: 5,
            box_gap: 2,
            style: Style::default(),
            box_style: Style::default(),
            median_style: Style::default(),
            whisker_style: Style::default(),
            outlier_style: Style::default(),
            outlier_symbol: symbols::DOT,
            label_style: Style::default(),
            data: Vec::new(),
            min: None,
            max: None,
        }
    }
}

impl<'a> BoxPlot<'a> {
    /// Creates a new `BoxPlot` widget with the given boxes.
    ///
    /// The `data` parameter accepts any type that can be converted into a `Vec<BoxPlotItem>`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{BoxPlot, BoxPlotItem};
    ///
    /// BoxPlot::new(vec![
    ///     BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A"),
    ///     BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0).label("B"),
    /// ]);
    /// ```
    pub fn new<T: Into<Vec<BoxPlotItem<'a>>>>(data: T) -> Self {
        Self {
            data: data.into(),
            ..Default::default()
        }
    }

    /// Add a [`BoxPlotItem`] to the `BoxPlot`.
    ///
    /// `data` accepts anything that can be converted into a [`BoxPlotItem`], such as an
    /// already-built item, or a slice of raw samples (via [`BoxPlotItem::from_samples`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui::widgets::{BoxPlot, BoxPlotItem};
    ///
    /// BoxPlot::default()
    ///     .data(BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A"))
    ///     .data(&[1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0][..]);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn data(mut self, data: impl Into<BoxPlotItem<'a>>) -> Self {
        self.data.push(data.into());
        self
    }

    /// Surround the [`BoxPlot`] with a [`Block`].
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set the width of each box.
    ///
    /// The whiskers, median line and outlier markers are all centered within this width. Values
    /// of `3` or greater are recommended so that the box borders and interior are both visible.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn box_width(mut self, box_width: u16) -> Self {
        self.box_width = box_width;
        self
    }

    /// Set the gap between each box.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn box_gap(mut self, box_gap: u16) -> Self {
        self.box_gap = box_gap;
        self
    }

    /// Set the style of the entire widget.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This will apply to everything that isn't styled elsewhere (block, box, whiskers, median,
    /// outliers and labels).
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Set the style of the boxes (the rectangle spanning Q1 to Q3).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn box_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.box_style = style.into();
        self
    }

    /// Set the style of the median line.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn median_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.median_style = style.into();
        self
    }

    /// Set the style of the whiskers (the lines extending from the box to min/max).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn whisker_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.whisker_style = style.into();
        self
    }

    /// Set the style of the outlier markers.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn outlier_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.outlier_style = style.into();
        self
    }

    /// Set the symbol used to mark an outlier.
    ///
    /// Defaults to [`symbols::DOT`] (`•`).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn outlier_symbol(mut self, symbol: &'a str) -> Self {
        self.outlier_symbol = symbol;
        self
    }

    /// Set the style of the labels printed under each box.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn label_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.label_style = style.into();
        self
    }

    /// Set the lower bound of the value axis.
    ///
    /// If not set, it is computed as the smallest value across all boxes (including outliers).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Set the upper bound of the value axis.
    ///
    /// If not set, it is computed as the largest value across all boxes (including outliers).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }
}

impl BoxPlot<'_> {
    /// The number of boxes that fit in `available_width`, given [`Self::box_width`] and
    /// [`Self::box_gap`].
    fn visible_items(&self, available_width: u16) -> usize {
        if self.box_width == 0 {
            return 0;
        }
        let mut used = 0u16;
        let mut count = 0usize;
        for (i, _) in self.data.iter().enumerate() {
            let needed = if i == 0 {
                self.box_width
            } else {
                self.box_gap.saturating_add(self.box_width)
            };
            if used.saturating_add(needed) > available_width {
                break;
            }
            used += needed;
            count += 1;
        }
        count
    }

    /// The `(min, max)` bounds of the value axis, taking [`Self::min`]/[`Self::max`] overrides
    /// into account, falling back to the extent of the data (including outliers).
    fn value_bounds(&self) -> (f64, f64) {
        let (data_min, data_max) = self
            .data
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), item| {
                (min.min(item.lower_bound()), max.max(item.upper_bound()))
            });
        let min = self
            .min
            .unwrap_or_else(|| if data_min.is_finite() { data_min } else { 0.0 });
        let max = self
            .max
            .unwrap_or_else(|| if data_max.is_finite() { data_max } else { 1.0 });
        if (max - min).abs() < f64::EPSILON {
            (min - 0.5, max + 0.5)
        } else {
            (min, max)
        }
    }

    /// Maps a value to a row offset from the top of an area of the given `height`, where `min`
    /// maps to the bottom row and `max` maps to the top row.
    fn value_to_row(value: f64, min: f64, max: f64, height: u16) -> u16 {
        if height <= 1 {
            return 0;
        }
        let range = max - min;
        let clamped = value.clamp(min, max);
        let frac = if range > 0.0 {
            (clamped - min) / range
        } else {
            0.0
        };
        let from_bottom = frac * f64::from(height - 1);
        (f64::from(height - 1) - from_bottom).round() as u16
    }

    /// height (number of rows) reserved to print the labels. `0` if no item has a label, `1`
    /// otherwise (labels for every box are printed on a single row).
    fn label_height(&self) -> u16 {
        u16::from(self.data.iter().any(|item| item.label.is_some()))
    }

    fn render_boxplot(&self, area: Rect, buf: &mut Buffer) {
        let label_height = self.label_height();
        let plot_area = Rect {
            height: area.height.saturating_sub(label_height),
            ..area
        };
        if plot_area.height == 0 {
            return;
        }

        let (min, max) = self.value_bounds();
        let n = self.visible_items(area.width);
        let label_y = area.bottom().saturating_sub(1);

        let mut x = area.left();
        for item in self.data.iter().take(n) {
            self.render_item(buf, x, plot_area, min, max, item);
            if label_height > 0 {
                self.render_label(buf, x, label_y, item);
            }
            x += self.box_width + self.box_gap;
        }
    }

    fn render_item(
        &self,
        buf: &mut Buffer,
        x: u16,
        area: Rect,
        min: f64,
        max: f64,
        item: &BoxPlotItem,
    ) {
        let width = self.box_width;
        if width == 0 {
            return;
        }
        let height = area.height;
        let row = |value: f64| area.top() + Self::value_to_row(value, min, max, height);

        let top_row = row(item.max);
        let q3_row = row(item.q3);
        let median_row = row(item.median);
        let q1_row = row(item.q1);
        let bottom_row = row(item.min);

        let whisker_style = self.style.patch(self.whisker_style).patch(item.style);
        let box_style = self.style.patch(self.box_style).patch(item.style);
        let median_style = self.style.patch(self.median_style).patch(item.style);
        let outlier_style = self.style.patch(self.outlier_style).patch(item.style);

        let left = x;
        let right = x + width.saturating_sub(1);
        let center = x + width / 2;
        let symbols::line::Set {
            vertical,
            horizontal,
            top_left,
            top_right,
            bottom_left,
            bottom_right,
            vertical_left,
            vertical_right,
            horizontal_down,
            horizontal_up,
            ..
        } = symbols::line::NORMAL;

        // upper whisker: a vertical line between the max cap and the top of the box, capped with
        // a single T-junction character at the true max value.
        for y in (top_row.saturating_add(1))..q3_row {
            buf[(center, y)]
                .set_symbol(vertical)
                .set_style(whisker_style);
        }
        buf[(center, top_row)]
            .set_symbol(horizontal_down)
            .set_style(whisker_style);

        // lower whisker: a vertical line between the bottom of the box and the min cap.
        for y in (q1_row.saturating_add(1))..bottom_row {
            buf[(center, y)]
                .set_symbol(vertical)
                .set_style(whisker_style);
        }
        buf[(center, bottom_row)]
            .set_symbol(horizontal_up)
            .set_style(whisker_style);

        // the box itself, from Q3 (top) to Q1 (bottom)
        for y in q3_row..=q1_row {
            for cx in left..=right {
                let symbol = if cx == left || cx == right {
                    vertical
                } else {
                    " "
                };
                buf[(cx, y)].set_symbol(symbol).set_style(box_style);
            }
        }
        // top edge, with a junction where the upper whisker connects
        for cx in left..=right {
            let symbol = if cx == left {
                top_left
            } else if cx == right {
                top_right
            } else if cx == center {
                horizontal_up
            } else {
                horizontal
            };
            buf[(cx, q3_row)].set_symbol(symbol).set_style(box_style);
        }
        // bottom edge, with a junction where the lower whisker connects
        for cx in left..=right {
            let symbol = if cx == left {
                bottom_left
            } else if cx == right {
                bottom_right
            } else if cx == center {
                horizontal_down
            } else {
                horizontal
            };
            buf[(cx, q1_row)].set_symbol(symbol).set_style(box_style);
        }

        // the median line, drawn last so that it takes precedence over the box in degenerate
        // cases (e.g. the median coinciding with a quartile)
        for cx in left..=right {
            let symbol = if cx == left {
                vertical_right
            } else if cx == right {
                vertical_left
            } else {
                horizontal
            };
            buf[(cx, median_row)]
                .set_symbol(symbol)
                .set_style(median_style);
        }

        // outliers
        for &value in &item.outliers {
            let y = row(value);
            buf[(center, y)]
                .set_symbol(self.outlier_symbol)
                .set_style(outlier_style);
        }
    }

    fn render_label(&self, buf: &mut Buffer, x: u16, y: u16, item: &BoxPlotItem) {
        let Some(label) = &item.label else {
            return;
        };
        let width = (label.width() as u16).min(self.box_width);
        let area = Rect {
            x: x + (self.box_width.saturating_sub(width)) / 2,
            y,
            width,
            height: 1,
        };
        buf.set_style(area, self.label_style);
        label.render(area, buf);
    }
}

impl Widget for BoxPlot<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &BoxPlot<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.set_style(area, self.style);

        self.block.as_ref().render(area, buf);
        let inner = self.block.inner_if_some(area);

        if inner.is_empty() || self.data.is_empty() || self.box_width == 0 {
            return;
        }

        self.render_boxplot(inner, buf);
    }
}

impl Styled for BoxPlot<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "test values are exact, deterministic literals")]
mod tests {
    use ratatui_core::style::{Color, Stylize};

    use super::*;
    use crate::borders::BorderType;

    #[test]
    fn default() {
        let box_plot = BoxPlot::default();
        assert_eq!(box_plot.box_width, 5);
        assert_eq!(box_plot.box_gap, 2);
        assert!(box_plot.data.is_empty());
        assert_eq!(box_plot.outlier_symbol, symbols::DOT);
    }

    #[test]
    fn new() {
        let box_plot = BoxPlot::new([BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0)]);
        assert_eq!(box_plot.data.len(), 1);
    }

    #[test]
    fn stylized() {
        let box_plot = BoxPlot::default().red();
        assert_eq!(box_plot.style, Style::new().fg(Color::Red));
    }

    #[test]
    fn does_not_panic_on_empty_area() {
        let box_plot = BoxPlot::new([BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0)]).box_width(5);
        let mut buf = Buffer::empty(Rect::ZERO);
        box_plot.render(Rect::ZERO, &mut buf);
    }

    #[test]
    fn renders_a_single_box() {
        let box_plot =
            BoxPlot::new([BoxPlotItem::new(0.0, 2.0, 4.0, 6.0, 8.0).label("A")]).box_width(5);
        let mut buf = Buffer::empty(Rect::new(0, 0, 5, 10));
        box_plot.render(Rect::new(0, 0, 5, 10), &mut buf);
        assert_eq!(
            buf,
            Buffer::with_lines([
                "  ┬  ",
                "  │  ",
                "┌─┴─┐",
                "│   │",
                "├───┤",
                "│   │",
                "└─┬─┘",
                "  │  ",
                "  ┴  ",
                "  A  ",
            ])
        );
    }

    #[test]
    fn renders_multiple_boxes() {
        let box_plot = BoxPlot::new([
            BoxPlotItem::new(0.0, 2.0, 4.0, 6.0, 8.0).label("A"),
            BoxPlotItem::new(0.0, 2.0, 4.0, 6.0, 8.0).label("B"),
        ])
        .box_width(3)
        .box_gap(1);
        let mut buf = Buffer::empty(Rect::new(0, 0, 7, 10));
        box_plot.render(Rect::new(0, 0, 7, 10), &mut buf);
        assert_eq!(
            buf,
            Buffer::with_lines([
                " ┬   ┬ ",
                " │   │ ",
                "┌┴┐ ┌┴┐",
                "│ │ │ │",
                "├─┤ ├─┤",
                "│ │ │ │",
                "└┬┘ └┬┘",
                " │   │ ",
                " ┴   ┴ ",
                " A   B ",
            ])
        );
    }

    #[test]
    fn renders_outliers() {
        let box_plot = BoxPlot::new([
            BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0).outliers(alloc::vec![0.0, 8.0])
        ])
        .box_width(3)
        .min(0.0)
        .max(8.0);
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 9));
        box_plot.render(Rect::new(0, 0, 3, 9), &mut buf);
        assert_eq!(
            buf,
            Buffer::with_lines([
                " • ", // outlier at 8.0
                "   ",
                " ┬ ",
                "┌┴┐",
                "├─┤",
                "└┬┘",
                " ┴ ",
                "   ",
                " • ", // outlier at 0.0
            ])
        );
    }

    #[test]
    fn box_width_zero_is_a_noop() {
        let box_plot = BoxPlot::new([BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0)]).box_width(0);
        let area = Rect::new(0, 0, 10, 10);
        let mut buf = Buffer::empty(area);
        let expected = buf.clone();
        box_plot.render(area, &mut buf);
        assert_eq!(buf, expected);
    }

    #[test]
    fn empty_data_is_a_noop() {
        let box_plot = BoxPlot::<'static>::default().box_width(5);
        let area = Rect::new(0, 0, 10, 10);
        let mut buf = Buffer::empty(area);
        let expected = buf.clone();
        box_plot.render(area, &mut buf);
        assert_eq!(buf, expected);
    }

    #[test]
    fn renders_within_a_block() {
        let box_plot = BoxPlot::new([BoxPlotItem::new(0.0, 1.0, 2.0, 3.0, 4.0)])
            .box_width(3)
            .block(Block::bordered().border_type(BorderType::Plain));
        let mut buf = Buffer::empty(Rect::new(0, 0, 5, 7));
        box_plot.render(Rect::new(0, 0, 5, 7), &mut buf);
        assert_eq!(
            buf,
            Buffer::with_lines([
                "┌───┐",
                "│ ┬ │",
                "│┌┴┐│",
                "│├─┤│",
                "│└┬┘│",
                "│ ┴ │",
                "└───┘",
            ])
        );
    }

    #[test]
    fn min_max_override() {
        let box_plot = BoxPlot::new([BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0)])
            .box_width(3)
            .min(0.0)
            .max(8.0);
        assert_eq!(box_plot.value_bounds(), (0.0, 8.0));
    }

    #[test]
    fn value_bounds_defaults_to_data_extent() {
        let box_plot = BoxPlot::new([
            BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0),
            BoxPlotItem::new(-1.0, 0.0, 1.0, 2.0, 3.0),
        ]);
        assert_eq!(box_plot.value_bounds(), (-1.0, 6.0));
    }

    #[test]
    fn style_precedence() {
        let box_plot = BoxPlot::default()
            .box_style(Style::new().red())
            .box_style(Style::new().blue());
        assert_eq!(box_plot.box_style, Style::new().blue());
    }
}
