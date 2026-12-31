// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M466 front panel: the module's face as the XTM draws it (face.json, written by the XTM's
//! tools/plugin-faces.mjs from Compressor.WBSps.ca/web/M466.ts), its keys and knobs on this plugin's parameters.

use crate::plugin::{M466Params, Telemetry, SLOPES};
use nih_plug::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{Bind, Rack, Wiring};

static RACK: LazyLock<Rack> = LazyLock::new(|| Rack::new(include_str!("../face.json")));

pub fn default_state() -> Arc<EguiState> {
    let (w, h) = RACK.size(1.5);
    EguiState::from_size(w, h)
}

struct M466Wiring<'a> {
    p: &'a M466Params,
    t: &'a Telemetry,
}

impl Wiring for M466Wiring<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let p = self.p;
        Some(match key {
            "insert" => Bind::parameter(&p.insert),
            "comp" => Bind::parameter(&p.comp),
            "lim" => Bind::parameter(&p.lim),
            "de_ess" => Bind::parameter(&p.de_ess),
            "meter_vu" => Bind::parameter(&p.meter_vu),
            "sens_db" => Bind::parameter(&p.sens),
            "comp_thld_db" => Bind::parameter(&p.comp_thld),
            "comp_rls_s" => Bind::parameter(&p.comp_rls),
            "lim_thld_db" => Bind::parameter(&p.lim_thld),
            "lim_rls_s" => Bind::parameter(&p.lim_rls),
            "ds_hz" => Bind::parameter(&p.ds_freq),
            // the face turns the ratio, the parameter is its switch position
            "slope" => Bind::mapped(
                &p.slope,
                |i| SLOPES[(i.round() as usize).min(4)],
                |r| SLOPES.iter().enumerate().min_by(|a, b| (a.1 - r).abs().total_cmp(&(b.1 - r).abs())).map_or(1.0, |(i, _)| i as f32),
            ),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        let lit = |b: &AtomicBool| if b.load(Ordering::Relaxed) { 1.0 } else { 0.0 };
        let t = self.t;
        match name {
            "led6" => lit(&t.led6),
            "led12" => lit(&t.led12),
            "comp_led" => lit(&t.comp_led),
            "lim_led" => lit(&t.lim_led),
            _ => 0.0,
        }
    }
}

pub fn create(params: Arc<M466Params>, tel: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |ctx, _| wbs_panel::setup(ctx), move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            RACK.show(ui, setter, &M466Wiring { p: &params, t: &tel });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let p = M466Params::default();
        let t = Telemetry::default();
        let w = M466Wiring { p: &p, t: &t };
        for k in RACK.faces[0].keys() {
            assert!(w.bind(k).is_some(), "{k} has no parameter");
        }
    }
}
