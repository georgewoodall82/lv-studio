use lvs_core::templates;
use lvs_sim::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let project = if let Some(p) = args.get(1) {
        lvs_core::Project::from_json(&std::fs::read_to_string(p).unwrap()).unwrap()
    } else {
        templates::thermostat()
    };
    let mut eng = Engine::new();
    for (i, s) in project.screens.iter().enumerate() {
        let spec = SceneSpec::from_project(&project, None, Some(s.id), false);
        let t = std::time::Instant::now();
        match eng.render(&spec) {
            Ok(f) => {
                println!("screen {} rendered in {:?}: {} rects, logs: {:?}", s.name, t.elapsed(), f.info.rects.len(), f.info.logs);
                std::fs::write(format!("/tmp/lvs_{}_{}.png", i, s.name), f.to_png()).unwrap();
            }
            Err(e) => println!("ERR {e}"),
        }
    }
}
