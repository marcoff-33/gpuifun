use gpui::{
    App, Application, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div, http_client::http::header::Entry, prelude::*, px, rgb, size,
};

struct HelloWorld {
    text: SharedString,
    counter: Entity<Counter>
}

struct Counter {
    value: i32
}


impl Render for Counter {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .border_color(rgb(0xcdd6f2))
            .border(px(2.))
            .text_color(rgb(0x26F0F1))
            .child(format!("Counter: {}", self.value)).flex().justify_center().content_center().items_center()
    }
}
impl Render for HelloWorld {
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
            .child(format!("Hellso, {}!", &self.text))
            .child(self.counter.clone())
            .child(
                div()
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x89b4fa))
                    .text_color(rgb(0x1e1e2e))
                    .child("GPUI is running"),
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
                cx.new(|cx| HelloWorld {
                    text: "World".into(),
                    counter: cx.new(|_| Counter { value: 0 })
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
