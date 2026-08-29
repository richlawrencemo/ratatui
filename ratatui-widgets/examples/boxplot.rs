//! # [Ratatui] `BoxPlot` example
//!
//! The latest version of this example is available in the [widget examples] folder in the
//! repository.
//!
//! Please note that the examples are designed to be run against the `main` branch of the Github
//! repository. This means that you may not be able to compile with the latest release version on
//! crates.io, or the one that you have installed locally.
//!
//! See the [examples readme] for more information on finding examples that match the version of the
//! library you are using.
//!
//! [Ratatui]: https://github.com/ratatui/ratatui
//! [widget examples]: https://github.com/ratatui/ratatui/blob/main/ratatui-widgets/examples
//! [examples readme]: https://github.com/ratatui/ratatui/blob/main/examples/README.md

use color_eyre::Result;
use crossterm::event;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{BoxPlot, BoxPlotItem};

fn main() -> Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| {
        loop {
            terminal.draw(render)?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
        }
    })
}

/// Render the UI with a title and two box plots.
fn render(frame: &mut Frame) {
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let horizontal = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);
    let [left, right] = main.layout(&horizontal);

    let title = Line::from_iter([
        Span::from("BoxPlot Widget").bold(),
        Span::from(" (Press 'q' to quit)"),
    ]);
    frame.render_widget(title.centered(), top);
    render_precomputed_boxplot(frame, left);
    render_sampled_boxplot(frame, right);
}

/// Render a box plot built from pre-computed five-number summaries.
fn render_precomputed_boxplot(frame: &mut Frame, area: Rect) {
    let box_plot = BoxPlot::new([
        BoxPlotItem::new(2.0, 4.0, 6.0, 8.0, 10.0)
            .label("Red")
            .red(),
        BoxPlotItem::new(1.0, 3.0, 5.0, 7.0, 9.0)
            .label("Blue")
            .blue(),
        BoxPlotItem::new(3.0, 5.0, 6.0, 7.0, 8.0)
            .label("Green")
            .green(),
    ])
    .box_width(5)
    .box_gap(3);
    frame.render_widget(box_plot, area);
}

/// Render a box plot built from raw sample data, letting the widget compute the quartiles and
/// detect outliers automatically.
fn render_sampled_boxplot(frame: &mut Frame, area: Rect) {
    let box_plot = BoxPlot::new([
        BoxPlotItem::from_samples(&[12.0, 15.0, 14.0, 10.0, 130.0, 13.0, 16.0, 11.0, 9.0])
            .label("A"),
        BoxPlotItem::from_samples(&[20.0, 22.0, 19.0, 25.0, 24.0, 21.0, 23.0]).label("B"),
    ])
    .box_width(5)
    .box_gap(3)
    .median_style(Style::new().yellow().bold())
    .outlier_style(Style::new().red());
    frame.render_widget(box_plot, area);
}
