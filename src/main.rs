use gpui::{
    App, Application, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions,
    colors, div, percentage, prelude::*, px, rgb, size,
};

struct Root {
    text: SharedString,
    grid: Entity<Game<WIDTH, HEIGHT>>,
}

// [width][height] ie: Game.grid[0][0] = top left. [2][2] middle
const WIDTH: usize = 5;
const HEIGHT: usize = 5;

struct Game<const WIDTH: usize, const HEIGHT: usize> {
    grid: [[usize; WIDTH]; HEIGHT],
}
impl Default for Game<WIDTH, HEIGHT> {
    fn default() -> Self {
        Game {
            grid: [[0; WIDTH]; HEIGHT],
        }
    }
}

impl Render for Game<WIDTH, HEIGHT> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .justify_center()
            .children(self.grid.iter().enumerate().map(|(x, row)| {
                div()
                    .flex()
                    .flex_col()
                    .children(row.iter().enumerate().map(|(i, _)| {
                        div()
                            .bg(rgb(0x521C0D))
                            .size(px(40.))
                            .text_center()
                            .child(format!("{}{}", i, x))
                    }))
            }))
            .text_color(rgb(0xcdd6f4))
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .justify_center()
            .items_center()
            .gap_3()
            .bg(rgb(0x1e1e2e))
            .text_xl()
            .text_color(rgb(0xcdd6f4))
            .child(
                div()
                    .border(px(2.))
                    .border_color(rgb(0xfffffff))
                    .child(self.grid.clone()),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(400.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| Root {
                    text: "World".into(),
                    grid: cx.new(|cx| Game::default()),
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
