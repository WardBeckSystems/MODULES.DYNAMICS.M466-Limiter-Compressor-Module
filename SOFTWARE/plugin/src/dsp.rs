// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M466 Compressor - Limiter signal path, free of any plugin framework (the Audio Tap uses this alone).
//!
//! Ported from the WBS VST suite (2030.env/vst/M466_Compressor_Limiter): a peak detector on all channels
//! (linked), SENS ahead of it, a compressor (10 ms attack, slope 1.5 … 10:1) and a 50:1 limiter (50 µs
//! attack) in series on one gain element, and a de-esser that band-passes the detector (DS-NG 1 … 8 kHz)
//! and halves the compressor release, as the WBS manual describes. Panel dB are dBFS + 20 (0 on the
//! panel = −20 dBFS, the console's nominal level).
//!
//! KEY (external side chain, XTM.WBSps.ca#133, the DSP audit of 2026-12-13: "a music bed compressed by the
//! presenter's voice; a compressor keyed from a clean feed"): `process_keyed` takes a KEY, and the detector listens
//! to it (after SENS, through the de-esser band when D S is in) in place of the programme, as the M467's KEY. The gain
//! element still works on the programme. No KEY (an empty slice): the programme itself, as `process`.

/// Every control on the front panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// INS: insert in (out = hard bypass)
    pub insert: bool,
    /// COMP: compressor in
    pub comp: bool,
    /// LIM: limiter in
    pub lim: bool,
    /// D S: de-esser in
    pub de_ess: bool,
    /// GR / VU: the meter shows gain reduction (false) or output level (true)
    pub meter_vu: bool,
    /// SENS: −8 … +10 dB ahead of the detector and the gain element
    pub sens_db: f32,
    /// COMP THLD: −20 … 0 dB (panel)
    pub comp_thld_db: f32,
    /// SLOPE: 1.5 … 10 (:1)
    pub slope: f32,
    /// RLS (compressor): 0.1 … 5 s
    pub comp_rls_s: f32,
    /// LIMIT THLD: 0 … +20 dB (panel)
    pub lim_thld_db: f32,
    /// RLS (limiter): 0.1 … 5 s
    pub lim_rls_s: f32,
    /// Deep settings (not on the panel; the XTM's, user 2026-12-04: "the deep deep settings of the … compressor"):
    /// the compressor's attack, 0.1 … 100 ms (the panel's fixed 10 ms by default)
    pub comp_att_ms: f32,
    /// the compressor's knee, 0 … 20 dB wide round its threshold (0: the panel's hard knee)
    pub knee_db: f32,
    /// DS-NG: de-esser centre, 1 … 8 kHz
    pub ds_hz: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            insert: true,
            comp: true,
            lim: true,
            de_ess: false,
            meter_vu: false,
            sens_db: 0.0,
            comp_thld_db: -10.0,
            slope: 2.0,
            comp_rls_s: 0.5,
            lim_thld_db: 12.0,
            lim_rls_s: 0.5,
            comp_att_ms: 10.0,
            knee_db: 0.0,
            ds_hz: 4000.0,
        }
    }
}

/// What the panel shows: the LEDs and the meter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meters {
    pub comp_gr_db: f32,
    pub lim_gr_db: f32,
    /// LIMIT 6 / 12: the limiter is taking 6 / 12 dB or more
    pub led6: bool,
    pub led12: bool,
    /// COMP LED: the compressor is working (≥ 1 dB)
    pub comp_led: bool,
    /// LIM LED: the limiter is working (≥ 1 dB)
    pub lim_led: bool,
    /// Output peak of the last block, dBFS
    pub out_dbfs: f32,
}

/// The M466 itself.
pub struct M466 {
    rate: f32,
    s: Settings,
    comp_env: f32,
    lim_env: f32,
    // de-esser band-pass (RBJ, Q 1.8) on the detector
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
    pub meters: Meters,
}

impl M466 {
    pub fn new(sample_rate: f32) -> Self {
        let mut m = M466 { rate: sample_rate, s: Settings::default(), comp_env: 0.0, lim_env: 0.0, b: [0.0; 3], a: [0.0; 2], x: [0.0; 2], y: [0.0; 2], meters: Meters::default() };
        m.update_filter();
        m
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.rate = sample_rate;
        self.reset();
        self.update_filter();
    }

    pub fn reset(&mut self) {
        self.comp_env = 0.0;
        self.lim_env = 0.0;
        self.x = [0.0; 2];
        self.y = [0.0; 2];
        self.meters = Meters::default();
    }

    pub fn settings(&self) -> Settings {
        self.s
    }

    pub fn set(&mut self, s: Settings) {
        let refilter = s.ds_hz != self.s.ds_hz;
        self.s = s;
        if refilter {
            self.update_filter();
        }
    }

    fn update_filter(&mut self) {
        let w = std::f32::consts::TAU * self.s.ds_hz.clamp(800.0, 8000.0).min(self.rate * 0.45) / self.rate;
        let alpha = w.sin() / (2.0 * 1.8);
        let a0 = 1.0 + alpha;
        self.b = [alpha / a0, 0.0, -alpha / a0];
        self.a = [-2.0 * w.cos() / a0, (1.0 - alpha) / a0];
    }

