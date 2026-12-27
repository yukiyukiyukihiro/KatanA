use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use accesskit_winit::{Adapter, Event, WindowEvent as A11yEvent};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};
pub mod os_theme;
use os_theme::OsThemeOps;

struct App {
    proxy: EventLoopProxy<Event>,
    current: Option<(Window, Adapter)>,
    activated: bool,
}
impl ApplicationHandler<Event> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes()
            .with_title("KatanA Linux integration")
            .with_visible(false);
        let window = event_loop.create_window(attrs).unwrap();
        let adapter = Adapter::with_event_loop_proxy(event_loop, &window, self.proxy.clone());
        window.set_visible(true);
        self.current = Some((window, adapter));
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Some((window, adapter)) = self.current.as_mut() {
            adapter.process_event(window, &event);
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, event: Event) {
        let (window, adapter) = self.current.as_mut().unwrap();
        assert_eq!(event.window_id, window.id());
        match event.window_event {
            A11yEvent::InitialTreeRequested => println!("InitialTreeRequested"),
            A11yEvent::ActionRequested(request) if request.action == Action::Click => {
                assert_eq!(request.target_node, NodeId(2));
                self.activated = true;
                println!("AT-SPI click received");
            }
            _ => return,
        }
        adapter.update_if_active(|| window_tree(self.activated));
    }
}

fn window_tree(activated: bool) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("KatanA Linux integration");
    root.set_children([NodeId(2)]);
    let mut button = Node::new(Role::Button);
    button.set_label(if activated {
        "Activated"
    } else {
        "Read document"
    });
    button.add_action(Action::Click);
    TreeUpdate {
        nodes: vec![(NodeId(1), root), (NodeId(2), button)],
        tree: Some(TreeInfo::new(NodeId(1))),
        tree_id: TreeId::ROOT,
        focus: NodeId(2),
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("theme") {
        println!("{:?}", OsThemeOps::is_dark_mode());
        return;
    }
    let events = EventLoop::<Event>::with_user_event().build().unwrap();
    let mut app = App {
        proxy: events.create_proxy(),
        current: None,
        activated: false,
    };
    events.run_app(&mut app).unwrap();
}
