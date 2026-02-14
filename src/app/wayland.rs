use super::{app_style, app_theme, YuiApp, APP_CONFIG, BUBBLE_HEIGHT, WINDOW_PADDING};
use crate::config::Config;
use crate::ipc::protocol::IpcEvent;

use iced::time::Instant;
use iced::widget::{column, container};
use iced::{Element, Length, Padding, Subscription, Task};

use iced_layershell::build_pattern::application;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::LayerShellSettings;
use iced_layershell::to_layer_message;

pub fn run(config: Config) -> Result<(), iced_layershell::Error> {
    APP_CONFIG.set(config).ok();

    application(boot, namespace, update, view)
        .style(app_style)
        .theme(app_theme)
        .subscription(subscription)
        .layer_settings(LayerShellSettings {
            anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
            layer: Layer::Overlay,
            exclusive_zone: -1,
            size: None,
            margin: (0, 0, 0, 0),
            keyboard_interactivity: KeyboardInteractivity::None,
            events_transparent: true,
            ..Default::default()
        })
        .run()
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Tick(Instant),
    IpcEvent(IpcEvent),
}

fn namespace() -> String {
    String::from("yui")
}

fn boot() -> (YuiApp, Task<Message>) {
    let config = APP_CONFIG.get().cloned().unwrap_or_default();
    let app = YuiApp::new(config);
    (app, Task::none())
}

fn update(app: &mut YuiApp, message: Message) -> Task<Message> {
    match message {
        Message::Tick(now) => {
            app.tick_common(now);
            Task::none()
        }
        Message::IpcEvent(event) => {
            app.handle_ipc_event(event);
            Task::none()
        }
        _ => Task::none(),
    }
}

fn view(app: &YuiApp) -> Element<'_, Message> {
    let char_size = app.config.character.size;
    let bubble_width = char_size + WINDOW_PADDING * 2.0;

    let character: Element<'_, Message> = app.character_element();
    let bubble: Element<'_, Message> = app.bubble_element(bubble_width);

    let content = column![bubble]
        .push(container(character).width(bubble_width).center_x(bubble_width));

    // Position character at absolute coordinates using padding on the fullscreen overlay
    let top = (app.walk.y - BUBBLE_HEIGHT).max(0.0);
    let left = (app.walk.x - WINDOW_PADDING).max(0.0);

    container(content)
        .padding(Padding {
            top,
            right: 0.0,
            bottom: 0.0,
            left,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn subscription(app: &YuiApp) -> Subscription<Message> {
    let (tick, ipc) = app.raw_subscriptions();
    Subscription::batch(vec![
        tick.map(Message::Tick),
        ipc.map(Message::IpcEvent),
    ])
}