    /// Process planar channels in place (all channels share one detector, as the module's stereo link).
    pub fn process(&mut self, chans: &mut [&mut [f32]]) {
        self.process_keyed(chans, &[]);
    }

    /// Process planar channels in place with a KEY: the detector hears the KEY's channels (linked, the loudest),
    /// the gain element works on `chans`. An empty `key` is the programme itself. A KEY shorter than the block is
    /// silent past its end.
    ///
    /// Why: a ducker (a music bed down under a voice) and a compressor keyed from a clean feed (XTM#133).
    pub fn process_keyed(&mut self, chans: &mut [&mut [f32]], key: &[&[f32]]) {
        let frames = chans.iter().map(|c| c.len()).min().unwrap_or(0);
        if frames == 0 {
            return;
        }
        let s = self.s;
        if !s.insert {
            let peak = chans.iter().flat_map(|c| c.iter()).fold(0.0f32, |m, v| m.max(v.abs()));
            self.meters = Meters { out_dbfs: db(peak), ..Meters::default() };
            return;
        }
        let sens = 10f32.powf(s.sens_db / 20.0);
        let coef = |sec: f32| 1.0 - (-1.0 / (sec.max(1e-6) * self.rate)).exp();
        let comp_att = coef(s.comp_att_ms.clamp(0.1, 100.0) / 1000.0);
        let knee = s.knee_db.clamp(0.0, 20.0);
        let comp_rls = coef(if s.de_ess { s.comp_rls_s * 0.5 } else { s.comp_rls_s });
        let lim_att = coef(0.000_05);
        let lim_rls = coef(s.lim_rls_s);
        let slope = s.slope.max(1.0);
        let (mut max_c, mut max_l, mut peak_out) = (0.0f32, 0.0f32, 0.0f32);

        for i in 0..frames {
            let mut det = 0.0f32;
            if key.is_empty() {
                for c in chans.iter() {
                    det = det.max((c[i] * sens).abs());
                }
            } else {
                for k in key {
                    det = det.max((k.get(i).copied().unwrap_or(0.0) * sens).abs());
                }
            }
            if s.de_ess {
                let bp = self.b[0] * det + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
                self.x = [det, self.x[0]];
                self.y = [bp, self.y[0]];
                det = bp.abs() * 2.5; // lift the sibilance so it drives the detector
            }
            let in_db = if det > 1e-5 { 20.0 * det.log10() + 20.0 } else { -40.0 };

            // the gain the compressor wants off: none below the knee, the slope's above it, a curve between
            let over = in_db - s.comp_thld_db;
            let tc = if !s.comp || over <= -knee / 2.0 {
                0.0
            } else if over >= knee / 2.0 {
                over * (1.0 - 1.0 / slope)
            } else {
                (over + knee / 2.0).powi(2) / (2.0 * knee) * (1.0 - 1.0 / slope)
            };
            self.comp_env += if tc > self.comp_env { comp_att } else { comp_rls } * (tc - self.comp_env);
            // in series: the limiter hears what the compressor leaves (its gain reduction taken off), so the two
            // never add up to more than the louder of them asks; summed on the input as before, a hot input was
            // reduced twice and came out quieter the louder it went (found 2026-12-04, the XTM's deep settings)
            let after_comp = in_db - self.comp_env;
            let tl = if s.lim && after_comp > s.lim_thld_db { (after_comp - s.lim_thld_db) * (1.0 - 1.0 / 50.0) } else { 0.0 };
            self.lim_env += if tl > self.lim_env { lim_att } else { lim_rls } * (tl - self.lim_env);

            max_c = max_c.max(self.comp_env);
            max_l = max_l.max(self.lim_env);
            let g = 10f32.powf(-(self.comp_env + self.lim_env) / 20.0) * sens;
            for c in chans.iter_mut() {
                c[i] *= g;
                peak_out = peak_out.max(c[i].abs());
            }
        }
        if !self.comp_env.is_finite() || !self.lim_env.is_finite() {
            self.reset();
        }
        self.meters = Meters {
            comp_gr_db: max_c,
            lim_gr_db: max_l,
            led6: max_l >= 6.0,
            led12: max_l >= 12.0,
            comp_led: max_c >= 1.0,
            lim_led: max_l >= 1.0,
            out_dbfs: db(peak_out),
        };
    }
}

fn db(lin: f32) -> f32 {
    if lin > 1e-6 {
        20.0 * lin.log10()
    } else {
        -120.0
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)] // each test changes a setting or two of the defaults
mod tests {
    use super::*;

    fn sine(db_fs: f32, hz: f32, n: usize) -> Vec<f32> {
        let a = 10f32.powf(db_fs / 20.0);
        (0..n).map(|i| a * (std::f32::consts::TAU * hz * i as f32 / 48000.0).sin()).collect()
    }

    fn peak(v: &[f32]) -> f32 {
        v.iter().fold(0.0f32, |m, x| m.max(x.abs()))
    }

