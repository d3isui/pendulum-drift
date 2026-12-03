//! Pendulum Drift — a generative ambient polyphonic pendulum-wave music machine.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod audio_out;
mod brand;
mod drone;
mod dsp;
mod engine;
mod gfx;
mod instruments;
mod params;
mod sample;
mod scenes;
mod icons;
mod shell;
mod tabs;
mod theme;
mod ui_kit;
mod visuals;

use std::path::PathBuf;
use std::sync::Arc;

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/branding/app-icon-256.png"))
        .unwrap_or_default()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("pendulum-drift {}", brand::VERSION);
        return Ok(());
    }
    if args.iter().any(|a| a == "--list-instruments") {
        for k in params::InstrumentKind::ALL {
            if k != params::InstrumentKind::Sample {
                println!("{k:?}\t{}\t{}", k.natural_midi(), k.label());
            }
        }
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Pendulum Drift {} - {}\n", brand::VERSION, brand::TAGLINE);
        println!(
            "pendulum-drift [--preset FILE.json | --scene NAME]\n\
             pendulum-drift --render OUT.wav [--seconds N] [--preset FILE.json | --scene NAME] [--instrument NAME] [--sample FILE] [--drone-preset NAME] [--drone-sample FILE]\n\
             pendulum-drift --export-samples DIR   (one dry WAV per built-in instrument)\n\
             pendulum-drift --list-instruments\n\n\
             Without --render the graphical app starts."
        );
        return Ok(());
    }
    let preset = arg_value(&args, "--preset").map(|p| {
        let s = std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"))?;
        let mut params: params::Params = serde_json::from_str(&s).map_err(|e| format!("{p}: {e}"))?;
        params.sanitize();
        Ok::<_, String>(params)
    });
    let mut preset = match preset {
        Some(r) => Some(r?),
        None => None,
    };
    if let Some(name) = arg_value(&args, "--scene") {
        let all = scenes::scenes();
        let lname = name.to_lowercase();
        match all.iter().find(|(n, _)| n.to_lowercase().contains(&lname)) {
            Some((_, p)) => preset = Some(p.clone()),
            None => {
                let names: Vec<&str> = all.iter().map(|s| s.0).collect();
                return Err(format!("No scene matching '{name}'. Scenes: {}", names.join(", ")));
            }
        }
    }

    if let Some(name) = arg_value(&args, "--drone-preset") {
        let lname = name.to_lowercase();
        let all = scenes::drone_presets();
        let (_, f) = all
            .iter()
            .find(|(n, _)| n.to_lowercase().contains(&lname))
            .ok_or_else(|| {
                let names: Vec<&str> = all.iter().map(|d| d.0).collect();
                format!("No drone preset matching '{name}'. Presets: {}", names.join(", "))
            })?;
        let mut p = preset.unwrap_or_default();
        f(&mut p);
        p.drone_on = true;
        preset = Some(p);
    }
    if let Some(dir) = arg_value(&args, "--export-samples") {
        let files = audio_out::export_sample_pack(&PathBuf::from(&dir))?;
        for f in &files {
            println!("{}", f.display());
        }
        println!("Wrote {} samples to {dir}", files.len());
        return Ok(());
    }
    if let Some(name) = arg_value(&args, "--instrument") {
        let lname = name.to_lowercase().replace([' ', '-', '_'], "");
        let kind = params::InstrumentKind::ALL
            .iter()
            .copied()
            .find(|k| {
                format!("{k:?}").to_lowercase() == lname
                    || k.label().to_lowercase().replace([' ', '-', '_'], "").contains(&lname)
            })
            .ok_or_else(|| format!("No instrument matching '{name}'"))?;
        let mut p = preset.unwrap_or_default();
        p.instrument = kind;
        let e = engine::Engine::default_envelope(kind);
        p.attack = e[0];
        p.decay = e[1];
        p.sustain = e[2];
        p.release = e[3];
        p.note_length = e[4];
        preset = Some(p);
    }
    if let Some(out) = arg_value(&args, "--render") {
        let mut p = preset.unwrap_or_default();
        let secs: f32 = arg_value(&args, "--seconds")
            .and_then(|s| s.parse().ok())
            .unwrap_or(p.cycle_seconds() as f32);
        let sample = match arg_value(&args, "--sample").or(p.sample_path.clone()) {
            Some(path) => {
                let s = sample::load_sample(&PathBuf::from(&path))?;
                if p.instrument != params::InstrumentKind::Sample {
                    p.instrument = params::InstrumentKind::Sample;
                }
                if let Some((m, _)) = sample::detect_pitch(&s) {
                    p.sample_root = m;
                }
                Some(Arc::new(s))
            }
            None => None,
        };
        let drone_sample = match arg_value(&args, "--drone-sample").or(p.drone_sample_path.clone()) {
            Some(path) => {
                let s = sample::load_sample_max(&PathBuf::from(&path), sample::DRONE_MAX_SECONDS)?;
                if arg_value(&args, "--drone-sample").is_some() {
                    p.drone_timbre = params::DroneTimbre::Sample;
                    match sample::detect_pitch(&s) {
                        Some((m, _)) => {
                            p.drone_sample_root = m;
                            p.drone_sample_pitched = true;
                        }
                        None => p.drone_sample_pitched = false,
                    }
                }
                Some(Arc::new(s))
            }
            None => None,
        };
        let t = std::time::Instant::now();
        audio_out::render_wav(&PathBuf::from(&out), p, sample, drone_sample, secs, None)?;
        println!("Rendered {secs:.1} s to {out} in {:.1} s", t.elapsed().as_secs_f32());
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pendulum Drift")
            .with_app_id("pendulum-drift")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([760.0, 480.0])
            .with_icon(Arc::new(app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Pendulum Drift",
        options,
        Box::new(move |cc| Ok(Box::new(app::PendulumApp::new(cc, preset)))),
    )
    .map_err(|e| e.to_string())
}
