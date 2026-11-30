//! `ttybench-floor`: the least that an app of AppKit does to show a window,
//! the floor of a terminal's startup, which `ttybench startup --floor`
//! launches as the terminal launches and measures as it measures the
//! terminal. Of `--bundle <folder>`, it makes its app's bundle there, of
//! its own executable, for a launch by `open`, and prints its path.
//!
//! Of the environment's `TTYBENCH_FLOOR_METAL`, its window's content is a
//! Metal layer, of which it presents one frame as the window shows, as a
//! terminal that draws on the GPU presents its own: the display's record
//! in Instruments' trace tells that frame as it tells a terminal's, which
//! an app of AppKit's drawing alone it does not.
//!
//! ```text
//! ttybench-floor [--bundle <folder>]
//! ```

use std::process::ExitCode;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSBackingStoreType,
    NSWindow, NSWindowStyleMask,
};
use objc2_core_foundation::CGSize;
use objc2_foundation::{
    NSArray, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_metal::{
    MTLClearColor, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue,
    MTLCreateSystemDefaultDevice, MTLDevice, MTLLoadAction, MTLPixelFormat,
    MTLRenderPassDescriptor, MTLStoreAction,
};
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};
use ttybench::cli::Args;
use ttybench::floor;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("ttybench-floor: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse(std::env::args().skip(1), &["bundle"], &[])?;
    if let Some(folder) = args.value("bundle") {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let bundle = floor::bundle(std::path::Path::new(folder), &executable)
            .map_err(|error| format!("{folder}: {error}"))?;
        println!("{}", bundle.display());
        return Ok(());
    }
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    // SAFETY: an object of a class of no instance variables, made of its
    // `init` on the main thread.
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    let metal = std::env::var_os("TTYBENCH_FLOOR_METAL").is_some();
    let window = window(mtm);
    let _layer = if metal {
        Some(present_metal(&window)?)
    } else {
        None
    };
    app.activate();
    app.run();
    Ok(())
}

/// Makes `window`'s content a Metal layer and presents one frame of it, of
/// one color: the layer, which the app keeps as it runs.
fn present_metal(window: &NSWindow) -> Result<Retained<CAMetalLayer>, String> {
    let device = MTLCreateSystemDefaultDevice().ok_or("no Metal device")?;
    let queue = device.newCommandQueue().ok_or("no Metal command queue")?;
    let view = window
        .contentView()
        .ok_or("the window has no content view")?;
    let layer = CAMetalLayer::new();
    layer.setDevice(Some(&device));
    layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    let scale = window.backingScaleFactor();
    let size = view.frame().size;
    layer.setContentsScale(scale);
    layer.setDrawableSize(CGSize::new(size.width * scale, size.height * scale));
    // The view hosts the layer, which AppKit draws nothing into.
    view.setLayer(Some(&layer));
    view.setWantsLayer(true);
    let drawable = layer.nextDrawable().ok_or("no drawable of the layer")?;
    let pass = MTLRenderPassDescriptor::new();
    // SAFETY: a render pass has a first color attachment.
    let attachment = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
    attachment.setTexture(Some(&drawable.texture()));
    attachment.setLoadAction(MTLLoadAction::Clear);
    attachment.setStoreAction(MTLStoreAction::Store);
    attachment.setClearColor(MTLClearColor {
        red: 0.2,
        green: 0.3,
        blue: 0.4,
        alpha: 1.0,
    });
    let buffer = queue.commandBuffer().ok_or("no Metal command buffer")?;
    let encoder = buffer
        .renderCommandEncoderWithDescriptor(&pass)
        .ok_or("no Metal render encoder")?;
    encoder.endEncoding();
    buffer.presentDrawable(ProtocolObject::from_ref(&*drawable));
    buffer.commit();
    Ok(layer)
}

define_class!(
    /// The floor's delegate, which takes the documents that a launch by
    /// `open` gives, as a terminal takes its script, and opens none: AppKit
    /// would tell otherwise that the floor cannot open them.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TtybenchFloorDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, _urls: &NSArray<NSURL>) {}
    }
);

/// The floor's one window, of a terminal's common size, in front.
fn window(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let frame = NSRect::new(NSPoint::new(200.0, 200.0), NSSize::new(800.0, 500.0));
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable;
    // SAFETY: a window of a frame, a style and a buffered backing, made on
    // the main thread, which the app keeps as it runs.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: the window is the app's, which outlives it.
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str("ttybench floor"));
    window.makeKeyAndOrderFront(None);
    window
}
