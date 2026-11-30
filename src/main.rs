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

struct SnakeHead {
    x: usize,
    y: usize,
}

impl SnakeHead {
    fn get_head_xy<const W: usize, const H: usize>(
        &self,
        game: &Game<W, H>,
    ) -> Option<(usize, usize)> {
        if game.is_allowed_grid_position(&self) {
            Some((self.x, self.y))
        } else {
            None
        }
    }
}

impl Default for SnakeHead {
    fn default() -> Self {
        // compiler does not complain ?? hopefully it means rust truncates integer division on uint by default
        Self {
            x: (WIDTH / 2),
            y: (HEIGHT / 2),
        }
    }
}
struct Game<const WIDTH: usize, const HEIGHT: usize> {
    grid: [[usize; HEIGHT]; WIDTH],
    head: SnakeHead,
}

impl<const HEIGHT: usize, const WIDTH: usize> Game<WIDTH, HEIGHT> {
    pub fn is_allowed_grid_position(&self, position: &SnakeHead) -> bool {
        let x = position.x;
        let y = position.y;
        x < WIDTH && y < HEIGHT
    }
}
impl Default for Game<WIDTH, HEIGHT> {
    fn default() -> Self {
        Game {
            grid: [[0; HEIGHT]; WIDTH],
            head: SnakeHead::default(),
        }
    }
}

impl Render for Game<WIDTH, HEIGHT> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = (self.head.x, self.head.y);
        div()
            .flex()
            .flex_row()
            .justify_center()
            .children(self.grid.iter().enumerate().map(|(x, col)| {
                div()
                    .flex()
                    .flex_col()
                    .children(col.iter().enumerate().map(|(y, row)| {
                        div()
                            .bg(rgb(0x521C0D))
                            .when((x, y) == head, |position| position.bg(rgb(0xF4E8C1)))
                            .size(px(40.))
                            .text_center()
                            .child(format!("{}{}", y, x))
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
    let grid = Game::default();
    let currentPosition = SnakeHead::default();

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
