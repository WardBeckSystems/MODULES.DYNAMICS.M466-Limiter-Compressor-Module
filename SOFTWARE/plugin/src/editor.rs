// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M466 front panel: the module's face as the XTM (Ward-Beck XTM console) draws it (face.json, written by the XTM's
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
    let (width, height) = RACK.size(1.5);
    EguiState::from_size(width, height)
}

struct M466Wiring<'a> {
    parameters: &'a M466Params,
    telemetry: &'a Telemetry,
}

impl Wiring for M466Wiring<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let parameters = self.parameters;
        Some(match key {
            "insert" => Bind::parameter(&parameters.insert),
            "comp" => Bind::parameter(&parameters.compressor),
            "lim" => Bind::parameter(&parameters.limiter),
            "de_ess" => Bind::parameter(&parameters.de_esser),
            "meter_vu" => Bind::parameter(&parameters.meter_vu),
            "sens_db" => Bind::parameter(&parameters.sens),
            "comp_thld_db" => Bind::parameter(&parameters.compressor_threshold),
            "comp_rls_s" => Bind::parameter(&parameters.compressor_release),
            "lim_thld_db" => Bind::parameter(&parameters.limiter_threshold),
            "lim_rls_s" => Bind::parameter(&parameters.limiter_release),
            "ds_hz" => Bind::parameter(&parameters.de_esser_frequency),
            // the face turns the ratio, the parameter is its switch position
            "slope" => Bind::mapped(
                &parameters.slope,
                |position| SLOPES[(position.round() as usize).min(4)],
                |ratio| SLOPES.iter().enumerate().min_by(|first, second| (first.1 - ratio).abs().total_cmp(&(second.1 - ratio).abs())).map_or(1.0, |(position, _)| position as f32),
            ),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        let lit = |lamp: &AtomicBool| if lamp.load(Ordering::Relaxed) { 1.0 } else { 0.0 };
        let telemetry = self.telemetry;
        match name {
            "led6" => lit(&telemetry.led6),
            "led12" => lit(&telemetry.led12),
            "comp_led" => lit(&telemetry.compressor_led),
            "lim_led" => lit(&telemetry.limiter_led),
            _ => 0.0,
        }
    }
}

pub fn create(params: Arc<M466Params>, telemetry: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |context, _| wbs_panel::setup(context), move |context, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(context, |ui| {
            RACK.show(ui, setter, &M466Wiring { parameters: &params, telemetry: &telemetry });
        });
        context.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let parameters = M466Params::default();
        let telemetry = Telemetry::default();
        let wiring = M466Wiring { parameters: &parameters, telemetry: &telemetry };
        for key in RACK.faces[0].keys() {
            assert!(wiring.bind(key).is_some(), "{key} has no parameter");
        }
    }
}
