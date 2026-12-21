#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;
#[cfg(feature = "gpui-fast")]
extern crate gpui_fast_platform as gpui_platform;

use gpui::QuitMode;
use gpui_material::foundation::set_material_theme;
use gpui_material::theme::{Appearance, MaterialTheme};

use gpui_material_story::{GALLERY_TITLE, GalleryPage, init_gallery, open_gallery_page};

#[cfg(feature = "frame-profile")]
mod frame_profile;

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let two_windows = arguments.iter().any(|arg| arg == "--two-windows");
    let rtl = arguments.iter().any(|arg| arg == "--rtl");
    let reduced_motion = arguments.iter().any(|arg| arg == "--reduce-motion");
    let dark = arguments.iter().any(|arg| arg == "--dark");
    let frame_profile = arguments.iter().any(|arg| arg == "--frame-profile");
    let window_chrome = arguments.iter().any(|arg| arg == "--window-chrome");
    if frame_profile && (two_windows || !cfg!(feature = "frame-profile")) {
        eprintln!("--frame-profile requires the frame-profile feature and a single window");
        std::process::exit(2);
    }
    let initial_page = arguments
        .iter()
        .find(|arg| !arg.starts_with('-'))
        .and_then(|name| GalleryPage::find(name))
        .unwrap_or_default();
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            init_gallery(cx);
            if rtl || dark {
                let mut theme = MaterialTheme::baseline(if dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                });
                if rtl {
                    theme.layout.direction = gpui_material::theme::Direction::Rtl;
                }
                set_material_theme(theme, cx);
            }
            if reduced_motion {
                cx.set_reduce_motion(true);
            }
            let first = open_gallery_page(cx, false, initial_page, window_chrome);
            let second =
                two_windows.then(|| open_gallery_page(cx, true, initial_page, window_chrome));
            cx.spawn(async move |cx| {
                let result = match first.await {
                    Ok(_) => match second {
                        Some(second) => second.await.map(|_| ()),
                        None => Ok(()),
                    },
                    Err(error) => Err(error),
                };
                if let Err(error) = result {
                    eprintln!("Could not open {GALLERY_TITLE}: {error:#}");
                    std::process::exit(1);
                }
                #[cfg(feature = "frame-profile")]
                if frame_profile {
                    cx.update(|cx| frame_profile::capture(cx));
                }
                #[cfg(not(feature = "frame-profile"))]
                let _ = (cx, frame_profile);
            })
            .detach();
        });
}
