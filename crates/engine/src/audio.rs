//! The sound track: every prayer laid end to end with its pauses, then brought
//! to a normal listening level. Each scene's sound is padded to a whole number
//! of video frames, so sound and picture can never drift apart.

use crate::error::{Error, Result};
use crate::plan::{Plan, SceneKind, BELL_LEAD, CLICK_LEAD, MOVE_HOLD};
use crate::speech::{write_pcm, Clip, PartKind, Script, SR};
use crate::tools;
use std::path::{Path, PathBuf};

/// The quiet between the leader's half of a prayer and the answer.
const TURN_GAP: f32 = 0.12;
const TARGET_LUFS: f64 = -17.0;
const PEAK_DB: f64 = -1.5;

/// How long the bell sounds, all told, fading to nothing.
const BELL_SECONDS: f32 = 8.0;
/// How loud the bell is against the voice: its first two seconds, measured
/// the same way as the voice, come out this much softer. 0.6 is about 4 dB.
const BELL_UNDER_VOICE: f32 = 0.6;
/// With no voice to measure against, the bell is this loud (about -26 dBFS).
const BELL_ALONE_RMS: f32 = 0.05;

/// A soft bell, made here rather than recorded, so it costs nothing and sounds
/// the same every time. A struck bell is a few tones that do not sit in tune
/// with each other, each dying away at its own speed: the low one longest. Two
/// tones a hair apart make the slow shimmer of a real bell. Returned at full
/// scale; `place_bells` sets how loud it is.
pub fn bell_tone() -> Vec<f32> {
    // (how many times the lowest tone, how loud, how many seconds to fall to about a third)
    const PARTIALS: [(f32, f32, f32); 6] = [(1.0, 1.0, 2.6), (1.0018, 0.55, 2.4), (2.0, 0.22, 1.3), (2.76, 0.18, 0.9), (4.07, 0.07, 0.5), (5.4, 0.035, 0.35)];
    const LOWEST: f32 = 440.0;
    let n = (BELL_SECONDS * SR as f32) as usize;
    let attack = (0.006 * SR as f32) as usize;
    let tail = (1.2 * SR as f32) as usize;
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let tone: f32 = PARTIALS.iter().map(|(ratio, amp, decay)| amp * (-t / decay).exp() * (std::f32::consts::TAU * LOWEST * ratio * t).sin()).sum();
            // A soft start, so it is struck with something soft, and a soft end.
            let rise = if i < attack { 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / attack as f32).cos() } else { 1.0 };
            let fall = if i + tail > n { (n - i) as f32 / tail as f32 } else { 1.0 };
            tone * rise * fall
        })
        .collect();
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    out.iter_mut().for_each(|s| *s /= peak);
    out
}

fn rms(samples: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = samples.fold((0.0f64, 0usize), |(s, c), x| (s + (x as f64) * (x as f64), c + 1));
    if count == 0 {
        0.0
    } else {
        (sum / count as f64).sqrt() as f32
    }
}

/// How loud the click is against the voice, measured over its first 30
/// milliseconds the same way as the voice. Soft: well under the words.
const CLICK_UNDER_VOICE: f32 = 0.45;
/// With no voice to measure against, the click is this loud.
const CLICK_ALONE_RMS: f32 = 0.04;

/// A soft click, like a wooden bead touching the next one: when it is time to
/// move your fingers. Made here, so it costs nothing. A few short tones that
/// die away within a tenth of a second. Returned at full scale.
pub fn click_tone() -> Vec<f32> {
    // (pitch, how loud, how many seconds to fall to about a third)
    const PARTIALS: [(f32, f32, f32); 3] = [(900.0, 0.7, 0.016), (1750.0, 1.0, 0.010), (2900.0, 0.45, 0.006)];
    let n = (0.12 * SR as f32) as usize;
    let attack = (0.0015 * SR as f32) as usize;
    let mut out: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / SR as f32;
            let tone: f32 = PARTIALS.iter().map(|(hz, amp, decay)| amp * (-t / decay).exp() * (std::f32::consts::TAU * hz * t).sin()).sum();
            let rise = if i < attack { 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / attack as f32).cos() } else { 1.0 };
            tone * rise
        })
        .collect();
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    out.iter_mut().for_each(|s| *s /= peak);
    out
}

