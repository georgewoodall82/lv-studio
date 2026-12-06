use lvs_core::*;
use lvs_sim::*;
use serde_json::json;
fn main() {
    let mut eng = Engine::new();
    for k in registry::widget_defs().iter().map(|w| w.kind) {
        if matches!(k, "screen" | "tab" | "tile" | "list_button" | "list_text") { continue; }
        let mut p = templates::blank("t", 480, 320);
        let s = p.screens[0].id;
        let id = ops::add_widget(&mut p, s, k, None).unwrap();
        ops::patch_widget(&mut p, id, &json!({"size": ["content", "content"]})).unwrap();
        let spec = SceneSpec::from_project(&p, None, Some(s), false);
        let f = eng.render(&spec).unwrap();
        let r = f.rect_of(id).unwrap();
        println!("{:14} default: {:?}  logs={:?}", k, r.rect, f.info.logs);
    }
}