    #[test]
    fn quiet_signal_passes_untouched() {
        let mut m = M466::new(48000.0);
        let mut l = sine(-40.0, 1000.0, 48000);
        let before = peak(&l);
        m.process(&mut [&mut l[..]]);
        assert!((peak(&l) / before - 1.0).abs() < 1e-3);
        assert_eq!(m.meters.comp_gr_db, 0.0);
    }

    #[test]
    fn hot_signal_is_limited_and_lights_the_leds() {
        let mut m = M466::new(48000.0);
        let mut s = Settings::default();
        s.comp = false;
        s.lim_thld_db = 0.0; // limit at −20 dBFS
        m.set(s);
        let mut l = sine(-2.0, 1000.0, 48000); // 18 dB over
        m.process(&mut [&mut l[..]]);
        let tail = peak(&l[40000..]);
        assert!(20.0 * tail.log10() < -18.0, "limited to about −20 dBFS, got {}", 20.0 * tail.log10());
        assert!(m.meters.led6 && m.meters.led12);
    }

    #[test]
    fn compressor_follows_its_slope() {
        let mut m = M466::new(48000.0);
        let mut s = Settings::default();
        s.lim = false;
        s.comp_thld_db = -10.0; // −30 dBFS
        s.slope = 2.0;
        m.set(s);
        let mut l = sine(-10.0, 1000.0, 96000); // 20 dB over → 10 dB of reduction at 2:1
        m.process(&mut [&mut l[..]]);
        let out = 20.0 * peak(&l[90000..]).log10();
        assert!((out - (-20.0)).abs() < 1.0, "expected about −20 dBFS, got {out}");
    }

    #[test]
    fn insert_out_is_a_true_bypass() {
        let mut m = M466::new(48000.0);
        let mut s = Settings::default();
        s.insert = false;
        m.set(s);
        let mut l = sine(0.0, 1000.0, 4800);
        let orig = l.clone();
        m.process(&mut [&mut l[..]]);
        assert_eq!(l, orig);
    }

    #[test]
    fn louder_in_is_never_quieter_out() {
        // COMP and LIM both in, the limiter's threshold above the compressor's: every step up in is a step up (or
        // level) out, never down
        let mut s = Settings::default();
        s.sens_db = 8.0;
        s.comp_thld_db = -17.0;
        s.slope = 4.8;
        s.lim_thld_db = 9.5;
        let mut last = f32::NEG_INFINITY;
        for db_in in [-48.0, -36.0, -24.0, -18.0, -12.0, -6.0, 0.0] {
            let mut m = M466::new(48000.0);
            m.set(s);
            let mut l = sine(db_in, 1000.0, 48000);
            let mut r = l.clone();
            m.process(&mut [&mut l[..], &mut r[..]]);
            let out = 20.0 * peak(&l[40000..]).log10();
            assert!(out >= last - 0.2, "{db_in} dBFS in: {out:.1} out, below the {last:.1} of the step before");
            last = out;
        }
    }

    #[test]
    fn a_key_compresses_a_steady_tone_only_while_it_has_level() {
        // XTM#133, known answer: a steady −30 dBFS tone (10 dB under COMP THLD −20 dBFS: untouched alone), keyed by
        // a −10 dBFS tone (10 dB over, 2:1: 5 dB of reduction). Key on: the tone comes out 5 dB down. Key silent:
        // back to unity after the release. No key: as `process`.
        let mut s = Settings::default();
        s.lim = false;
        s.comp_thld_db = 0.0; // −20 dBFS
        s.slope = 2.0;
        s.comp_rls_s = 0.1;
        let n = 48000;
        let tone = sine(-30.0, 1000.0, n);
        let hot = sine(-10.0, 700.0, n);
        let quiet = vec![0.0f32; n];
        let mut m = M466::new(48000.0);
        m.set(s);
        let mut l = tone.clone();
        m.process_keyed(&mut [&mut l[..]], &[&hot[..]]);
        let gr = 20.0 * (peak(&tone[40000..]) / peak(&l[40000..])).log10();
        // within 1 dB, as compressor_follows_its_slope: the peak detector rides the sine's cycle (4.3 dB here)
        assert!((gr - 5.0).abs() < 1.0, "keyed: about 5 dB down, got {gr:.2}");
        assert!(m.meters.comp_led);
        let mut l = tone.clone();
        m.process_keyed(&mut [&mut l[..]], &[&quiet[..]]);
        let gr = 20.0 * (peak(&tone[40000..]) / peak(&l[40000..])).log10();
        assert!(gr.abs() < 0.05, "key silent: the tone back at unity, got {gr:.3}");
        let mut l = tone.clone();
        m.process_keyed(&mut [&mut l[..]], &[&quiet[..]]);
        assert!(!m.meters.comp_led, "a whole block with a silent key: the COMP lamp out");
        let (mut a, mut b) = (tone.clone(), tone.clone());
        let (mut p, mut q) = (M466::new(48000.0), M466::new(48000.0));
        p.set(s);
        q.set(s);
        p.process(&mut [&mut a[..]]);
        q.process_keyed(&mut [&mut b[..]], &[]);
        assert_eq!(a, b, "no key: the programme itself");
    }
}
