use alloc::vec::Vec;
use core::cmp::Ordering;

use ratatui_core::style::{Style, Styled};
use ratatui_core::text::Line;

#[cfg(not(feature = "std"))]
use crate::polyfills::F64Polyfills;

/// The multiplier applied to the interquartile range to determine the whisker fences used by
/// [`BoxPlotItem::from_samples`].
///
/// This is the value popularized by John Tukey and is the de facto standard used by most
/// box-and-whisker plot implementations.
const TUKEY_FENCE_MULTIPLIER: f64 = 1.5;

/// A single box (with whiskers) to be shown by the [`BoxPlot`](super::BoxPlot) widget.
///
/// A `BoxPlotItem` stores the five-number summary of a distribution (minimum, first quartile,
/// median, third quartile and maximum) along with any statistical outliers. It can be built in
/// two ways:
///
/// - From pre-computed statistics using [`BoxPlotItem::new`], when you already know the summary
///   values (e.g. they were computed elsewhere, or come from a database aggregate).
/// - From raw sample data using [`BoxPlotItem::from_samples`] (or the `From<&[f64]>`
///   implementation), which computes the quartiles and detects outliers automatically using the
///   standard 1.5×IQR (interquartile range) rule.
///
/// # Examples
///
/// Pre-computed statistics:
/// ```
/// use ratatui::widgets::BoxPlotItem;
///
/// let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A");
/// ```
///
/// Computed from raw samples:
/// ```
/// use ratatui::widgets::BoxPlotItem;
///
/// let samples = [1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 100.0];
/// let item = BoxPlotItem::from_samples(&samples).label("B");
/// ```
#[derive(Debug, Default, Clone, PartialEq)]
pub struct BoxPlotItem<'a> {
    /// optional label to be printed under the box
    pub(super) label: Option<Line<'a>>,
    /// the lower whisker value (excludes outliers)
    pub(super) min: f64,
    /// the first quartile (25th percentile)
    pub(super) q1: f64,
    /// the median (50th percentile)
    pub(super) median: f64,
    /// the third quartile (75th percentile)
    pub(super) q3: f64,
    /// the upper whisker value (excludes outliers)
    pub(super) max: f64,
    /// values considered statistical outliers
    pub(super) outliers: Vec<f64>,
    /// style for the box, whiskers and outliers of this item (patched over the widget's styles)
    pub(super) style: Style,
}

impl<'a> BoxPlotItem<'a> {
    /// Creates a new `BoxPlotItem` from a pre-computed five-number summary.
    ///
    /// `min` and `max` are the whisker extents (i.e. they should already exclude any outliers you
    /// want rendered separately). Use [`BoxPlotItem::outliers`] to add outlier values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui::widgets::BoxPlotItem;
    ///
    /// let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0);
    /// ```
    pub const fn new(min: f64, q1: f64, median: f64, q3: f64, max: f64) -> Self {
        Self {
            label: None,
            min,
            q1,
            median,
            q3,
            max,
            outliers: Vec::new(),
            style: Style::new(),
        }
    }

    /// Creates a new `BoxPlotItem` by computing the five-number summary and outliers from raw
    /// sample data.
    ///
    /// Quartiles are computed using linear interpolation on the sorted samples (the same method
    /// used by `numpy`'s default `linear` interpolation and many statistics packages). Outliers
    /// are detected using the standard Tukey rule: any value further than 1.5× the interquartile
    /// range (`q3 - q1`) from the nearest quartile is considered an outlier, and the whiskers are
    /// drawn to the most extreme non-outlier sample instead of the true minimum/maximum.
    ///
    /// Samples do not need to be pre-sorted. `NaN` values are ignored.
    ///
    /// Returns a default (all-zero) item if `samples` is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui::widgets::BoxPlotItem;
    ///
    /// let item = BoxPlotItem::from_samples(&[1.0, 2.0, 3.0, 4.0, 100.0]);
    /// ```
    pub fn from_samples(samples: &[f64]) -> Self {
        let mut sorted: Vec<f64> = samples.iter().copied().filter(|v| !v.is_nan()).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));

        if sorted.is_empty() {
            return Self::default();
        }

        let q1 = percentile(&sorted, 0.25);
        let median = percentile(&sorted, 0.50);
        let q3 = percentile(&sorted, 0.75);
        let iqr = q3 - q1;
        let lower_fence = q1 - TUKEY_FENCE_MULTIPLIER * iqr;
        let upper_fence = q3 + TUKEY_FENCE_MULTIPLIER * iqr;

        let min = sorted
            .iter()
            .copied()
            .find(|&v| v >= lower_fence)
            .unwrap_or(sorted[0]);
        let max = sorted
            .iter()
            .copied()
            .rev()
            .find(|&v| v <= upper_fence)
            .unwrap_or(sorted[sorted.len() - 1]);
        let outliers = sorted
            .iter()
            .copied()
            .filter(|&v| v < lower_fence || v > upper_fence)
            .collect();

        Self {
            label: None,
            min,
            q1,
            median,
            q3,
            max,
            outliers,
            style: Style::new(),
        }
    }

    /// Set the label of the box.
    ///
    /// `label` can be a [`&str`], [`String`] or anything that can be converted into [`Line`].
    ///
    /// [`String`]: alloc::string::String
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn label<T: Into<Line<'a>>>(mut self, label: T) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set the style of this item.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is patched over the [`BoxPlot`](super::BoxPlot)'s styles, so it can be used to
    /// override the box, whisker, median or outlier style for this item specifically.
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Overrides the outlier values of this item.
    ///
    /// This can be used together with [`BoxPlotItem::new`] to add outliers to a pre-computed
    /// summary.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn outliers(mut self, outliers: impl Into<Vec<f64>>) -> Self {
        self.outliers = outliers.into();
        self
    }

    /// Set the lower whisker value.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Set the first quartile value.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn q1(mut self, q1: f64) -> Self {
        self.q1 = q1;
        self
    }

    /// Set the median value.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn median(mut self, median: f64) -> Self {
        self.median = median;
        self
    }

    /// Set the third quartile value.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn q3(mut self, q3: f64) -> Self {
        self.q3 = q3;
        self
    }

    /// Set the upper whisker value.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// The smallest value represented by this item, taking outliers into account.
    pub(super) fn lower_bound(&self) -> f64 {
        self.outliers.iter().copied().fold(self.min, f64::min)
    }

    /// The largest value represented by this item, taking outliers into account.
    pub(super) fn upper_bound(&self) -> f64 {
        self.outliers.iter().copied().fold(self.max, f64::max)
    }
}

