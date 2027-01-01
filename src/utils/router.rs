use std::{cell::RefCell, collections::HashMap, rc::Rc};

use nsh_core::element::{IntoElement, Signal, component, signal};
use nsh_core::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct SpaLinkProps {
    pub href: Prop<String>,
    pub children: Prop<Children>,
}

#[derive(Event)]
pub enum SpaLinkEvent {
    Press,
}

#[component]
pub fn SpaLink(props: SpaLinkProps, cx: Scope<SpaLinkEvent>) -> impl IntoElement {
    let router = use_context::<crate::Router>().expect("SpaLink requires a Router context");
    let href = props.href;

    view()
        .flex()
        .focusable(true)
        .role(AccessibilityRole::Link)
        .style_when(true, |style| style.cursor(Cursor::Pointer))
        .__link_href(Prop::bind(move || {
            Some(SharedString::from(href.get()))
        }))
        .on_press(move || {
            cx.emit(SpaLinkEvent::Press);

            let path = href.get_untracked();

            if let Err(error) = router.navigate(&path, NavigationMode::Push) {
                eprintln!("failed to navigate to {path}: {error}");
            }
        })
        .child(props.children)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteMatch<T> {
    pub value: T,
    pub params: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouterError {
    WindowUnavailable,
    BrowserApi(String),
}

impl std::fmt::Display for RouterError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WindowUnavailable => write!(formatter, "browser window is unavailable"),
            Self::BrowserApi(error) => write!(formatter, "browser navigation failed: {error}"),
        }
    }
}

impl std::error::Error for RouterError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationMode {
    Push,
    Replace,
}

#[derive(Clone)]
pub struct SpaRouter<T: Clone + PartialEq + 'static> {
    routes: Rc<RefCell<matchit::Router<T>>>,
    current_path: Signal<String>,
    current_route: Signal<Option<RouteMatch<T>>>,
    #[cfg(target_arch = "wasm32")]
    browser_listener: Rc<BrowserListener>,
}

#[cfg(target_arch = "wasm32")]
struct BrowserListener {
    window: web_sys::Window,
    popstate_listener: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

impl<T: Clone + PartialEq + 'static> SpaRouter<T> {
    pub fn new() -> Result<Self, RouterError> {
        let routes = Rc::new(RefCell::new(matchit::Router::new()));

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::{JsCast, closure::Closure};

            let window = web_sys::window().ok_or(RouterError::WindowUnavailable)?;
            let current_path = browser_path(&window.location())
                .map_err(|error| RouterError::BrowserApi(format!("{error:?}")))?;
            let current_path = signal(current_path);
            let current_route = signal(None);

            let (path_sender, mut path_receiver) = tokio::sync::mpsc::unbounded_channel();
            let update_routes = Rc::clone(&routes);
            nsh_core::element::spawn(async move {
                while let Some(path) = path_receiver.recv().await {
                    update_current(&update_routes, current_path, current_route, path);
                }
            });

            let listener_path_sender = path_sender;
            let listener_window = window.clone();
            let popstate_listener = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
                match browser_path(&listener_window.location()) {
                    Ok(path) => {
                        if let Err(error) = listener_path_sender.send(path) {
                            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!(
                                "Could not update route after browser history change: {error}"
                            )));
                        }
                    }
                    Err(error) => web_sys::console::error_1(&error),
                }
            });

            window
                .add_event_listener_with_callback(
                    "popstate",
                    popstate_listener.as_ref().unchecked_ref(),
                )
                .map_err(|error| RouterError::BrowserApi(format!("{error:?}")))?;

            return Ok(Self {
                routes,
                current_path,
                current_route,
                browser_listener: Rc::new(BrowserListener {
                    window,
                    popstate_listener,
                }),
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            Ok(Self {
                routes,
                current_path: signal("/".to_owned()),
                current_route: signal(None),
            })
        }
    }

    pub fn add_route(&self, pattern: &str, value: T) -> Result<(), matchit::InsertError> {
        self.routes.borrow_mut().insert(pattern, value)?;
        update_current(
            &self.routes,
            self.current_path,
            self.current_route,
            self.current_path.get(),
        );
        Ok(())
    }

    pub fn current_path(&self) -> Signal<String> {
        self.current_path
    }

    pub fn current_route(&self) -> Signal<Option<RouteMatch<T>>> {
        self.current_route
    }

    pub fn route_is(&self, value: T) -> impl Fn() -> bool + 'static {
        let current_route = self.current_route;
        move || {
            current_route
                .get()
                .is_some_and(|route| route.value == value)
        }
    }

    pub fn match_route(&self, path: &str) -> Option<RouteMatch<T>> {
        match_path(&self.routes, path)
    }

    pub fn set_current_route(&self, path: &str) -> Result<(), RouterError> {
        self.navigate(path, NavigationMode::Push)
    }

    pub fn navigate(&self, path: &str, mode: NavigationMode) -> Result<(), RouterError> {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = mode;

        #[cfg(target_arch = "wasm32")]
        {
            let history = self
                .browser_listener
                .window
                .history()
                .map_err(|error| RouterError::BrowserApi(format!("{error:?}")))?;
            let result = match mode {
                NavigationMode::Push => {
                    history.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path))
                }
                NavigationMode::Replace => {
                    history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path))
                }
            };
            result.map_err(|error| RouterError::BrowserApi(format!("{error:?}")))?;
        }

        update_current(
            &self.routes,
            self.current_path,
            self.current_route,
            path.to_owned(),
        );
        Ok(())
    }
}

impl<T: Clone + PartialEq + 'static> SpaRouter<T> {
    pub fn matcher(
        &self,
        pattern: &str,
    ) -> Result<impl Fn() -> Option<HashMap<String, String>> + 'static, matchit::InsertError> {
        let mut single = matchit::Router::new();
        single.insert(pattern, ())?;
        let single = Rc::new(RefCell::new(single));
        let current_path = self.current_path;

        Ok(move || {
            let path = current_path.get();
            let path = path.split(['?', '#']).next().unwrap_or("/");
            let router = single.borrow();
            let matched = router.at(path).ok()?;

            Some(
                matched
                    .params
                    .iter()
                    .map(|(k, v)| (k.to_owned(), v.to_owned()))
                    .collect(),
            )
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserListener {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;

        if let Err(error) = self.window.remove_event_listener_with_callback(
            "popstate",
            self.popstate_listener.as_ref().unchecked_ref(),
        ) {
            web_sys::console::error_1(&error);
        }
    }
}

fn update_current<T: Clone + PartialEq + 'static>(
    routes: &RefCell<matchit::Router<T>>,
    current_path: Signal<String>,
    current_route: Signal<Option<RouteMatch<T>>>,
    path: String,
) {
    current_path.set(path.clone());
    current_route.set(match_path(routes, &path));
}

fn match_path<T: Clone>(routes: &RefCell<matchit::Router<T>>, path: &str) -> Option<RouteMatch<T>> {
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let routes = routes.borrow();
    let matched = routes.at(path).ok()?;

    Some(RouteMatch {
        value: matched.value.clone(),
        params: matched
            .params
            .iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
    })
}

#[cfg(target_arch = "wasm32")]
fn browser_path(location: &web_sys::Location) -> Result<String, wasm_bindgen::JsValue> {
    let mut path = location.pathname()?;
    path.push_str(&location.search()?);
    path.push_str(&location.hash()?);
    Ok(path)
}