/// Mix the bell in at each mark, a little softer than the voice around it.
fn place_bells(samples: &mut Vec<i16>, marks: &[usize]) {
    mix_in(samples, marks, &bell_tone(), 2.0, BELL_UNDER_VOICE, BELL_ALONE_RMS);
}

/// Mix the click in at each mark, well under the voice.
fn place_clicks(samples: &mut Vec<i16>, marks: &[usize]) {
    mix_in(samples, marks, &click_tone(), 0.03, CLICK_UNDER_VOICE, CLICK_ALONE_RMS);
}

/// Mix `tone` in at each mark. Its first `head` seconds are made `under` times
/// as loud as the voice, measured where the voice speaks, or `alone` loud when
/// there is no voice.
fn mix_in(samples: &mut Vec<i16>, marks: &[usize], tone: &[f32], head: f32, under: f32, alone: f32) {
    if marks.is_empty() {
        return;
    }
    // The voice's level, measured only where it speaks.
    let voice = rms(samples.iter().filter(|s| s.unsigned_abs() > 300).map(|s| *s as f32 / i16::MAX as f32));
    let target = if voice > 0.0 { voice * under } else { alone };
    let head = rms(tone.iter().take((head * SR as f32) as usize).copied()).max(1e-6);
    let gain = target / head;
    for &at in marks {
        if samples.len() < at + tone.len() {
            samples.resize(at + tone.len(), 0);
        }
        for (k, s) in tone.iter().enumerate() {
            let mixed = samples[at + k] as f32 + s * gain * i16::MAX as f32;
            samples[at + k] = mixed.round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneTiming {
    pub start_frame: u64,
    pub frames: u64,
    /// When each line starts, in seconds from the start of the scene.
    pub line_starts: Vec<f32>,
    /// When the mystery is named: start and end, in seconds from the start of the scene.
    pub announce: Option<(f32, f32)>,
    /// When the prayer itself is said.
    pub prayer: Option<(f32, f32)>,
    /// When it is time to move to the next bead, in seconds from the start of
    /// the scene. The click sounds here and the move is shown from here on.
    pub move_at: Option<f32>,
    /// When the voice says where to move: start and end.
    pub move_said: Option<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct Timeline {
    pub fps: u32,
    pub scenes: Vec<SceneTiming>,
    pub samples: Vec<i16>,
    /// False when the whole track is silence.
    pub has_sound: bool,
}

impl Timeline {
    pub fn frames(&self) -> u64 {
        self.scenes.last().map(|s| s.start_frame + s.frames).unwrap_or(0)
    }
    pub fn seconds(&self) -> f32 {
        self.frames() as f32 / self.fps as f32
    }
    pub fn start(&self, scene: usize) -> f32 {
        self.scenes[scene].start_frame as f32 / self.fps as f32
    }
}

fn silence(buf: &mut Vec<i16>, seconds: f32) {
    buf.resize(buf.len() + (seconds.max(0.0) * SR as f32).round() as usize, 0);
}

fn now(buf: &[i16]) -> f32 {
    buf.len() as f32 / SR as f32
}

/// A number from -1 to 1 for each scene. It looks like chance and is not: the
/// same scene always gets the same number, so a video comes out the same twice.
fn sway(scene: usize) -> f32 {
    let mut x = (scene as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u64 << 23) as f32 - 1.0
}

pub fn assemble(plan: &Plan, script: &Script, clips: &[Clip]) -> Timeline {
    let fps = plan.stage.fps as u64;
    let mut samples: Vec<i16> = Vec::new();
    let mut scenes: Vec<SceneTiming> = Vec::with_capacity(plan.scenes.len());
    let mut frame: u64 = 0;
    let mut has_sound = false;
    // Where a bell rings, as a place in the whole sound track. Mixed in at the
    // end, once the voice's level is known.
    let mut bells: Vec<usize> = Vec::new();
    // Where a click says it is time to move to the next bead.
    let mut clicks: Vec<usize> = Vec::new();

    for (i, scene) in plan.scenes.iter().enumerate() {
        let mut buf: Vec<i16> = Vec::new();
        let mut timing = SceneTiming { start_frame: frame, ..Default::default() };
        let parts = script.scenes.get(i).map(Vec::as_slice).unwrap_or(&[]);
        if scene.kind == SceneKind::Prayer && scene.bell {
            bells.push(samples.len());
            silence(&mut buf, BELL_LEAD);
        }
        if scene.kind != SceneKind::Prayer {
            silence(&mut buf, scene.seconds);
        } else if parts.is_empty() && scene.lines.is_empty() {
            // A time of silence, and nothing else.
            silence(&mut buf, scene.silence);
        } else if parts.is_empty() {
            // No voice here. The bead waits long enough to read the words.
            let per_line = scene.pace.seconds_per_line;
            let first = now(&buf);
            timing.line_starts = (0..scene.lines.len()).map(|k| first + k as f32 * per_line).collect();
            silence(&mut buf, (scene.lines.len() as f32 * per_line).max(scene.pace.min_seconds));
            silence(&mut buf, scene.silence);
        } else {
            silence(&mut buf, scene.pace.before);
            timing.line_starts = vec![0.0; scene.lines.len()];
            let mut said_prayer = false;
            // The lines the voice has reached. A line it skips, like "(names)", is
            // shown while the voice waits there for you.
            let mut reached = 0;
            let wait_at = |buf: &mut Vec<i16>, line_starts: &mut Vec<f32>, from: usize, to: usize| -> f32 {
                let mut pause = 0.0;
                for k in from..to.min(scene.lines.len()) {
                    line_starts[k] = now(buf);
                    pause += crate::prayers::unsaid(&scene.lines[k]).unwrap_or(0.0);
                }
                pause
            };
            for part in parts {
                let clip = &clips[part.clip];
                match part.kind {
                    PartKind::Announce => {
                        let start = now(&buf);
                        buf.extend_from_slice(&clip.samples);
                        has_sound = true;
                        timing.announce = Some((start, now(&buf)));
                        silence(&mut buf, scene.pace.announce_gap + scene.pace.think);
                    }
                    PartKind::Prayer => {
                        let pause = wait_at(&mut buf, &mut timing.line_starts, reached, part.first_line);
                        if pause > 0.0 {
                            silence(&mut buf, pause);
                        } else if said_prayer {
                            silence(&mut buf, TURN_GAP);
                        }
                        reached = part.first_line + clip.line_starts.len();
                        let start = now(&buf);
                        for (k, t) in clip.line_starts.iter().enumerate() {
                            if let Some(slot) = timing.line_starts.get_mut(part.first_line + k) {
                                *slot = start + t;
                            }
                        }
                        if scene.muted {
                            // The voice has dropped out. The bead keeps the time the prayer takes.
                            buf.resize(buf.len() + clip.samples.len(), 0);
                        } else {
                            buf.extend_from_slice(&clip.samples);
                            has_sound = true;
                        }
                        timing.prayer = Some((timing.prayer.map(|p| p.0).unwrap_or(start), now(&buf)));
                        said_prayer = true;
                    }
                    // Said at the very end, below.
                    PartKind::Move => {}
                }
            }
            // Names at the very end, as in "...Your separated servants (names).": wait there too.
            if said_prayer && reached < scene.lines.len() {
                let pause = wait_at(&mut buf, &mut timing.line_starts, reached, scene.lines.len());
                silence(&mut buf, pause);
            }
            silence(&mut buf, (scene.pace.after + sway(i) * scene.pace.vary).max(0.05));
            silence(&mut buf, scene.silence);
        }
        // For beginners: time to move to the next bead. A click, the voice
        // saying where, and a moment to move before the next prayer.
        if let Some(mv) = &scene.next_move {
            timing.move_at = Some(now(&buf));
            if mv.click {
                clicks.push(samples.len() + buf.len());
            }
            if let Some(part) = parts.iter().find(|p| p.kind == PartKind::Move) {
                if mv.click {
                    silence(&mut buf, CLICK_LEAD);
                }
                let start = now(&buf);
                buf.extend_from_slice(&clips[part.clip].samples);
                has_sound = true;
                timing.move_said = Some((start, now(&buf)));
            }
            silence(&mut buf, MOVE_HOLD);
        }
        // Round the scene up to whole frames, measured from the very start so nothing adds up.
        let n = ((buf.len() as u64 * fps).div_ceil(SR as u64)).max(1);
        frame += n;
        let target = (frame * SR as u64 / fps) as usize;
        samples.extend_from_slice(&buf);
        samples.resize(target, 0);
        timing.frames = n;
        scenes.push(timing);
    }
    // A bell near the very end rings on past it: keep the sound as long as the frames.
    let length = samples.len();
    place_bells(&mut samples, &bells);
    place_clicks(&mut samples, &clicks);
    samples.truncate(length);
    Timeline { fps: plan.stage.fps, scenes, samples, has_sound }
}

fn measured_loudness(ffmpeg: &Path, pcm: &Path) -> Result<f64> {
    let out = tools::run(
        tools::command(ffmpeg)
            .args(["-hide_banner", "-nostats", "-f", "s16le", "-ar", &SR.to_string(), "-ac", "1", "-i"])
            .arg(pcm)
            .args(["-af", "loudnorm=print_format=json", "-f", "null", "-"]),
        "FFmpeg (measuring loudness)",
    )?;
    let err = String::from_utf8_lossy(&out.stderr);
    let (open, close) = (err.rfind('{'), err.rfind('}'));
    let json = match (open, close) {
        (Some(a), Some(b)) if b > a => &err[a..=b],
        _ => return Err(Error::tool("FFmpeg did not report how loud the voice is.")),
    };
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| Error::tool(format!("Could not read FFmpeg's loudness report: {e}")))?;
    let lufs = v["input_i"].as_str().and_then(|s| s.parse::<f64>().ok()).unwrap_or(f64::NEG_INFINITY);
    Ok(lufs)
}

/// Write the finished sound track as a WAV file in `work`.
/// `music` is a file to play underneath and how loud, 0 to 1.
pub fn master(ffmpeg: &Path, timeline: &Timeline, work: &Path, music: Option<(&Path, f32)>) -> Result<PathBuf> {
    std::fs::create_dir_all(work)?;
    let pcm = work.join("voice.pcm");
    write_pcm(&pcm, &timeline.samples)?;
    let out = work.join("sound.wav");

    // Raise the voice to a normal listening level. A limiter holds the few loud peaks under the ceiling.
    let mut voice_filter = String::from("anull");
    if timeline.has_sound {
        let lufs = measured_loudness(ffmpeg, &pcm)?;
        if lufs.is_finite() {
            let gain = (TARGET_LUFS - lufs).min(8.0);
            voice_filter = format!("volume={gain:.2}dB,alimiter=limit={:.3}:attack=5:release=60:level=false", 10f64.powf(PEAK_DB / 20.0));
        }
    }

    let mut cmd = tools::command(ffmpeg);
    cmd.args(["-y", "-v", "error", "-f", "s16le", "-ar", &SR.to_string(), "-ac", "1", "-i"]).arg(&pcm);
    match music {
        Some((file, volume)) => {
            let total = timeline.seconds();
            let fade_out = (total - 3.0).max(0.0);
            cmd.args(["-stream_loop", "-1", "-i"]).arg(file).args([
                "-filter_complex",
                &format!(
                    "[0:a]{voice_filter},pan=stereo|c0=c0|c1=c0[v];\
                     [1:a]aresample={SR},aformat=channel_layouts=stereo,volume={:.3},afade=t=in:d=2,afade=t=out:st={fade_out:.3}:d=3[m];\
                     [v][m]amix=inputs=2:duration=first:dropout_transition=0:normalize=0[a]",
                    volume.clamp(0.0, 1.0)
                ),
                "-map",
                "[a]",
                "-t",
                &format!("{total:.4}"),
                "-ac",
                "2",
            ]);
        }
        None => {
            cmd.args(["-af", &voice_filter, "-ac", "1"]);
        }
    }
    cmd.args(["-ar", &SR.to_string(), "-c:a", "pcm_s16le"]).arg(&out);
    tools::run(&mut cmd, "FFmpeg (finishing the sound)")?;
    let _ = std::fs::remove_file(&pcm);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{build, Context};
    use crate::setup::from_doc;
    use crate::speech::script;
    use serde_json::json;

    fn plan(doc: serde_json::Value) -> Plan {
        let ctx = Context { today: chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(), search: vec![] };
        build(&from_doc(&doc).unwrap(), &ctx).unwrap()
    }

    /// Stand-in sound: every piece is `seconds` long, with its lines spread evenly.
    fn fake_clips(s: &Script, seconds: f32) -> Vec<Clip> {
        s.clips
            .iter()
            .map(|c| Clip { samples: vec![1000; (seconds * SR as f32) as usize], line_starts: (0..c.lines.len()).map(|k| k as f32 * seconds / c.lines.len() as f32).collect() })
            .collect()
    }

    #[test]
    fn sound_and_picture_stay_in_step() {
        let p = plan(json!({}));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.345));
        assert_eq!(t.scenes.len(), 77);
        // Every scene starts where the last one ended, and the sound is exactly as long as the frames.
        let mut frame = 0;
        for sc in &t.scenes {
            assert_eq!(sc.start_frame, frame);
            assert!(sc.frames >= 1);
            frame += sc.frames;
        }
        assert_eq!(t.samples.len() as u64, t.frames() * SR as u64 / 30);
        assert!(t.has_sound);
        // The opening title lasts four seconds, as in the first video.
        assert_eq!(t.scenes[0].frames, 120);
    }

    #[test]
    fn pauses_are_where_the_first_video_had_them() {
        let p = plan(json!({}));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.0));
        // A plain prayer: 0.30 s quiet, the prayer, 0.70 s quiet.
        let hail = p.scenes.iter().position(|sc| sc.prayer.as_deref() == Some("hailmary")).unwrap();
        assert_eq!(t.scenes[hail].frames, 90);
        assert_eq!(t.scenes[hail].prayer, Some((0.30, 2.30)));
        // The first decade's Our Father: quiet, the mystery named, 0.45 s, the prayer, quiet.
        let named = p.scenes.iter().position(|sc| sc.say_first.is_some()).unwrap();
        let sc = &t.scenes[named];
        assert_eq!(sc.announce, Some((0.30, 2.30)));
        assert_eq!(sc.prayer, Some((2.75, 4.75)));
        assert_eq!(sc.frames, ((5.45f32 * 30.0).ceil()) as u64);
        // The lines of the prayer are timed from where the prayer starts.
        assert!((sc.line_starts[0] - 2.75).abs() < 1e-4);
        assert!(sc.line_starts[10] > sc.line_starts[9]);
    }

    #[test]
    fn a_dropped_voice_keeps_the_time_but_makes_no_sound() {
        let p = plan(json!({ "voice": { "dropAfter": 1 }, "prayers": { "opening": false, "closing": false, "lastDecade": 1, "fatima": false } }));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 1.0));
        let first = p.scenes.iter().position(|sc| sc.bead.as_deref() == Some("d1b1")).unwrap();
        let second = first + 1;
        assert_eq!(t.scenes[first].frames, t.scenes[second].frames);
        let range = |i: usize| {
            let a = (t.scenes[i].start_frame * SR as u64 / 30) as usize;
            let b = a + (t.scenes[i].frames * SR as u64 / 30) as usize;
            &t.samples[a..b]
        };
        assert!(range(first).iter().any(|s| *s != 0));
        assert!(range(second).iter().all(|s| *s == 0));
    }

    #[test]
    fn a_bell_rings_before_the_voice_and_silence_is_kept() {
        let p = plan(json!({ "prayers": { "devotion": "own", "own": [{ "prayer": "sign" }, { "part": "Quiet", "silence": 5 }, { "part": "End", "prayer": "amen" }] }, "pace": { "bell": true } }));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.0));
        assert_eq!(t.scenes.len(), 5, "the title, the Sign of the Cross, the silence, Amen, the ending");
        // The voice comes in after the bell has rung a while.
        assert_eq!(t.scenes[1].prayer, Some((BELL_LEAD + 0.30, BELL_LEAD + 2.30)));
        // The silence is the bell and five seconds, and nothing is said in it.
        assert_eq!(t.scenes[2].frames, ((BELL_LEAD + 5.0) * 30.0).round() as u64);
        assert!(t.scenes[2].prayer.is_none());
        // The bell is heard before the first words, softer than the voice.
        let at = |scene: usize, seconds: f32| (t.scenes[scene].start_frame * SR as u64 / 30) as usize + (seconds * SR as f32) as usize;
        let bell = &t.samples[at(1, 0.0)..at(1, 2.0)];
        assert!(bell.iter().any(|x| *x != 0));
        let level = |s: &[i16]| rms(s.iter().map(|x| *x as f32));
        assert!(level(bell) < level(&t.samples[at(1, 3.6)..at(1, 5.0)]), "softer than the voice");
        // A bell asked for nowhere rings nowhere.
        let quiet = plan(json!({ "prayers": { "devotion": "own", "own": [{ "prayer": "sign" }] } }));
        let s = script(&quiet, &[]);
        let t = assemble(&quiet, &s, &fake_clips(&s, 2.0));
        assert_eq!(t.scenes[1].prayer, Some((0.30, 2.30)));
    }

    #[test]
    fn the_bell_is_a_soft_struck_tone() {
        let tone = bell_tone();
        assert_eq!(tone.len(), (8.0 * SR as f32) as usize);
        let peak = tone.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((peak - 1.0).abs() < 1e-3);
        // It starts from nothing, so there is no click, and dies away to nothing.
        assert!(tone[0].abs() < 1e-3 && tone[tone.len() - 1].abs() < 1e-3);
        let early = rms(tone[..SR as usize].iter().copied());
        let late = rms(tone[4 * SR as usize..5 * SR as usize].iter().copied());
        assert!(late < early * 0.3, "it fades: {early} then {late}");
    }

    #[test]
    fn beginners_hear_a_click_then_where_to_move() {
        let doc = json!({ "pace": { "click": true }, "voice": { "sayMoves": true }, "prayers": { "lastDecade": 1 } });
        let p = plan(doc);
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.0));
        // From one small bead to the next: no click, no words.
        let first = p.scenes.iter().position(|sc| sc.bead.as_deref() == Some("d1b1")).unwrap();
        assert!(t.scenes[first].move_at.is_none() && t.scenes[first].move_said.is_none());
        // Off the last small bead and onto the chain: both.
        let hail = p.scenes.iter().position(|sc| sc.bead.as_deref() == Some("d1b10")).unwrap();
        let sc = &t.scenes[hail];
        // The prayer, its usual quiet, then the move: the click, a breath, the words, a moment to move.
        assert_eq!(sc.prayer, Some((0.30, 2.30)));
        assert_eq!(sc.move_at, Some(3.0));
        assert_eq!(sc.move_said, Some((3.0 + CLICK_LEAD, 5.0 + CLICK_LEAD)));
        assert_eq!(sc.frames, ((5.0 + CLICK_LEAD + MOVE_HOLD) * 30.0).ceil() as u64);
        // The click is heard where the voice is quiet, and softer than the voice.
        let at = |seconds: f32| (sc.start_frame * SR as u64 / 30) as usize + (seconds * SR as f32) as usize;
        let click = &t.samples[at(3.0)..at(3.0 + 0.03)];
        assert!(click.iter().any(|x| *x != 0), "the click is there");
        let level = |s: &[i16]| rms(s.iter().map(|x| *x as f32));
        assert!(level(click) < level(&t.samples[at(0.5)..at(2.0)]), "softer than the voice");
        // The opening title ends with a move too: hold the cross.
        assert!(t.scenes[0].move_at.is_some() && t.scenes[0].move_said.is_some());
        // The last prayer has nowhere to move to.
        let last = p.scenes.iter().rposition(|sc| sc.kind == SceneKind::Prayer).unwrap();
        assert!(t.scenes[last].move_at.is_none());

        // Only the click: no words, the same moment to move.
        let p = plan(json!({ "pace": { "click": true }, "prayers": { "lastDecade": 1 } }));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.0));
        assert_eq!(t.scenes[hail].move_at, Some(3.0));
        assert_eq!(t.scenes[hail].move_said, None);
        assert_eq!(t.scenes[hail].frames, ((3.0 + MOVE_HOLD) * 30.0).ceil() as u64);
    }

    #[test]
    fn the_voice_waits_where_you_say_the_names() {
        let p = plan(json!({ "prayers": { "devotion": "theotokos-rule" } }));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &fake_clips(&s, 2.0));
        // The first petition: words, (names of parents and relatives), words, (names), words.
        let i = p.scenes.iter().position(|sc| sc.prayer.as_deref() == Some("petition")).unwrap();
        assert_eq!(s.scenes[i].len(), 3, "three pieces of speech, around the two names");
        let sc = &t.scenes[i];
        let names = crate::prayers::NAMES_PAUSE;
        // 0.30 quiet, 2 s of words, the wait for names, 2 s, the wait, 2 s.
        assert_eq!(sc.prayer, Some((0.30, 0.30 + 6.0 + 2.0 * names)));
        assert!((sc.line_starts[1] - 2.30).abs() < 1e-4, "the names line shows as the voice stops");
        assert!((sc.line_starts[2] - (2.30 + names)).abs() < 1e-4);
        // Names at the very end: the third petition waits after its words.
        let third = p.scenes.iter().filter(|sc| sc.prayer.as_deref() == Some("petition")).nth(2).map(|sc| sc.id.clone()).unwrap();
        let k = p.scenes.iter().position(|sc| sc.id == third).unwrap();
        assert_eq!(s.scenes[k].len(), 1);
        assert_eq!(t.scenes[k].frames, ((0.30 + 2.0 + names + 0.70) * 30.0f32).ceil() as u64);
        // The words said are only the words outside the brackets.
        let said: Vec<String> = s.scenes[i].iter().map(|part| s.clips[part.clip].lines.join(" ")).collect();
        assert!(said.iter().all(|w| !w.contains("(names")));
    }

    #[test]
    fn the_click_is_short_and_soft_at_the_start() {
        let tone = click_tone();
        assert!(tone.len() < SR as usize / 5, "under a fifth of a second");
        assert!(tone[0].abs() < 1e-3, "no hard edge");
        let early = rms(tone[..(0.01 * SR as f32) as usize].iter().copied());
        let late = rms(tone[(0.08 * SR as f32) as usize..].iter().copied());
        assert!(late < early * 0.05, "it is gone almost at once: {early} then {late}");
    }

    #[test]
    fn with_no_voice_each_bead_waits_to_be_read() {
        let p = plan(json!({ "voice": { "on": false } }));
        let s = script(&p, &[]);
        let t = assemble(&p, &s, &[]);
        assert!(!t.has_sound);
        let hail = p.scenes.iter().position(|sc| sc.prayer.as_deref() == Some("hailmary")).unwrap();
        assert_eq!(t.scenes[hail].frames, 8 * 2 * 30, "eight lines, two seconds each");
        let sign = p.scenes.iter().position(|sc| sc.prayer.as_deref() == Some("sign")).unwrap();
        assert_eq!(t.scenes[sign].frames, 4 * 2 * 30);
        assert_eq!(t.scenes[hail].line_starts[3], 6.0);
    }
}
