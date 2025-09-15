use wasm_bindgen::prelude::*;
use winit::event::*;
use winit::event_loop::EventLoop;
use winit::window::Window;

#[wasm_bindgen(start)]
pub fn run() {
    console_error_panic_hook::set_once();
    let event_loop = EventLoop::new().unwrap();
    // let canvas: HtmlCanvasElement = winit::platform::web::WindowExtWebSys::canvas().unwrap();

    let window_web: web_sys::Window = web_sys::window().expect("getting a window failed");
    let document: web_sys::Document = window_web.document().expect("getting the document failed");
    let body: web_sys::HtmlBodyElement = document
        .body()
        .expect("document doesn't have a body it seems")
        .dyn_into()
        .expect("dyn_into failed for body");

    let canvas: web_sys::HtmlCanvasElement = document
        .create_element("canvas")
        .expect("canvas creation failed")
        .dyn_into()
        .expect("dyn_into failed for canvas");

    canvas.set_id(&"main_canvas");

    body.append_child(&canvas)
        .expect("couldn't append the canvas");

    let mut window_attributes = winit::window::Window::default_attributes();

    use winit::platform::web::WindowAttributesExtWebSys;

    window_attributes = window_attributes.with_canvas(Some(canvas));

    let window_winit =
        winit::event_loop::ActiveEventLoop::create_window(&event_loop, window_attributes);
}
