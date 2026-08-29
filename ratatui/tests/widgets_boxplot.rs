use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BoxPlot, BoxPlotItem};

#[test]
fn widgets_boxplot_renders_a_single_box() {
    let backend = TestBackend::new(7, 11);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let box_plot = BoxPlot::new([BoxPlotItem::new(0.0, 2.0, 4.0, 6.0, 8.0).label("A")])
                .block(Block::bordered())
                .box_width(5);
            f.render_widget(box_plot, f.area());
        })
        .unwrap();
    terminal.backend().assert_buffer_lines([
        "┌─────┐",
        "│  ┬  │",
        "│  │  │",
        "│┌─┴─┐│",
        "││   ││",
        "│├───┤│",
        "│└─┬─┘│",
        "│  │  │",
        "│  ┴  │",
        "│  A  │",
        "└─────┘",
    ]);
}

#[test]
fn widgets_boxplot_renders_multiple_boxes_with_outliers() {
    let backend = TestBackend::new(9, 9);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let box_plot = BoxPlot::new([
                BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0).outliers(vec![8.0]),
                BoxPlotItem::new(2.0, 3.0, 4.0, 5.0, 6.0).outliers(vec![0.0]),
            ])
            .box_width(3)
            .box_gap(1)
            .min(0.0)
            .max(8.0);
            f.render_widget(box_plot, f.area());
        })
        .unwrap();
    terminal.backend().assert_buffer_lines([
        " •       ",
        "         ",
        " ┬   ┬   ",
        "┌┴┐ ┌┴┐  ",
        "├─┤ ├─┤  ",
        "└┬┘ └┬┘  ",
        " ┴   ┴   ",
        "         ",
        "     •   ",
    ]);
}

#[test]
fn widgets_boxplot_from_samples_separates_outliers_from_whiskers() {
    let backend = TestBackend::new(3, 9);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let samples = [1.0, 2.0, 2.0, 3.0, 4.0, 4.0, 5.0, 100.0];
            let box_plot = BoxPlot::new([BoxPlotItem::from_samples(&samples)])
                .box_width(3)
                .min(0.0)
                .max(100.0);
            f.render_widget(box_plot, f.area());
        })
        .unwrap();
    // The sample of 100.0 is detected as a statistical outlier and rendered far from the
    // whiskers (which only span the non-outlier samples), even though the value axis covers the
    // full 0..100 range.
    terminal.backend().assert_buffer_lines([
        " • ",
        "   ",
        "   ",
        "   ",
        "   ",
        "   ",
        "   ",
        "   ",
        "├─┤",
    ]);
}

#[test]
fn widgets_boxplot_styles_are_applied() {
    const TERMINAL_HEIGHT: u16 = 6;
    let backend = TestBackend::new(3, TERMINAL_HEIGHT);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let box_plot = BoxPlot::new([BoxPlotItem::new(0.0, 1.0, 2.0, 3.0, 4.0)])
                .box_width(3)
                .box_style(Style::new().fg(Color::Cyan))
                .whisker_style(Style::new().fg(Color::Magenta))
                .median_style(Style::new().fg(Color::Yellow));
            f.render_widget(box_plot, f.area());
        })
        .unwrap();

    let buffer = terminal.backend().buffer();
    let expected_symbols = [" ┬ ", "┌┴┐", "│ │", "├─┤", "└┬┘", " ┴ "];
    for (y, line) in expected_symbols.into_iter().enumerate() {
        for (x, expected) in line.chars().enumerate() {
            let cell = &buffer[(x as u16, y as u16)];
            assert_eq!(
                cell.symbol(),
                expected.to_string(),
                "mismatch at ({x}, {y})"
            );
        }
    }

    // whiskers (including their tips)
    assert_eq!(buffer[(1, 0)].fg, Color::Magenta);
    assert_eq!(buffer[(1, 5)].fg, Color::Magenta);
    // the box (top edge, interior and bottom edge)
    for x in 0..3 {
        assert_eq!(buffer[(x, 1)].fg, Color::Cyan);
        assert_eq!(buffer[(x, 2)].fg, Color::Cyan);
        assert_eq!(buffer[(x, 4)].fg, Color::Cyan);
    }
    // the median line
    for x in 0..3 {
        assert_eq!(buffer[(x, 3)].fg, Color::Yellow);
    }
}