impl From<&[f64]> for BoxPlotItem<'_> {
    fn from(samples: &[f64]) -> Self {
        Self::from_samples(samples)
    }
}

impl<const N: usize> From<&[f64; N]> for BoxPlotItem<'_> {
    fn from(samples: &[f64; N]) -> Self {
        Self::from_samples(samples.as_slice())
    }
}

impl From<&Vec<f64>> for BoxPlotItem<'_> {
    fn from(samples: &Vec<f64>) -> Self {
        Self::from_samples(samples)
    }
}

impl Styled for BoxPlotItem<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(mut self, style: S) -> Self::Item {
        self.style = style.into();
        self
    }
}

/// Computes the `p`-th percentile (`0.0..=1.0`) of an already sorted, non-empty slice using
/// linear interpolation between the closest ranks.
fn percentile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 1 {
        return sorted[0];
    }
    let rank = p * (n - 1) as f64;
    let floor_rank = rank.floor();
    let lower = floor_rank as usize;
    let frac = rank - floor_rank;
    if frac == 0.0 || lower + 1 >= n {
        sorted[lower]
    } else {
        sorted[lower] + frac * (sorted[lower + 1] - sorted[lower])
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "test values are exact, deterministic literals")]
mod tests {
    use ratatui_core::style::{Color, Stylize};

    use super::*;

    #[test]
    fn new() {
        let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0);
        assert_eq!(item.min, 1.0);
        assert_eq!(item.q1, 2.0);
        assert_eq!(item.median, 3.0);
        assert_eq!(item.q3, 4.0);
        assert_eq!(item.max, 5.0);
        assert!(item.outliers.is_empty());
    }

    #[test]
    fn label() {
        let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).label("A");
        assert_eq!(item.label, Some(Line::from("A")));
    }

    #[test]
    fn stylized() {
        let item = BoxPlotItem::default().red();
        assert_eq!(item.style, Style::new().fg(Color::Red));
    }

    #[test]
    fn from_samples_empty() {
        let item = BoxPlotItem::from_samples(&[]);
        assert_eq!(item, BoxPlotItem::default());
    }

    #[test]
    fn from_samples_single_value() {
        let item = BoxPlotItem::from_samples(&[42.0]);
        assert_eq!(item.min, 42.0);
        assert_eq!(item.q1, 42.0);
        assert_eq!(item.median, 42.0);
        assert_eq!(item.q3, 42.0);
        assert_eq!(item.max, 42.0);
        assert!(item.outliers.is_empty());
    }

    #[test]
    fn from_samples_all_equal() {
        let item = BoxPlotItem::from_samples(&[5.0, 5.0, 5.0, 5.0]);
        assert_eq!(item.min, 5.0);
        assert_eq!(item.q1, 5.0);
        assert_eq!(item.median, 5.0);
        assert_eq!(item.q3, 5.0);
        assert_eq!(item.max, 5.0);
        assert!(item.outliers.is_empty());
    }

    #[test]
    fn from_samples_unsorted_input() {
        let sorted = BoxPlotItem::from_samples(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        let unsorted = BoxPlotItem::from_samples(&[3.0, 1.0, 5.0, 2.0, 4.0]);
        assert_eq!(sorted, unsorted);
    }

    #[test]
    fn from_samples_computes_quartiles() {
        // known values verified against numpy's default (linear) interpolation method
        let item = BoxPlotItem::from_samples(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        assert_eq!(item.median, 5.0);
        assert_eq!(item.q1, 3.0);
        assert_eq!(item.q3, 7.0);
        assert_eq!(item.min, 1.0);
        assert_eq!(item.max, 9.0);
        assert!(item.outliers.is_empty());
    }

    #[test]
    fn from_samples_detects_outliers() {
        let item = BoxPlotItem::from_samples(&[1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 100.0]);
        assert_eq!(item.outliers, alloc::vec![100.0]);
        assert!(item.max < 100.0);
    }

    #[test]
    fn lower_and_upper_bound_include_outliers() {
        let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0).outliers(alloc::vec![-10.0, 20.0]);
        assert_eq!(item.lower_bound(), -10.0);
        assert_eq!(item.upper_bound(), 20.0);
    }

    #[test]
    fn lower_and_upper_bound_without_outliers() {
        let item = BoxPlotItem::new(1.0, 2.0, 3.0, 4.0, 5.0);
        assert_eq!(item.lower_bound(), 1.0);
        assert_eq!(item.upper_bound(), 5.0);
    }
}
