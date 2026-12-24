//! Pictures of components for the library's hover tips: the component is put alone on a copy of the screen being
//! designed, rendered by real LVGL and cut out. On the desktop a second worker process does it, so a picture never
//! delays the canvas preview.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{self, Sender};

use eframe::egui;
use lvs_core::model::{Id, Project};
use lvs_core::ops;
use lvs_sim::{SceneSpec, Sim};

/// Room kept around the component, for shadows and outlines.
const MARGIN: i32 = 8;

/// The scene that shows `component` alone, and the id of the instance in it.
fn scene(project: &Project, component: &str, screen: Option<Id>) -> Option<(Project, Id)> {
    let mut p = project.clone();
    let mut host = screen.and_then(|id| p.screens.iter().find(|s| s.id == id && !s.shared_layer)).or_else(|| p.screens.first())?.clone();
    host.children.clear();
    host.events.clear();
    host.bindings.clear();
    host.layout = Default::default();
    host.style_refs.clear();
    // no padding, so the instance sits exactly where it is put
    host.styles.entry("main".into()).or_default().insert("pad_all".into(), 0.into());
    let host_id = host.id;
    p.screens = vec![host];
    p.animations.clear();
    let id = ops::instantiate_component(&mut p, host_id, component, None).ok()?;
    let w = p.find_mut(id)?;
    (w.x, w.y, w.align) = (MARGIN, MARGIN, "top_left".into());
    Some((p, id))
}

/// An RGBA picture: the part of the rendered screen around the instance.
struct Picture {
    size: [usize; 2],
    rgba: Vec<u8>,
}

fn render(sim: &Sim, spec: SceneSpec, instance: Id) -> Result<Picture, String> {
    let frame = sim.render(spec)?;
    let rect = frame.rect_of(instance).ok_or("the component could not be drawn")?.rect;
    let (w, h) = (frame.info.width as i32, frame.info.height as i32);
    let (x0, y0) = ((rect.x - MARGIN).clamp(0, w), (rect.y - MARGIN).clamp(0, h));
    let (x1, y1) = ((rect.x + rect.w + MARGIN).clamp(x0, w), (rect.y + rect.h + MARGIN).clamp(y0, h));
    if x1 == x0 || y1 == y0 {
        return Err("the component has no size".into());
    }
    let mut rgba = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    for y in y0..y1 {
        let from = ((y * w + x0) * 4) as usize;
        rgba.extend_from_slice(&frame.rgba[from..from + ((x1 - x0) * 4) as usize]);
    }
    Ok(Picture { size: [(x1 - x0) as usize, (y1 - y0) as usize], rgba })
}

#[derive(Clone)]
pub enum Thumb {
    Drawing,
    Ready(egui::TextureHandle),
    Failed(String),
}

type Done = Arc<Mutex<Vec<(String, Result<Picture, String>)>>>;

struct Entry {
    revision: u64,
    screen: Option<Id>,
    thumb: Thumb,
}

#[derive(Default)]
pub struct Thumbs {
    entries: HashMap<String, Entry>,
    done: Done,
    #[cfg(not(target_arch = "wasm32"))]
    tx: Option<Sender<(String, Box<SceneSpec>, Id)>>,
}

impl Thumbs {
    #[cfg(not(target_arch = "wasm32"))]
    fn submit(&mut self, ctx: &egui::Context, name: String, spec: SceneSpec, instance: Id) {
        // the thread and its worker process start the first time a picture is wanted
        let done = self.done.clone();
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<(String, Box<SceneSpec>, Id)>();
            let (ctx, sim) = (ctx.clone(), Sim::current_exe());
            std::thread::spawn(move || {
                while let Ok((name, spec, instance)) = rx.recv() {
                    let picture = render(&sim, *spec, instance);
                    done.lock().unwrap().push((name, picture));
                    ctx.request_repaint();
                }
            });
            tx
        });
        let _ = tx.send((name, Box::new(spec), instance));
    }

    #[cfg(target_arch = "wasm32")]
    fn submit(&mut self, ctx: &egui::Context, name: String, spec: SceneSpec, instance: Id) {
        let picture = render(&Sim::current_exe(), spec, instance);
        self.done.lock().unwrap().push((name, picture));
        ctx.request_repaint();
    }

    /// The picture of `component` as the project is now. It is drawn in the background the first time it is asked
    /// for and after each edit; meanwhile the previous picture, if any, is returned.
    pub fn get(&mut self, ctx: &egui::Context, project: &Project, dir: Option<&std::path::Path>, revision: u64, screen: Option<Id>, component: &str) -> Thumb {
        for (name, picture) in std::mem::take(&mut *self.done.lock().unwrap()) {
            if let Some(e) = self.entries.get_mut(&name) {
                e.thumb = match picture {
                    Ok(p) => {
                        let img = egui::ColorImage::from_rgba_unmultiplied(p.size, &p.rgba);
                        Thumb::Ready(ctx.load_texture(format!("component-{name}"), img, egui::TextureOptions::LINEAR))
                    }
                    Err(e) => Thumb::Failed(e),
                };
            }
        }
        let current = self.entries.get(component).is_some_and(|e| e.revision == revision && e.screen == screen);
        if !current {
            let previous = self.entries.remove(component).map(|e| e.thumb);
            let thumb = previous.unwrap_or(Thumb::Drawing);
            self.entries.insert(component.to_string(), Entry { revision, screen, thumb });
            match scene(project, component, screen) {
                Some((p, instance)) => {
                    let spec = SceneSpec::from_project(&p, dir, p.screens.first().map(|s| s.id), false);
                    self.submit(ctx, component.to_string(), spec, instance);
                }
                None => {
                    self.entries.get_mut(component).unwrap().thumb = Thumb::Failed("the component could not be drawn".into());
                }
            }
        }
        self.entries[component].thumb.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_scene_holds_only_the_component() {
        let mut p = Project::new("t", 320, 240);
        let screen = ops::add_screen(&mut p, Some("main")).unwrap();
        let card = ops::add_widget(&mut p, screen, "container", None).unwrap();
        ops::add_widget(&mut p, card, "label", None).unwrap();
        ops::add_widget(&mut p, screen, "button", None).unwrap();
        ops::make_component(&mut p, card, "card").unwrap();
        p.find_mut(screen).unwrap().styles.entry("main".into()).or_default().insert("bg_color".into(), json!("#102030"));
        let (scene, id) = scene(&p, "card", Some(screen)).unwrap();
        assert_eq!(scene.screens.len(), 1);
        assert_eq!(scene.screens[0].children.len(), 1);
        let w = scene.find(id).unwrap();
        assert_eq!((w.x, w.y, w.component.as_deref()), (MARGIN, MARGIN, Some("card")));
        assert_eq!(scene.screens[0].styles["main"]["bg_color"], json!("#102030"), "the screen's background is kept");
    }
}
