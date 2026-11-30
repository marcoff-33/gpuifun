use std::ptr::null;

use gpui::{
    App, Application, Bounds, Context, Entity, FocusHandle, KeyDownEvent, SharedString, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Root {
    text: SharedString,
    grid: Entity<Game<WIDTH, HEIGHT>>,
}

// [width][height] ie: Game.grid[0][0] = top left. [2][2] middle
const WIDTH: usize = 5;
const HEIGHT: usize = 5;
const MOVE_UP: (isize, isize) = (0, -1);
const MOVE_DOWN: (isize, isize) = (0, 1);
const MOVE_LEFT: (isize, isize) = (-1, 0);
const MOVE_RIGHT: (isize, isize) = (1, 0);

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
    handle_focus: FocusHandle,
}

impl<const HEIGHT: usize, const WIDTH: usize> Game<WIDTH, HEIGHT> {
    pub fn is_allowed_grid_position(&self, position: &SnakeHead) -> bool {
        let x = position.x;
        let y = position.y;
        x < WIDTH && y < HEIGHT
    }
    fn move_head(&mut self, next_move_xy: (isize, isize), cx: &mut Context<Self>) {
        let new_x = self.head.x as isize + next_move_xy.0;
        let new_y = self.head.y as isize + next_move_xy.1;
        if (0..WIDTH as isize).contains(&new_x) && (0..HEIGHT as isize).contains(&new_y) {
            self.head.x = new_x as usize;
            self.head.y = new_y as usize;
            cx.notify();
        }
    }
    // impl default for game can't make a gpui focus handle bc it requires the app context. this is a default with cx
    fn initialize_new(cx: &mut Context<Self>) -> Self {
        Game {
            grid: [[0; HEIGHT]; WIDTH],
            head: SnakeHead::default(),
            handle_focus: cx.focus_handle(),
        }
    }
}

impl Render for Game<WIDTH, HEIGHT> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut head = (self.head.x, self.head.y);
        div()
            .track_focus(&self.handle_focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                match event.keystroke.key.as_str() {
                    "up" => this.move_head(MOVE_UP, cx),
                    "down" => this.move_head(MOVE_DOWN, cx),
                    "left" => this.move_head(MOVE_LEFT, cx),
                    "right" => this.move_head(MOVE_RIGHT, cx),
                    _ => {}
                }
            }))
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
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(400.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let grid = cx.new(|cx| Game::initialize_new(cx));
                window.focus(&grid.read(cx).handle_focus);
                cx.new(|cx| Root {
                    text: "World".into(),
                    grid,
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
