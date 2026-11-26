//! Turn a setup into a plan: every scene of the video, in order, with the
//! narrowest choice already picked for each one.
//!
//! The order of prayers is the table in CLAUDE.md. It is checked by the tests at
//! the bottom of this file.

use crate::beads::{self, Drawing};
use crate::elevenlabs::model_words;
use crate::error::Result;
use crate::prayers::{self, ORDINAL, ROMAN, VIRTUES};
use crate::setup::*;
use crate::variety::Turns;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// The pace of the first video, in letters per second of speech. Worked out from
/// its length (13 min 10 s), its pauses and its words. Voice speed 1 aims for this.
pub const FIRST_VIDEO_PACE: f32 = 23.5;

/// What the plan needs to know about the world outside the setup.
#[derive(Clone, Debug)]
pub struct Context {
    /// Decides the mysteries when the setup says "today".
    pub today: chrono::NaiveDate,
    /// Folders to look in for pictures and recordings given as relative paths.
    pub search: Vec<PathBuf>,
}

impl Context {
    pub fn now(search: Vec<PathBuf>) -> Self {
        Context { today: chrono::Local::now().date_naive(), search }
    }
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum SceneKind {
    Intro,
    Prayer,
    Outro,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Announce {
    /// "The first Luminous Mystery"
    pub lead: String,
    /// "The Baptism in the Jordan"
    pub say: String,
}

/// The text inside the loop of beads when no picture is there.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Center {
    pub label: String,
    pub number: Option<String>,
    pub name: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PictureDraw {
    /// Full path of the file on this computer.
    pub file: String,
    pub focus: String,
    pub zoom: f32,
    pub credit: String,
    pub place: PicturePlace,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    /// "intro", "000", "001", … "outro". Also the name of its still picture.
    pub id: String,
    pub kind: SceneKind,
    /// Prayer number, counting from 1.
    pub number: Option<usize>,
    pub section: String,
    pub mystery: Option<u8>,
    pub prayer: Option<String>,
    /// None when there is nothing to hold, as in a list of your own prayers.
    pub bead: Option<String>,

    // What is drawn.
    pub place: String,
    pub title: String,
    pub lines: Vec<String>,
    pub show_lines: bool,
    pub pip: Option<[u32; 2]>,
    pub label: Option<String>,
    pub announce: Option<Announce>,
    pub hint: Option<String>,
    pub count: String,
    pub progress: f32,
    pub center: Center,
    pub picture: Option<PictureDraw>,
    pub words: Words,
    pub colors: Palette,
    /// The picture and color settings picked for this scene, as the person set
    /// them. The app shows these so a choice can be seen and changed.
    pub picture_choice: Picture,
    pub color_choice: Colors,

    // What is heard.
    pub voice: Voice,
    /// When several voices take turns, the one that leads here.
    pub speaker: Option<String>,
    pub pace: Pace,
    /// The mystery, named aloud before the prayer.
    pub say_first: Option<String>,
    /// With two voices, the line where the second one comes in.
    pub response_from: Option<usize>,
    /// The voice has dropped out here. The bead still gets its time.
    pub muted: bool,
    /// A soft bell rings as this scene begins.
    pub bell: bool,
    /// Seconds of quiet after the words. A scene with no words is only this.
    pub silence: f32,
    pub chapter: Option<String>,
    /// A guess at how long this scene lasts, before any sound is made.
    pub seconds: f32,
    /// For beginners, in big words: the bead your fingers are on. Only when
    /// `words.guide` is on.
    pub here: Option<String>,
    /// For beginners: where to move when this prayer is done. Only when one
    /// of `words.guide`, `pace.click` or `voice.sayMoves` is on.
    pub next_move: Option<Move>,
}

/// Where to move at the end of a prayer, for someone still learning the beads.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Move {
    /// The bead to move to. It is ringed on screen while it is time to move.
    pub to: String,
    /// The big words on screen: "Move to the big bead".
    pub show: String,
    /// Said aloud, when the voice says the moves: "Move to the big bead."
    pub say: Option<String>,
    /// A soft click as it is time to move.
    pub click: bool,
    /// The big words and the ring are drawn.
    pub guide: bool,
}

/// How long the move is held on screen, after any words, before the next prayer.
pub const MOVE_HOLD: f32 = 0.7;
/// From the click to the voice saying where to move.
pub const CLICK_LEAD: f32 = 0.25;

/// What kind of place on the beads a bead id is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Cross,
    Medal,
    Big,
    Small,
    Chain,
    Knot,
}

fn spot(bead: &str) -> Option<Spot> {
    match bead {
        "cross" => Some(Spot::Cross),
        "medal" => Some(Spot::Medal),
        "p1" | "p5" => Some(Spot::Big),
        "p2" | "p3" | "p4" => Some(Spot::Small),
        b if b.starts_with('L') => Some(Spot::Big),
        b if b.starts_with('g') => Some(Spot::Chain),
        b if b.starts_with('k') => Some(Spot::Knot),
        b if b.starts_with('d') && b.contains('b') => Some(Spot::Small),
        _ => None,
    }
}

/// The big words for the bead your fingers are on: "Big bead", "Small bead 4 of 10".
/// The first and last of a run of small beads say so, so the end of a decade
/// is seen coming.
pub fn here_words(bead: &str) -> Option<String> {
    let counted = |what: &str, n: u32, of: u32| match n {
        1 => format!("First {what}, 1 of {of}"),
        n if n == of => format!("Last {what}, {of} of {of}"),
        n => format!("{} {n} of {of}", capitalized(what)),
    };
    Some(match spot(bead)? {
        Spot::Cross => "The cross".into(),
        Spot::Medal => "The medal".into(),
        Spot::Big => "Big bead".into(),
        Spot::Chain => "The chain, no bead".into(),
        Spot::Knot => counted("knot", bead[1..].parse().unwrap_or(1), beads::ROPE_KNOTS),
        Spot::Small => match bead.split_once('b') {
            Some((_, n)) => counted("small bead", n.parse().unwrap_or(1), 10),
            // p2 to p4: the three small beads above the cross.
            None => counted("small bead", bead[1..].parse::<u32>().unwrap_or(2).saturating_sub(1), 3),
        },
    })
}

fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// What to show and what to say when it is time to move from one bead to the
/// next. `from` is None before the first prayer. From one small bead to the
/// next, or one knot to the next, there is nothing to say: only the moves that
/// leave a run of beads, or start one, are told.
fn move_words(from: Option<&str>, to: &str) -> Option<(&'static str, &'static str)> {
    let kind = spot(to)?;
    if from == Some(to) {
        return Some(match kind {
            Spot::Cross => ("Stay on the cross", "Stay on the cross."),
            Spot::Chain => ("Stay on the chain", "Stay on the chain."),
            _ => ("Stay on this bead", "Stay on this bead."),
        });
    }
    let along = from.and_then(spot) == Some(kind);
    Some(match kind {
        Spot::Small | Spot::Knot if along => return None,
        Spot::Cross if from.is_none() => ("Hold the cross", "Hold the cross."),
        Spot::Cross => ("Back to the cross", "Back to the cross."),
        Spot::Medal => ("Move to the medal", "Move to the medal."),
        Spot::Big => ("Move to the big bead", "Move to the big bead."),
        Spot::Small => ("Move to the first small bead", "Move to the first small bead."),
        Spot::Chain => ("Move to the chain, between the beads", "Hold the chain, between the beads."),
        Spot::Knot => ("Move to the first knot", "Move to the first knot."),
    })
}

/// How long the bell is left to ring before the voice comes in. It goes on
/// fading quietly under the first words.
pub const BELL_LEAD: f32 = 3.0;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub width: u32,
    pub height: u32,
    pub safe: SafeEdges,
    pub fps: u32,
    pub drawing: Drawing,
    pub beads: Beads,
    /// For each bead, the first scene that lands on it. Beads before the current
    /// scene are drawn as done.
    pub first_scene: BTreeMap<String, usize>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Which prayer this is: the rosary, the Jesus Prayer, or a list of one's own.
    pub devotion: Devotion,
    /// The setup's own name, or the mysteries when it has none.
    pub name: String,
    /// What the video is, said in full: the prayer, the mysteries, the part,
    /// who speaks and how. The title inside the finished files and, made safe,
    /// their name. A file name the setup gives replaces it.
    pub title: String,
    pub set_key: String,
    pub set_name: String,
    pub stage: Stage,
    pub scenes: Vec<Scene>,
    pub prayer_count: usize,
    /// A guess at the length of the video, in seconds.
    pub seconds: f32,
    /// Things worth telling the person, like a picture that could not be found.
    pub warnings: Vec<String>,
}

struct MysteryInfo {
    name: String,
    reference: Option<String>,
}

struct SetInfo {
    key: String,
    name: String,
    days: String,
    items: Vec<MysteryInfo>,
}

fn set_info(setup: &Setup, ctx: &Context) -> SetInfo {
    let key = match setup.prayers.mysteries {
        _ if setup.prayers.devotion == Devotion::Chaplet => {
            // Your own prayers on the rosary. Each decade may have a name, and a place its reading is from.
            let c = &setup.prayers.custom;
            let items = (0..5)
                .map(|i| MysteryInfo {
                    name: c.items.get(i).map(|n| n.trim().to_string()).unwrap_or_default(),
                    reference: c.references.get(i).map(|r| r.trim().to_string()).filter(|r| !r.is_empty()),
                })
                .collect();
            return SetInfo { key: "chaplet".into(), name: setup.prayers.title_or_usual(), days: String::new(), items };
        }
        _ if setup.prayers.devotion != Devotion::Rosary => {
            // Only the rosary has mysteries. The others are named by their title.
            let key = if setup.prayers.devotion == Devotion::JesusPrayer { "jesus-prayer" } else { "own" };
            return SetInfo { key: key.into(), name: setup.prayers.title_or_usual(), days: String::new(), items: Vec::new() };
        }
        Mysteries::Today => prayers::set_for_date(ctx.today),
        Mysteries::Joyful => "joyful",
        Mysteries::Sorrowful => "sorrowful",
        Mysteries::Glorious => "glorious",
        Mysteries::Luminous => "luminous",
        Mysteries::Custom => {
            let c = &setup.prayers.custom;
            return SetInfo {
                key: "custom".into(),
                name: if c.name.trim().is_empty() { "My".into() } else { c.name.trim().to_string() },
                days: String::new(),
                items: c
                    .items
                    .iter()
                    .enumerate()
                    .map(|(i, n)| MysteryInfo { name: n.clone(), reference: c.references.get(i).map(|r| r.trim().to_string()).filter(|r| !r.is_empty()) })
                    .collect(),
            };
        }
    };
    let set = prayers::set(key).expect("built-in set");
    SetInfo {
        key: key.into(),
        name: set.name.into(),
        days: set.days.into(),
        items: set.items.iter().map(|m| MysteryInfo { name: m.name.into(), reference: m.reference.map(Into::into) }).collect(),
    }
}

/// One prayer on one bead, before any style is chosen for it.
#[derive(Clone)]
struct Step {
    section: String,
    mystery: Option<u8>,
    prayer: String,
    /// Empty when there is nothing to hold.
    bead: String,
    place: String,
    title: String,
    lines: Vec<String>,
    pip: Option<[u32; 2]>,
    label: Option<String>,
    hint: Option<String>,
    /// Name the mystery aloud before this one.
    announce: bool,
    /// Said aloud before the words, and not shown: a reading's reference, spelled out.
    say: Option<String>,
    response_from: Option<usize>,
    /// What the loop holds when no picture is there.
    center: Center,
    /// The chapter mark, used where this step's section begins.
    chapter: String,
    /// Seconds of quiet after the words. A step with no words is only this.
    silence: f32,
}

/// The most dots a counter shows. Past this a row of dots is too long to read at a glance.
const MAX_PIPS: usize = 12;

/// A prayer the tool knows: its title, its lines, and where a second voice comes
/// in. A person's own wording for it wins.
fn said(p: &Prayers, key: &str) -> (String, Vec<String>, Option<usize>) {
    let base = prayers::prayer(key).expect("built-in prayer");
    match p.wording.get(key) {
        // A person's own wording has no known place for the second voice to come in.
        Some(own) if !own.is_empty() => (base.title.to_string(), own.clone(), None),
        _ => (base.title.to_string(), base.lines.iter().map(|s| s.to_string()).collect(), base.response_from),
    }
}

/// A prayer the tool knows, said on one bead.
fn known(p: &Prayers, section: &str, mystery: Option<u8>, key: &str, bead: &str, place: &str, center: Center, chapter: &str) -> Step {
    let (title, lines, response_from) = said(p, key);
    Step {
        section: section.into(),
        mystery,
        prayer: key.into(),
        bead: bead.into(),
        place: place.into(),
        title,
        lines,
        pip: None,
        label: None,
        hint: None,
        announce: false,
        say: None,
        response_from,
        center,
        chapter: chapter.into(),
        silence: 0.0,
    }
}

/// The rosary, bead by bead, in the order of the table in CLAUDE.md.
fn rosary_steps(setup: &Setup, set: &SetInfo, set_label: &str) -> Vec<Step> {
    let p = &setup.prayers;
    // What the loop holds, and the chapter mark, for each part of the rosary.
    let part = |section: &str, mystery: Option<u8>| -> (Center, String) {
        match mystery {
            Some(d) => {
                let info = &set.items[(d - 1) as usize];
                let roman = ROMAN[(d - 1) as usize];
                (Center { label: set_label.into(), number: Some(roman.into()), name: info.name.clone() }, format!("{roman}. {}", info.name))
            }
            None => {
                let name = if section == "opening" { "Opening prayers" } else { "Closing prayers" };
                (Center { label: set_label.into(), number: None, name: name.into() }, name.into())
            }
        }
    };
    let mut out: Vec<Step> = Vec::new();
    let mut add = |section: &str, mystery: Option<u8>, key: &str, bead: &str, place: &str| {
        let (center, chapter) = part(section, mystery);
        out.push(known(p, section, mystery, key, bead, place, center, &chapter));
    };
    let on_chain = p.glory_be == GloryBePlace::Chain;

    if p.opening {
        add("opening", None, "sign", "cross", "Hold the crucifix");
        add("opening", None, "creed", "cross", "Still holding the crucifix");
        add("opening", None, "ourfather", "p1", "First big bead");
        for i in 0..3 {
            add("opening", None, "hailmary", &format!("p{}", i + 2), &format!("Small bead {} of 3", i + 1));
        }
        if on_chain {
            add("opening", None, "glorybe", "g0", "No bead for this one. Hold the chain before the next big bead.");
        } else {
            add("opening", None, "glorybe", "p5", "On the second big bead, before the Our Father");
        }
    }
    for d in p.first_decade..=p.last_decade {
        let section = format!("decade-{d}");
        let big = if d == 1 { "p5".to_string() } else { format!("L{d}") };
        let place = if d == 1 { "Second big bead, just below the medal" } else { "Big bead" };
        add(&section, Some(d), "ourfather", &big, place);
        for b in 1..=10 {
            add(&section, Some(d), "hailmary", &format!("d{d}b{b}"), &format!("Small bead {b} of 10"));
        }
        let (bead, glory_place, fatima_place) = if on_chain {
            (format!("g{d}"), "No bead for this one. Hold the chain after the tenth small bead.", "Still on the chain")
        } else if d < 5 {
            (format!("L{}", d + 1), "On the next big bead, before the Our Father", "Still on the big bead")
        } else {
            ("medal".to_string(), "On the medal", "Still on the medal")
        };
        add(&section, Some(d), "glorybe", &bead, glory_place);
        if p.fatima {
            add(&section, Some(d), "fatima", &bead, fatima_place);
        }
    }
    if p.closing {
        add("closing", None, "hhq", "medal", "You are back at the medal");
        if p.closing_prayer {
            add("closing", None, "closing", "medal", "Still on the medal");
        }
        add("closing", None, "sign", "cross", "Finish on the crucifix");
    }
    drop(add);

    // Fill in what the plain list above leaves out.
    let mut opening_hail_marys = 0;
    let mut decade_bead = 0;
    for s in out.iter_mut() {
        match (s.section.as_str(), s.prayer.as_str()) {
            ("opening", "hailmary") => {
                s.pip = Some([opening_hail_marys + 1, 3]);
                s.hint = Some(format!("Many people offer this one for {}.", VIRTUES[opening_hail_marys as usize]));
                opening_hail_marys += 1;
            }
            (_, "ourfather") if s.mystery.is_some() => {
                s.announce = true;
                decade_bead = 0;
            }
            (_, "hailmary") if s.mystery.is_some() => {
                decade_bead += 1;
                s.pip = Some([decade_bead, 10]);
            }
            (_, "fatima") => s.label = Some("Optional. Many people add this after each Glory Be.".into()),
            (_, "closing") => s.label = Some("Optional.".into()),
            _ => {}
        }
    }

    // Extra prayers a person added, and readings they supplied.
    let extra = |e: &ExtraPrayer, section: &str, bead: &str, place: &str| {
        let (center, chapter) = part(section, None);
        Step {
            section: section.into(),
            mystery: None,
            prayer: "extra".into(),
            bead: bead.into(),
            place: place.into(),
            title: e.title.clone(),
            lines: e.lines.clone(),
            pip: None,
            label: None,
            hint: None,
            announce: false,
            say: None,
            response_from: None,
            center,
            chapter,
            silence: 0.0,
        }
    };
    if p.opening && !p.extra_start.is_empty() {
        let at = out.iter().position(|s| s.prayer == "sign").map(|i| i + 1).unwrap_or(0);
        let extras: Vec<Step> = p.extra_start.iter().map(|e| extra(e, "opening", "cross", "Still holding the crucifix")).collect();
        out.splice(at..at, extras);
    }
    if p.closing && !p.extra_end.is_empty() {
        let at = out.len() - 1;
        let extras: Vec<Step> = p.extra_end.iter().map(|e| extra(e, "closing", "medal", "Still on the medal")).collect();
        out.splice(at..at, extras);
    }
    let reading_title = match p.reading_title.trim() {
        "" => "A Reading".to_string(),
        own => own.to_string(),
    };
    for d in p.first_decade..=p.last_decade {
        let Some(reading) = p.readings.get(&d.to_string()).filter(|t| !t.trim().is_empty()) else { continue };
        let Some(at) = out.iter().position(|s| s.mystery == Some(d) && s.prayer == "ourfather") else { continue };
        let info = &set.items[(d - 1) as usize];
        out[at].announce = false;
        let (center, chapter) = part(&format!("decade-{d}"), Some(d));
        let step = Step {
            section: format!("decade-{d}"),
            mystery: Some(d),
            prayer: "reading".into(),
            bead: out[at].bead.clone(),
            place: info.reference.clone().unwrap_or_else(|| "A reading".into()),
            title: reading_title.clone(),
            lines: reading.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect(),
            pip: None,
            label: None,
            hint: Some("Listen, then pray the Our Father on this same bead.".into()),
            announce: true,
            say: None,
            response_from: None,
            center,
            chapter,
            silence: 0.0,
        };
        out.insert(at, step);
    }
    out
}

/// What a person chose for one kind of bead: the prayer's name for rules, its
/// title, its lines, and where a second voice comes in. None when there are no words.
fn bead_prayer(p: &Prayers, item: &BeadPrayer) -> Option<(String, String, Vec<String>, Option<usize>)> {
    let own_lines: Vec<String> = item.lines.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let own_title = item.title.trim();
    // A person's own words win, whatever prayer is named. They have no known place for a second voice to come in.
    if !own_lines.is_empty() {
        return Some(("own".into(), if own_title.is_empty() { "A Prayer".into() } else { own_title.to_string() }, own_lines, None));
    }
    let key = item.key()?;
    let (title, lines, response_from) = said(p, key);
    Some((key.to_string(), if own_title.is_empty() { title } else { own_title.to_string() }, lines, response_from))
}

/// Your own prayers on the rosary's beads. The beads are walked as the rosary
/// walks them: the cross, the strand, then round the loop a decade at a time,
/// and back to the cross. What is said on each kind of bead is the person's
/// choice (`prayers.chaplet`). It is not the Rosary, and nothing on screen
/// calls it that.
fn chaplet_steps(setup: &Setup, set: &SetInfo, label: &str) -> Vec<Step> {
    let p = &setup.prayers;
    let part = |section: &str, mystery: Option<u8>| -> (Center, String) {
        match mystery {
            Some(d) => {
                let roman = ROMAN[(d - 1) as usize];
                let name = &set.items[(d - 1) as usize].name;
                let shown = if name.is_empty() { format!("Decade {d}") } else { name.clone() };
                (Center { label: label.into(), number: Some(roman.into()), name: shown.clone() }, format!("{roman}. {shown}"))
            }
            None => {
                let name = if section == "opening" { "Opening prayers" } else { "Closing prayers" };
                (Center { label: label.into(), number: None, name: name.into() }, name.into())
            }
        }
    };
    let step = |section: &str, mystery: Option<u8>, what: (String, String, Vec<String>, Option<usize>), bead: &str, place: &str| -> Step {
        let (center, chapter) = part(section, mystery);
        let (prayer, title, lines, response_from) = what;
        Step {
            section: section.into(),
            mystery,
            prayer,
            bead: bead.into(),
            place: place.into(),
            title,
            lines,
            pip: None,
            label: None,
            hint: None,
            announce: false,
            say: None,
            response_from,
            center,
            chapter,
            silence: 0.0,
        }
    };
    let known_step = |key: &str, section: &str, bead: &str, place: &str| -> Step {
        let (title, lines, response_from) = said(p, key);
        step(section, None, (key.to_string(), title, lines, response_from), bead, place)
    };
    let extra = |e: &ExtraPrayer, section: &str, bead: &str, place: &str| -> Step { step(section, None, ("extra".into(), e.title.clone(), e.lines.clone(), None), bead, place) };
    let (small, big, chain) = (bead_prayer(p, &p.chaplet.small), bead_prayer(p, &p.chaplet.big), bead_prayer(p, &p.chaplet.chain));
    let reading_title = match p.reading_title.trim() {
        "" => "A Reading".to_string(),
        own => own.to_string(),
    };

    let mut out: Vec<Step> = Vec::new();
    if p.opening {
        out.push(known_step("sign", "opening", "cross", "Hold the crucifix"));
        for e in &p.extra_start {
            out.push(extra(e, "opening", "cross", "Still holding the crucifix"));
        }
        out.push(known_step("creed", "opening", "cross", "Still holding the crucifix"));
        if let Some(b) = &big {
            out.push(step("opening", None, b.clone(), "p1", "First big bead"));
        }
        if let Some(s) = &small {
            for i in 0..3u32 {
                let mut st = step("opening", None, s.clone(), &format!("p{}", i + 2), &format!("Small bead {} of 3", i + 1));
                st.pip = Some([i + 1, 3]);
                out.push(st);
            }
        }
        if let Some(c) = &chain {
            out.push(step("opening", None, c.clone(), "g0", "No bead for this one. Hold the chain before the next big bead."));
        }
    }
    for d in p.first_decade..=p.last_decade {
        let section = format!("decade-{d}");
        let big_bead = if d == 1 { "p5".to_string() } else { format!("L{d}") };
        let place = if d == 1 { "Second big bead, just below the medal" } else { "Big bead" };
        let info = &set.items[(d - 1) as usize];
        let first = out.len();
        if let Some(reading) = p.readings.get(&d.to_string()).filter(|t| !t.trim().is_empty()) {
            let lines: Vec<String> = reading.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
            let mut st = step(&section, Some(d), ("reading".into(), reading_title.clone(), lines, None), &big_bead, &info.reference.clone().unwrap_or_else(|| "A reading".into()));
            if big.is_some() {
                st.hint = Some("Listen, then pray on this same bead.".into());
            }
            out.push(st);
        }
        if let Some(b) = &big {
            out.push(step(&section, Some(d), b.clone(), &big_bead, place));
        }
        if let Some(s) = &small {
            for b in 1..=10u32 {
                let mut st = step(&section, Some(d), s.clone(), &format!("d{d}b{b}"), &format!("Small bead {b} of 10"));
                st.pip = Some([b, 10]);
                out.push(st);
            }
        }
        if let Some(c) = &chain {
            out.push(step(&section, Some(d), c.clone(), &format!("g{d}"), "No bead for this one. Hold the chain after the tenth small bead."));
        }
        // The decade is named aloud once, before its first words.
        if let Some(st) = out.get_mut(first) {
            st.announce = true;
        }
    }
    if p.closing {
        for (i, e) in p.extra_end.iter().enumerate() {
            out.push(extra(e, "closing", "medal", if i == 0 { "You are back at the medal" } else { "Still on the medal" }));
        }
        out.push(known_step("sign", "closing", "cross", "Finish on the crucifix"));
    }
    out
}

/// The Jesus Prayer on a prayer rope: the Sign of the Cross on the cross, the
/// prayer once on each knot, round the loop, and "Amen" back at the cross.
fn rope_steps(setup: &Setup, label: &str) -> Vec<Step> {
    let p = &setup.prayers;
    let knots = beads::ROPE_KNOTS;
    let center = |number: Option<String>, name: &str| Center { label: label.into(), number, name: name.into() };
    let mut out: Vec<Step> = Vec::new();
    if p.opening {
        out.push(known(p, "opening", None, "sign", "cross", "Hold the cross", center(None, "Opening"), "Opening"));
    }
    for k in 1..=knots {
        let mut s = known(p, "round-1", None, "jesus", &format!("k{k}"), &format!("Knot {k} of {knots}"), center(Some(k.to_string()), &format!("of {knots}")), &format!("The {knots} Knots"));
        if k == 1 {
            s.hint = Some("One prayer on each knot. Move to the next knot as you finish.".into());
        }
        out.push(s);
    }
    if p.closing {
        out.push(known(p, "closing", None, "amen", "cross", "Back at the cross", center(None, "Closing"), "Closing"));
    }
    out
}

/// The decades of the Rule of the Theotokos a setup asks for: one fifty, or all fifteen.
fn rule_decades(p: &Prayers) -> std::ops::RangeInclusive<u8> {
    match p.rule_day {
        0 => 1..=15,
        day => (day - 1) * 5 + 1..=day * 5,
    }
}

/// The Rule of the Theotokos on the rosary's loop, as the Orthodox source gives
/// it (see `prayers::RULE_DECADES`). Begin on the medal with the Our Father and
/// "The door of compassion". Then each decade: "O Theotokos and Virgin,
/// rejoice" on the ten small beads, and its remembrance and petition on the big
/// bead after them (on the medal, after the fifth). End on the medal with "The
/// door of compassion". Fifty is once round; all 150 is three times round. The
/// cross and the five beads below the medal are not used.
fn rule_steps(setup: &Setup, label: &str) -> Vec<Step> {
    let p = &setup.prayers;
    let center = |number: Option<String>, name: &str| Center { label: label.into(), number, name: name.into() };
    let mut out: Vec<Step> = Vec::new();
    if p.opening {
        out.push(known(p, "opening", None, "ourfather", "medal", "Hold the medal", center(None, "Opening"), "Opening"));
        out.push(known(p, "opening", None, "door", "medal", "Still on the medal", center(None, "Opening"), "Opening"));
    }
    for d in rule_decades(p) {
        let info = &prayers::RULE_DECADES[(d - 1) as usize];
        let section = format!("decade-{d}");
        let chapter = format!("{d}. {}", info.name);
        // Where this decade sits on the loop: the rule goes round it again after five.
        let round = (d - 1) % 5 + 1;
        for b in 1..=10u32 {
            let mut s = known(p, &section, None, "theotokos", &format!("d{round}b{b}"), &format!("Decade {d} · Small bead {b} of 10"), center(Some(d.to_string()), info.name), &chapter);
            s.pip = Some([b, 10]);
            if d == *rule_decades(p).start() && b == 1 {
                s.hint = Some("Say it carefully and slowly, ten times, one on each small bead.".into());
            }
            out.push(s);
        }
        let (big, place) = if round < 5 { (format!("L{}", round + 1), "Big bead") } else { ("medal".to_string(), "Back on the medal") };
        let step = |prayer: &str, title: &str, lines: &[&str], place: &str| Step {
            section: section.clone(),
            mystery: None,
            prayer: prayer.into(),
            bead: big.clone(),
            place: format!("Decade {d} · {place}"),
            title: title.into(),
            lines: lines.iter().map(|l| l.to_string()).collect(),
            pip: None,
            label: None,
            hint: None,
            announce: false,
            say: None,
            response_from: None,
            center: center(Some(d.to_string()), info.name),
            chapter: chapter.clone(),
            silence: 0.0,
        };
        out.push(step("remember", info.name, info.remember, place));
        let mut petition = step("petition", "Petition", info.petition, "Still on this bead");
        if info.petition.iter().any(|l| prayers::unsaid(l).is_some_and(|pause| pause > 0.0)) {
            petition.hint = Some("Where it says (names), say the names yourself. The voice waits.".into());
        }
        out.push(petition);
    }
    if p.closing {
        out.push(known(p, "closing", None, "door", "medal", "On the medal", center(None, "Closing"), "Closing"));
    }
    out
}

/// A list of one's own prayers, in order. Each new part starts a section:
/// part-1, part-2 and so on. Nothing is held, so no bead lights up.
fn own_steps(setup: &Setup, label: &str) -> Vec<Step> {
    let p = &setup.prayers;
    let mut out: Vec<Step> = Vec::new();
    let mut part = 0;
    let mut part_name = String::new();
    for (i, item) in p.own.iter().enumerate() {
        let key = item.prayer.as_deref().map(str::trim).filter(|k| !k.is_empty());
        let (base_title, base_lines, base_from) = match key {
            Some(k) => said(p, k),
            None => (String::new(), Vec::new(), None),
        };
        let own_lines: Vec<String> = item.lines.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let (lines, response_from) = if own_lines.is_empty() { (base_lines, base_from) } else { (own_lines, None) };
        let title = match item.title.trim() {
            "" if !base_title.is_empty() => base_title,
            "" if lines.is_empty() => "Silence".into(),
            "" => "A Prayer".into(),
            t => t.to_string(),
        };
        let kind = match key {
            Some(k) => k.to_string(),
            None if lines.is_empty() => "silence".into(),
            None => "own".into(),
        };
        let named = item.part.as_deref().map(str::trim).filter(|n| !n.is_empty());
        if i == 0 || named.is_some() {
            part += 1;
            part_name = named.map(String::from).unwrap_or_else(|| title.clone());
        }
        // Where you are: the part, then how far through it.
        let place = |count: Option<String>| -> String {
            match count {
                Some(c) if part_name == title => c,
                Some(c) => format!("{part_name} · {c}"),
                None if part_name == title => String::new(),
                None => part_name.clone(),
            }
        };
        let say = item.say.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        let base = Step {
            section: format!("part-{part}"),
            mystery: None,
            prayer: kind,
            bead: String::new(),
            place: String::new(),
            title: title.clone(),
            lines: Vec::new(),
            pip: None,
            label: None,
            hint: None,
            announce: false,
            say: None,
            response_from: None,
            center: Center { label: label.into(), number: None, name: part_name.clone() },
            chapter: part_name.clone(),
            silence: 0.0,
        };
        if lines.is_empty() {
            out.push(Step { place: place(None), say, silence: item.silence, hint: Some(format!("Quiet for {} seconds.", item.silence)), ..base });
        } else if item.line_by_line && lines.len() > 1 {
            let n = lines.len();
            for (k, line) in lines.iter().enumerate() {
                out.push(Step {
                    place: place(Some(format!("Line {} of {n}", k + 1))),
                    lines: vec![line.clone()],
                    pip: (n <= MAX_PIPS).then_some([k as u32 + 1, n as u32]),
                    say: if k == 0 { say.clone() } else { None },
                    silence: if k + 1 == n { item.silence } else { 0.0 },
                    ..base.clone()
                });
            }
        } else {
            let n = item.times.max(1);
            for t in 1..=n {
                out.push(Step {
                    place: place((n > 1).then(|| format!("{t} of {n}"))),
                    lines: lines.clone(),
                    pip: (n > 1 && n as usize <= MAX_PIPS).then_some([t, n]),
                    say: if t == 1 { say.clone() } else { None },
                    response_from,
                    silence: item.silence,
                    ..base.clone()
                });
            }
        }
    }
    out
}

/// The rules that cover a scene, laid over the whole-video style, widest first.
struct Cascade<'a> {
    base: Value,
    /// Rules in the order they apply. Later ones win.
    ordered: Vec<(usize, &'a Rule)>,
}

impl<'a> Cascade<'a> {
    fn new(setup: &'a Setup) -> Result<Self> {
        let mut ordered: Vec<(usize, &Rule)> = setup.rules.iter().enumerate().collect();
        // Narrowest last. Among equals, the one with more conditions, then the later one.
        ordered.sort_by_key(|(i, r)| (r.target.level(), r.target.conditions(), *i));
        Ok(Cascade { base: serde_json::to_value(setup.style())?, ordered })
    }

    fn style(&self, section: &str, mystery: Option<u8>, prayer: Option<&str>, bead: Option<&str>) -> Result<Style> {
        let mut v = self.base.clone();
        for (i, rule) in &self.ordered {
            let t = &rule.target;
            let hit = t.section.as_deref().is_none_or(|s| s == section)
                && t.mystery.is_none_or(|m| mystery == Some(m))
                && t.prayer.as_deref().is_none_or(|p| prayer == Some(p))
                && t.bead.as_deref().is_none_or(|b| bead == Some(b));
            if hit {
                overlay_rule(&mut v, rule, &format!("Rule {}", i + 1))?;
            }
        }
        Ok(serde_json::from_value(v)?)
    }
}

/// Find a file a setup names. Tries the name as given, then the search folders,
/// then the common picture endings if none was typed.
pub fn find_file(name: &str, search: &[PathBuf], endings: &[&str]) -> Option<PathBuf> {
    let given = Path::new(name);
    let mut bases: Vec<PathBuf> = Vec::new();
    if given.is_absolute() {
        bases.push(given.to_path_buf());
    } else {
        for dir in search {
            bases.push(dir.join(given));
        }
    }
    for base in &bases {
        if base.is_file() {
            return Some(base.clone());
        }
        for ext in endings {
            let mut with = base.as_os_str().to_owned();
            with.push(".");
            with.push(ext);
            let with = PathBuf::from(with);
            if with.is_file() {
                return Some(with);
            }
        }
    }
    None
}

pub const PICTURE_ENDINGS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "avif"];

fn spoken_seconds(lines: &[String], speed: f32) -> f32 {
    let letters: usize = lines.iter().map(|l| l.chars().count() + 1).sum();
    letters as f32 / (FIRST_VIDEO_PACE * speed.max(0.1))
}

/// Which part is prayed, when it is not all of it: "Decade 1 + Closing" for
/// the rosary, "33 Knots" for a rope without its opening and closing.
fn part_words(setup: &Setup) -> Option<String> {
    let p = &setup.prayers;
    match p.devotion {
        Devotion::Rosary | Devotion::Chaplet => {
            if p.opening && p.closing && p.first_decade == 1 && p.last_decade == 5 {
                return None;
            }
            let mut parts: Vec<String> = Vec::new();
            if p.opening {
                parts.push("Opening".into());
            }
            parts.push(if p.first_decade == p.last_decade { format!("Decade {}", p.first_decade) } else { format!("Decades {} to {}", p.first_decade, p.last_decade) });
            if p.closing {
                parts.push("Closing".into());
            }
            Some(parts.join(" + "))
        }
        Devotion::JesusPrayer => {
            if p.opening && p.closing {
                return None;
            }
            let mut parts: Vec<String> = Vec::new();
            if p.opening {
                parts.push("Opening".into());
            }
            parts.push(format!("{} Knots", beads::ROPE_KNOTS));
            if p.closing {
                parts.push("Closing".into());
            }
            Some(parts.join(" + "))
        }
        Devotion::TheotokosRule => {
            let d = rule_decades(p);
            if p.rule_day == 0 && p.opening && p.closing {
                return None;
            }
            let mut parts: Vec<String> = Vec::new();
            if p.rule_day > 0 {
                parts.push(format!("Day {}", p.rule_day));
            }
            parts.push(format!("Decades {} to {}", d.start(), d.end()));
            Some(parts.join(" - "))
        }
        Devotion::Own => None,
    }
}

/// Who is heard, and which models speak, as a title says them: "Imperial - Male
/// with Will", then "Eleven v4". More than three voices are counted, not named.
fn heard_words(scenes: &[Scene]) -> Vec<String> {
    fn add(list: &mut Vec<String>, name: &str) {
        let name = name.trim();
        if !name.is_empty() && !list.iter().any(|n| n == name) {
            list.push(name.to_string());
        }
    }
    let (mut lead, mut answer, mut models): (Vec<String>, Vec<String>, Vec<String>) = (Vec::new(), Vec::new(), Vec::new());
    for s in scenes.iter().filter(|s| s.kind == SceneKind::Prayer && s.voice.on && !s.muted && !s.lines.is_empty()) {
        if s.voice.recording.as_deref().is_some_and(|r| !r.trim().is_empty()) {
            add(&mut lead, "own recording");
            continue;
        }
        add(&mut lead, s.speaker.as_deref().unwrap_or(&s.voice.name));
        if let (Some(_), Some(second)) = (s.response_from, &s.voice.respond) {
            add(&mut answer, second);
        }
        add(&mut models, &model_words(&s.voice.model));
    }
    if lead.is_empty() {
        return vec!["no voice".into()];
    }
    let mut all = lead.clone();
    for second in &answer {
        add(&mut all, second);
    }
    let who = if all.len() > 3 {
        format!("{} voices", all.len())
    } else if answer.is_empty() {
        lead.join(" + ")
    } else {
        format!("{} with {}", lead.join(" + "), answer.join(" + "))
    };
    let mut out = vec![who];
    match models.len() {
        0 => {}
        1 | 2 => out.push(models.join(" + ")),
        n => out.push(format!("{n} models")),
    }
    out
}

/// The setup's own name, unless all it does is name a set of mysteries. Those
/// are said already, and a setup started from "Luminous Mysteries" may have
/// been turned to another set since.
fn own_name(setup: &Setup) -> Option<&str> {
    let own = setup.name.trim();
    let names_a_set = own.eq_ignore_ascii_case("Today's Mysteries") || prayers::SETS.iter().any(|s| own.eq_ignore_ascii_case(&format!("{} Mysteries", s.name)));
    (!own.is_empty() && !names_a_set).then_some(own)
}

/// What the video is, said in full, so two videos that differ in the prayer,
/// the part, the voice, the model or the screen never look alike in a folder
/// or a player. The day it is made comes first, year then month then day, so
/// a folder sorted by name is in the order the videos were made, and a video
/// made again on a later day does not replace the earlier one.
/// A file name the setup gives is used as it is, with no day added.
fn full_title(setup: &Setup, set_name: &str, scenes: &[Scene], width: u32, height: u32, today: chrono::NaiveDate) -> String {
    if let Some(own) = setup.output.file_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        return own.to_string();
    }
    let mut what: Vec<String> = Vec::new();
    let mut add = |words: &str| {
        let words = words.trim();
        if !words.is_empty() && !what.iter().any(|w| w.eq_ignore_ascii_case(words)) {
            what.push(words.to_string());
        }
    };
    add(&setup.prayers.title_or_usual());
    if setup.prayers.devotion == Devotion::Rosary {
        add(&format!("{set_name} Mysteries"));
    }
    if let Some(part) = part_words(setup) {
        add(&part);
    }
    // The setup's own name, when it has one.
    if let Some(own) = own_name(setup) {
        add(own);
    }
    let mut how = heard_words(scenes);
    // The screen matters only when there is a picture to look at.
    if setup.output.video {
        how.push(format!("{width}x{height}"));
    }
    format!("{} {} ({})", today.format("%Y-%m-%d"), what.join(" - "), how.join(", "))
}

pub fn build(setup: &Setup, ctx: &Context) -> Result<Plan> {
    setup.check()?;
    let devotion = setup.prayers.devotion;
    let set = set_info(setup, ctx);
    let set_label = if devotion == Devotion::Rosary { format!("{} Mysteries", set.name) } else { set.name.clone() };
    let steps = match devotion {
        Devotion::Rosary => rosary_steps(setup, &set, &set_label),
        Devotion::JesusPrayer => rope_steps(setup, &set_label),
        Devotion::Own => own_steps(setup, &set_label),
        Devotion::TheotokosRule => rule_steps(setup, &set_label),
        Devotion::Chaplet => chaplet_steps(setup, &set, &set_label),
    };
    let title = setup.prayers.title_or_usual();
    let cascade = Cascade::new(setup)?;
    let total = steps.len();
    let (width, height) = setup.screen.size()?;
    let mut warnings: Vec<String> = Vec::new();
    let mut missing: BTreeSet<String> = BTreeSet::new();

    let mut picture = |style: &Style, _warnings: &mut Vec<String>| -> Option<PictureDraw> {
        let p = &style.picture;
        let file = p.file.as_deref().map(str::trim).filter(|f| !f.is_empty())?;
        if !p.show {
            return None;
        }
        match find_file(file, &ctx.search, &PICTURE_ENDINGS) {
            Some(path) => Some(PictureDraw {
                file: path.to_string_lossy().replace('\\', "/"),
                focus: p.focus.clone(),
                zoom: p.zoom,
                credit: if p.show_credit { p.credit.clone() } else { String::new() },
                place: p.place,
            }),
            None => {
                missing.insert(file.to_string());
                None
            }
        }
    };

    let mut scenes: Vec<Scene> = Vec::with_capacity(total + 2);

    // The opening title.
    let style = cascade.style("intro", None, None, None)?;
    let p = &setup.prayers;
    let whole = match devotion {
        Devotion::Rosary | Devotion::Chaplet => p.opening && p.closing && p.first_decade == 1 && p.last_decade == 5,
        Devotion::TheotokosRule => p.opening && p.closing,
        Devotion::JesusPrayer | Devotion::Own => true,
    };
    let default_marker = Colors { mode: style.colors.mode, ..Colors::default() }.palette().marker;
    let marker_word = if style.colors.palette().marker.eq_ignore_ascii_case(&default_marker) { "gold" } else { "bright" };
    let mut intro_lines = match devotion {
        Devotion::Rosary | Devotion::TheotokosRule | Devotion::Chaplet => vec![format!("Follow the {marker_word} bead.")],
        Devotion::JesusPrayer => vec![format!("Follow the {marker_word} knot.")],
        Devotion::Own => vec![],
    };
    if setup.voice.on {
        intro_lines.push("Pray along with the voice.".into());
    } else if devotion == Devotion::Own {
        intro_lines.push("Pray along with the words.".into());
    }
    // The opening title is also the small picture a phone's gallery shows for the
    // video. So it says what the video is, and when to pray it, in its biggest
    // words: the mysteries as the title, and the days in the gold-edged box.
    let mut intro_title = title.clone();
    let mut intro_label = set_label.clone();
    let mut intro_when: Option<Announce> = None;
    let (intro_place, intro_name) = match devotion {
        Devotion::Rosary => {
            intro_title = set_label.clone();
            intro_label = title.clone();
            if !set.days.is_empty() {
                intro_when = Some(Announce { lead: "Pray it on".into(), say: set.days.clone() });
            }
            // Inside the loop: the setup's own name, so two videos of the same
            // mysteries can be told apart. With no name of its own, the days again.
            let name = match own_name(setup).filter(|own| !own.eq_ignore_ascii_case(&title) && !own.eq_ignore_ascii_case(&set_label)) {
                Some(own) => own.to_string(),
                None if set.days.is_empty() => String::new(),
                None => format!("Prayed on {}", set.days),
            };
            (title.clone(), name)
        }
        Devotion::JesusPrayer => (format!("A prayer rope of {} knots", beads::ROPE_KNOTS), format!("{} knots", beads::ROPE_KNOTS)),
        Devotion::TheotokosRule => {
            let d = rule_decades(p);
            let round = if p.rule_day == 0 { "Three times round the rosary".to_string() } else { "Once round the rosary".to_string() };
            if p.rule_day > 0 {
                intro_when = Some(Announce { lead: "Fifty a day, for three days".into(), say: format!("Day {} of 3", p.rule_day) });
            }
            (format!("Decades {} to {}, {} prayers", d.start(), d.end(), (d.end() - d.start() + 1) as u32 * 10), round)
        }
        Devotion::Own => (String::new(), String::new()),
        // Inside the loop: the setup's own name, when it says more than the title does.
        Devotion::Chaplet => ("On the rosary's beads".to_string(), own_name(setup).filter(|own| !own.eq_ignore_ascii_case(&title)).unwrap_or_default().to_string()),
    };
    scenes.push(Scene {
        id: "intro".into(),
        kind: SceneKind::Intro,
        number: None,
        section: "intro".into(),
        mystery: None,
        prayer: None,
        bead: None,
        place: intro_place,
        title: intro_title,
        lines: intro_lines,
        show_lines: true,
        pip: None,
        label: None,
        announce: intro_when,
        hint: None,
        count: format!("{total} prayers"),
        progress: 0.0,
        center: Center { label: intro_label, number: None, name: intro_name },
        picture: picture(&style, &mut warnings),
        colors: style.colors.palette(),
        picture_choice: style.picture.clone(),
        color_choice: style.colors.clone(),
        words: style.words,
        voice: style.voice,
        speaker: None,
        pace: style.pace,
        say_first: None,
        response_from: None,
        muted: false,
        bell: false,
        silence: 0.0,
        chapter: Some(title.clone()),
        seconds: setup.pace.intro,
        here: None,
        next_move: None,
    });

    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut last_section = String::new();
    // Voices taking turns: for each list of voices, whose turn it is and which section they last led.
    let mut leaders: HashMap<String, (Turns, String)> = HashMap::new();
    // The section of the last prayer, and whether the bell was asked for there.
    // The bell rings where a choice of it begins, not on every prayer it covers.
    let mut bell_before: Option<(String, bool)> = None;
    for (i, st) in steps.into_iter().enumerate() {
        let bead = Some(st.bead.clone()).filter(|b| !b.is_empty());
        let style = cascade.style(&st.section, st.mystery, Some(&st.prayer), bead.as_deref())?;
        let info = st.mystery.map(|d| &set.items[(d - 1) as usize]);
        let first_time = seen.insert(if matches!(st.prayer.as_str(), "extra" | "reading" | "own" | "silence") { format!("{}:{}", st.prayer, st.title) } else { st.prayer.clone() });
        let show_lines = match style.words.text {
            TextMode::Always => true,
            TextMode::First => first_time,
            TextMode::Never => false,
        };
        let announce = match (info, st.mystery, style.words.mystery_name) {
            // Your own prayers on the rosary have decades, not mysteries, and a decade may have no name.
            (Some(info), Some(_), true) if devotion == Devotion::Chaplet && info.name.is_empty() => None,
            (Some(info), Some(d), true) if devotion == Devotion::Chaplet => Some(Announce { lead: format!("The {} decade", ORDINAL[(d - 1) as usize]), say: info.name.clone() }),
            (Some(info), Some(d), true) => Some(Announce { lead: format!("The {} {} Mystery", ORDINAL[(d - 1) as usize], set.name), say: info.name.clone() }),
            _ => None,
        };
        let say_first = match (info, st.mystery) {
            (Some(info), Some(_)) if devotion == Devotion::Chaplet && st.announce && info.name.is_empty() => st.say.clone().filter(|_| style.voice.on),
            (Some(info), Some(d)) if devotion == Devotion::Chaplet && st.announce && style.voice.on && style.voice.announce => {
                Some(format!("The {} decade. {}.", ORDINAL[(d - 1) as usize], info.name.trim_end_matches('.')))
            }
            (Some(info), Some(d)) if st.announce && style.voice.on && style.voice.announce => {
                Some(format!("The {} {} Mystery. {}.", ORDINAL[(d - 1) as usize], set.name, info.name.trim_end_matches('.')))
            }
            _ => st.say.clone().filter(|_| style.voice.on),
        };
        // On a prayer rope the big number in the loop is the counter.
        let center = if devotion == Devotion::JesusPrayer && !style.words.counter { Center { number: None, ..st.center.clone() } } else { st.center.clone() };
        let muted = style.voice.drop_after > 0 && st.mystery.is_some() && st.prayer == "hailmary" && st.pip.is_some_and(|p| p[0] > style.voice.drop_after);
        let names = style.voice.names();
        let speaker = if style.voice.on && !style.voice.has_id() && names.len() > 1 {
            let key = format!("{}|{:?}|{}", names.join(VOICE_JOIN).to_lowercase(), style.voice.turn_every, style.voice.shuffle);
            let (turns, led) = leaders.entry(key.clone()).or_insert_with(|| (Turns::new(names.len() as u32, style.voice.shuffle, &key), String::new()));
            let pick = match style.voice.turn_every {
                // Where the voice has dropped out nobody speaks, so nobody's turn is used up.
                TurnEvery::Prayer if muted => turns.again(),
                TurnEvery::Prayer => turns.next(),
                TurnEvery::Decade if *led != st.section => {
                    *led = st.section.clone();
                    turns.next()
                }
                TurnEvery::Decade => turns.again(),
            };
            Some(names[pick as usize].clone())
        } else {
            None
        };
        let chapter = if st.section != last_section {
            last_section = st.section.clone();
            Some(st.chapter.clone())
        } else {
            None
        };
        let bell = style.pace.bell && !matches!(&bell_before, Some((section, true)) if *section == st.section);
        bell_before = Some((st.section.clone(), style.pace.bell));
        let mut seconds = if st.lines.is_empty() {
            // Silence, perhaps after a few words said first.
            st.silence + say_first.as_ref().map(|t| style.pace.before + spoken_seconds(std::slice::from_ref(t), style.voice.speed) + style.pace.after).unwrap_or(0.0)
        } else if style.voice.on {
            let mut s = style.pace.before + spoken_seconds(&st.lines, style.voice.speed) + style.pace.after + st.silence;
            if let Some(text) = &say_first {
                // The mystery's name is a guess of its own, as it always was. Other words are counted.
                let said = if st.announce { 2.4 / style.voice.speed.max(0.1) } else { spoken_seconds(std::slice::from_ref(text), style.voice.speed) };
                s += said + style.pace.announce_gap + style.pace.think;
            }
            s
        } else {
            (st.lines.len() as f32 * style.pace.seconds_per_line).max(style.pace.min_seconds) + st.silence
        };
        if bell {
            seconds += BELL_LEAD;
        }
        let here = bead.as_deref().filter(|_| style.words.guide).and_then(here_words);
        scenes.push(Scene {
            id: format!("{i:03}"),
            kind: SceneKind::Prayer,
            number: Some(i + 1),
            place: if style.words.place {
                // With the big words for beginners, the bead is said there already.
                // A reading keeps its place line: it is the reading's reference.
                let said_big = here.is_some() && st.prayer != "reading";
                match st.mystery {
                    Some(d) if said_big => format!("Decade {d}"),
                    Some(d) => format!("Decade {d} · {}", st.place),
                    None if said_big => String::new(),
                    None => st.place,
                }
            } else {
                String::new()
            },
            section: st.section,
            mystery: st.mystery,
            prayer: Some(st.prayer),
            bead,
            title: st.title,
            lines: st.lines,
            show_lines,
            pip: st.pip.filter(|_| style.words.counter),
            label: st.label.filter(|_| style.words.optional_label),
            announce,
            hint: st.hint.filter(|_| style.words.hints),
            count: format!("Prayer {} of {total}", i + 1),
            progress: (i + 1) as f32 / total as f32,
            center,
            picture: picture(&style, &mut warnings),
            colors: style.colors.palette(),
            picture_choice: style.picture.clone(),
            color_choice: style.colors.clone(),
            words: style.words,
            voice: style.voice,
            speaker,
            pace: style.pace,
            say_first,
            response_from: st.response_from,
            muted,
            bell,
            silence: st.silence,
            chapter,
            seconds,
            here,
            next_move: None,
        });
    }

    // The ending.
    let style = cascade.style("outro", None, None, None)?;
    let ending = match devotion {
        Devotion::Rosary if whole => "That is the whole rosary.",
        Devotion::Rosary => "That is the end of this part.",
        Devotion::JesusPrayer => "That is one round of the prayer rope.",
        Devotion::Own => "That is the end of the prayers.",
        Devotion::TheotokosRule if p.rule_day == 0 => "That is the whole Rule of the Theotokos, all 150.",
        Devotion::TheotokosRule => "That is today's fifty of the Rule of the Theotokos.",
        Devotion::Chaplet if whole => "That is once round the beads.",
        Devotion::Chaplet => "That is the end of this part.",
    };
    scenes.push(Scene {
        id: "outro".into(),
        kind: SceneKind::Outro,
        number: None,
        section: "outro".into(),
        mystery: None,
        prayer: None,
        bead: None,
        place: "Finished".into(),
        title: "Amen.".into(),
        lines: vec![ending.into()],
        show_lines: true,
        pip: None,
        label: None,
        announce: None,
        hint: None,
        count: format!("All {total} prayers said"),
        progress: 1.0,
        center: Center { label: set_label.clone(), number: None, name: "Finished".into() },
        picture: picture(&style, &mut warnings),
        colors: style.colors.palette(),
        picture_choice: style.picture.clone(),
        color_choice: style.colors.clone(),
        words: style.words,
        voice: style.voice,
        speaker: None,
        pace: style.pace,
        say_first: None,
        response_from: None,
        muted: false,
        bell: false,
        silence: 0.0,
        chapter: None,
        seconds: setup.pace.outro,
        here: None,
        next_move: None,
    });

    drop(picture);
    if !missing.is_empty() {
        let names: Vec<&str> = missing.iter().map(String::as_str).collect();
        let instead = match devotion {
            Devotion::Rosary => "The loop of beads will hold the mystery's name there instead.",
            Devotion::TheotokosRule => "The loop of beads will hold the decade's name there instead.",
            Devotion::JesusPrayer => "The loop of knots will hold the count there instead.",
            Devotion::Own => "The name of the part is shown there instead.",
            Devotion::Chaplet => "The loop of beads will hold the decade's name there instead.",
        };
        warnings.push(format!("{} not found: {}. {instead}", if names.len() == 1 { "Picture" } else { "Pictures" }, names.join(", ")));
    }

    // For beginners: at the end of each prayer, where to move next.
    for i in 0..scenes.len().saturating_sub(1) {
        let (a, b) = (&scenes[i], &scenes[i + 1]);
        if !matches!(a.kind, SceneKind::Intro | SceneKind::Prayer) || b.kind != SceneKind::Prayer {
            continue;
        }
        let Some(to) = b.bead.clone() else { continue };
        let say = a.voice.on && a.voice.say_moves;
        if !(a.words.guide || a.pace.click || say) {
            continue;
        }
        let from = if a.kind == SceneKind::Intro { None } else { a.bead.as_deref() };
        let Some((show, said)) = move_words(from, &to) else { continue };
        let extra = MOVE_HOLD + if say { CLICK_LEAD + spoken_seconds(&[said.to_string()], a.voice.speed) } else { 0.0 };
        let m = Move { to, show: show.into(), say: say.then(|| said.into()), click: a.pace.click, guide: a.words.guide };
        // The opening title's time is its whole length already; a prayer's is a guess from its words.
        let guessed = a.kind == SceneKind::Prayer;
        scenes[i].next_move = Some(m);
        if guessed {
            scenes[i].seconds += extra;
        }
    }

    let mut first_scene: BTreeMap<String, usize> = BTreeMap::new();
    for (i, sc) in scenes.iter().enumerate() {
        if let Some(b) = &sc.bead {
            first_scene.entry(b.clone()).or_insert(i);
        }
    }
    let seconds = scenes.iter().map(|s| s.seconds).sum();
    let name = match setup.name.trim() {
        "" if devotion == Devotion::Rosary => format!("{} Mysteries", set.name),
        "" => title.clone(),
        own => own.to_string(),
    };
    let full = full_title(setup, &set.name, &scenes, width, height, ctx.today);
    Ok(Plan {
        devotion,
        name,
        title: full,
        set_key: set.key,
        set_name: set.name,
        stage: Stage {
            width,
            height,
            safe: setup.screen.safe,
            fps: setup.screen.fps,
            drawing: beads::drawing(devotion, setup.beads.kind, setup.beads.direction),
            beads: setup.beads.clone(),
            first_scene,
        },
        scenes,
        prayer_count: total,
        seconds,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::from_doc;
    use serde_json::json;

    fn ctx() -> Context {
        // A Thursday, so "today" means Luminous.
        Context { today: chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(), search: vec![] }
    }

    fn plan(doc: serde_json::Value) -> Plan {
        build(&from_doc(&doc).unwrap(), &ctx()).unwrap()
    }

    /// What a person is told when a setup cannot be made.
    fn setup_error(doc: serde_json::Value) -> String {
        match from_doc(&doc) {
            Err(e) => e.to_string(),
            Ok(s) => build(&s, &ctx()).err().map(|e| e.to_string()).unwrap_or_default(),
        }
    }

    fn prayers_of(p: &Plan) -> Vec<(String, String)> {
        p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).map(|s| (s.bead.clone().unwrap(), s.prayer.clone().unwrap())).collect()
    }

    #[test]
    fn the_whole_rosary_is_75_prayers_in_the_right_order() {
        let p = plan(json!({}));
        let got = prayers_of(&p);
        assert_eq!(got.len(), 75);
        assert_eq!(p.scenes.len(), 77, "75 prayers, an opening title and an ending");

        // The table in CLAUDE.md, row by row.
        let mut want: Vec<(String, String)> = Vec::new();
        let mut row = |bead: &str, prayer: &str| want.push((bead.to_string(), prayer.to_string()));
        row("cross", "sign");
        row("cross", "creed");
        row("p1", "ourfather");
        row("p2", "hailmary");
        row("p3", "hailmary");
        row("p4", "hailmary");
        row("g0", "glorybe");
        for d in 1..=5 {
            row(&if d == 1 { "p5".to_string() } else { format!("L{d}") }, "ourfather");
            for b in 1..=10 {
                row(&format!("d{d}b{b}"), "hailmary");
            }
            row(&format!("g{d}"), "glorybe");
            row(&format!("g{d}"), "fatima");
        }
        row("medal", "hhq");
        row("medal", "closing");
        row("cross", "sign");
        assert_eq!(got, want);

        let count = |k: &str| got.iter().filter(|(_, p)| p == k).count();
        assert_eq!(count("hailmary"), 53);
        assert_eq!(count("ourfather"), 6);
        assert_eq!(count("glorybe"), 6);
    }

    #[test]
    fn every_bead_is_prayed_on() {
        let p = plan(json!({}));
        for spot in &p.stage.drawing.spots {
            assert!(p.stage.first_scene.contains_key(&spot.id), "nothing is prayed on {}", spot.id);
        }
    }

    #[test]
    fn optional_prayers_are_labelled_and_can_be_left_out() {
        let p = plan(json!({}));
        let labelled: Vec<&str> = p.scenes.iter().filter(|s| s.label.is_some()).map(|s| s.prayer.as_deref().unwrap()).collect();
        assert_eq!(labelled.iter().filter(|k| **k == "fatima").count(), 5);
        assert_eq!(labelled.iter().filter(|k| **k == "closing").count(), 1);
        assert_eq!(labelled.len(), 6);

        let p = plan(json!({ "prayers": { "fatima": false, "closingPrayer": false } }));
        assert_eq!(p.prayer_count, 69);
        assert!(p.scenes.iter().all(|s| s.label.is_none()));
    }

    #[test]
    fn today_picks_the_mysteries_for_the_day() {
        assert_eq!(plan(json!({})).set_key, "luminous");
        assert_eq!(plan(json!({ "prayers": { "mysteries": "joyful" } })).set_key, "joyful");
        let p = plan(json!({ "prayers": { "mysteries": "sorrowful" } }));
        let first = p.scenes.iter().find(|s| s.say_first.is_some()).unwrap();
        assert_eq!(first.say_first.as_deref(), Some("The first Sorrowful Mystery. The Agony in the Garden."));
        assert_eq!(first.prayer.as_deref(), Some("ourfather"));
        assert_eq!(p.scenes.iter().filter(|s| s.say_first.is_some()).count(), 5);
    }

    #[test]
    fn the_narrowest_choice_wins() {
        // The example in docs/what-you-can-change.md.
        let p = plan(json!({
            "voice": { "name": "One" },
            "rules": [
                { "for": { "bead": "cross", "section": "closing" }, "set": { "voice": { "name": "Four" } } },
                { "for": { "mystery": 3 }, "set": { "voice": { "name": "Three" } } },
                { "for": { "prayer": "ourfather" }, "set": { "voice": { "name": "Two" } } }
            ]
        }));
        let voice = |bead: &str, prayer: &str| p.scenes.iter().rev().find(|s| s.bead.as_deref() == Some(bead) && s.prayer.as_deref() == Some(prayer)).unwrap().voice.name.clone();
        assert_eq!(voice("d1b4", "hailmary"), "One", "whole video");
        assert_eq!(voice("d3b4", "hailmary"), "Three", "one mystery beats the whole video");
        assert_eq!(voice("L2", "ourfather"), "Two", "one kind of prayer");
        assert_eq!(voice("L3", "ourfather"), "Two", "a kind of prayer is narrower than a mystery");
        assert_eq!(voice("cross", "sign"), "Four", "one bead beats everything");
        // The other settings are not disturbed.
        assert!(p.scenes.iter().all(|s| s.voice.speed == 1.0 && s.pace.after == 0.70));
    }

    #[test]
    fn several_voices_take_turns() {
        let leads = |p: &Plan, prayer: &str| -> Vec<String> { p.scenes.iter().filter(|s| s.prayer.as_deref() == Some(prayer)).map(|s| s.speaker.clone().unwrap_or_default()).collect() };

        // One voice: nobody takes turns.
        assert!(plan(json!({})).scenes.iter().all(|s| s.speaker.is_none()));

        // Two voices, a new one on every prayer.
        let p = plan(json!({ "voice": { "name": "Ann + Ben" } }));
        let all: Vec<&str> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).map(|s| s.speaker.as_deref().unwrap()).collect();
        assert_eq!(all.len(), 75);
        assert!(all.chunks(2).all(|c| c[0] == "Ann" && c.get(1).is_none_or(|b| *b == "Ben")), "they alternate, Ann first");

        // Only the Hail Marys take turns: three voices go round, whatever comes between.
        let p = plan(json!({ "rules": [{ "for": { "prayer": "hailmary" }, "set": { "voice": { "name": "Ann + Ben + Cat" } } }] }));
        let hm = leads(&p, "hailmary");
        assert_eq!(hm[..7], ["Ann", "Ben", "Cat", "Ann", "Ben", "Cat", "Ann"]);
        assert!(leads(&p, "ourfather").iter().all(String::is_empty), "the Our Father keeps the one voice");

        // One voice for each decade. The opening and closing count as a turn each.
        let p = plan(json!({ "voice": { "name": "Ann + Ben", "turnEvery": "decade" } }));
        let by_section: Vec<(String, String)> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).map(|s| (s.section.clone(), s.speaker.clone().unwrap())).collect();
        for (section, who) in &by_section {
            let want = if matches!(section.as_str(), "opening" | "decade-2" | "decade-4" | "closing") { "Ann" } else { "Ben" };
            assert_eq!(who, want, "{section}");
        }

        // A narrower single voice ends the turn-taking for its part.
        let p = plan(json!({ "voice": { "name": "Ann + Ben" }, "rules": [{ "for": { "mystery": 2 }, "set": { "voice": { "name": "Cat" } } }] }));
        assert!(p.scenes.iter().filter(|s| s.mystery == Some(2)).all(|s| s.speaker.is_none() && s.voice.name == "Cat"));
        assert!(p.scenes.iter().filter(|s| s.mystery == Some(3)).all(|s| s.speaker.is_some()));

        // An exact voice id leads alone.
        let p = plan(json!({ "voice": { "name": "Ann + Ben", "id": "abc123" } }));
        assert!(p.scenes.iter().all(|s| s.speaker.is_none()));
    }

    #[test]
    fn a_voice_that_has_dropped_out_does_not_use_up_a_turn() {
        let p = plan(json!({ "voice": { "name": "Ann + Ben + Cat", "dropAfter": 2 }, "prayers": { "opening": false, "closing": false, "firstDecade": 1, "lastDecade": 1, "fatima": false } }));
        // Our Father (Ann), Hail Mary 1 (Ben), Hail Mary 2 (Cat), eight silent ones, Glory Be (Ann).
        let who: Vec<(&str, bool)> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).map(|s| (s.speaker.as_deref().unwrap(), s.muted)).collect();
        assert_eq!(who[0], ("Ann", false));
        assert_eq!(who[1], ("Ben", false));
        assert_eq!(who[2], ("Cat", false));
        assert!(who[3..11].iter().all(|w| *w == ("Cat", true)));
        assert_eq!(who[11], ("Ann", false));
    }

    #[test]
    fn a_section_is_wider_than_a_mystery() {
        let p = plan(json!({ "rules": [
            { "for": { "mystery": 2 }, "set": { "words": { "size": 1.2 } } },
            { "for": { "section": "decade-2" }, "set": { "words": { "size": 0.8 } } }
        ] }));
        let s = p.scenes.iter().find(|s| s.bead.as_deref() == Some("d2b1")).unwrap();
        assert_eq!(s.words.size, 1.2);
    }

    #[test]
    fn one_decade_on_its_own() {
        let p = plan(json!({ "prayers": { "opening": false, "closing": false, "firstDecade": 3, "lastDecade": 3 } }));
        assert_eq!(p.prayer_count, 13);
        let first = &p.scenes[1];
        assert_eq!((first.bead.as_deref(), first.prayer.as_deref()), (Some("L3"), Some("ourfather")));
        assert_eq!(p.scenes.last().unwrap().lines[0], "That is the end of this part.");
    }

    #[test]
    fn glory_be_on_the_next_big_bead() {
        let p = plan(json!({ "prayers": { "gloryBe": "next-bead" } }));
        let glory: Vec<&str> = p.scenes.iter().filter(|s| s.prayer.as_deref() == Some("glorybe")).map(|s| s.bead.as_deref().unwrap()).collect();
        assert_eq!(glory, ["p5", "L2", "L3", "L4", "L5", "medal"]);
    }

    #[test]
    fn the_voice_can_drop_out_and_text_can_show_once() {
        let p = plan(json!({ "voice": { "dropAfter": 3 }, "words": { "text": "first" } }));
        let decade2: Vec<&Scene> = p.scenes.iter().filter(|s| s.mystery == Some(2) && s.prayer.as_deref() == Some("hailmary")).collect();
        assert_eq!(decade2.iter().filter(|s| s.muted).count(), 7);
        assert!(!decade2[2].muted && decade2[3].muted);
        // The three opening Hail Marys are never dropped.
        assert!(p.scenes.iter().filter(|s| s.section == "opening").all(|s| !s.muted));
        // The Hail Mary's words show the first time only. The lines are still there for the voice.
        let hail: Vec<&Scene> = p.scenes.iter().filter(|s| s.prayer.as_deref() == Some("hailmary")).collect();
        assert!(hail[0].show_lines && !hail[1].show_lines && hail[1].lines.len() == 8);
    }

    #[test]
    fn beginners_are_told_where_to_move() {
        let p = plan(json!({ "words": { "guide": true }, "prayers": { "readings": { "2": "A scene." } } }));
        // The move after the last prayer said on a bead.
        let after = |bead: &str| {
            let i = p.scenes.iter().rposition(|s| s.bead.as_deref() == Some(bead)).unwrap();
            p.scenes[i].next_move.as_ref().map(|m| m.show.clone())
        };
        let first_on = |bead: &str| p.scenes.iter().position(|s| s.bead.as_deref() == Some(bead)).unwrap();
        assert_eq!(p.scenes[0].next_move.as_ref().map(|m| m.show.as_str()), Some("Hold the cross"), "from the opening title");
        assert_eq!(p.scenes[first_on("cross")].next_move.as_ref().map(|m| m.show.as_str()), Some("Stay on the cross"), "the Creed is said there too");
        assert_eq!(p.scenes[first_on("cross") + 1].next_move.as_ref().map(|m| m.show.as_str()), Some("Move to the big bead"));
        assert_eq!(after("p1").as_deref(), Some("Move to the first small bead"));
        assert_eq!(after("p2"), None, "from one small bead to the next goes without saying");
        assert_eq!(after("d2b5"), None);
        assert_eq!(after("p4").as_deref(), Some("Move to the chain, between the beads"));
        assert_eq!(after("d1b10").as_deref(), Some("Move to the chain, between the beads"));
        assert_eq!(after("g1").as_deref(), Some("Move to the big bead"));
        assert_eq!(after("g5").as_deref(), Some("Move to the medal"));
        assert_eq!(after("medal").as_deref(), Some("Back to the cross"));
        // A reading is heard on the big bead, and the Our Father is said on the same one.
        let reading = p.scenes.iter().position(|s| s.prayer.as_deref() == Some("reading")).unwrap();
        assert_eq!(p.scenes[reading].next_move.as_ref().map(|m| m.show.as_str()), Some("Stay on this bead"));
        assert_eq!(p.scenes[reading].place, "Decade 2 · John 2:1-11", "a reading keeps its reference");
        // The last prayer has nowhere to go.
        let last = p.scenes.iter().rposition(|s| s.kind == SceneKind::Prayer).unwrap();
        assert!(p.scenes[last].next_move.is_none());
        // The big words for each bead, and the small line no longer says it twice.
        let here = |bead: &str| p.scenes[first_on(bead)].here.clone();
        assert_eq!(here("cross").as_deref(), Some("The cross"));
        assert_eq!(here("p2").as_deref(), Some("First small bead, 1 of 3"));
        assert_eq!(here("p3").as_deref(), Some("Small bead 2 of 3"));
        assert_eq!(here("p4").as_deref(), Some("Last small bead, 3 of 3"));
        assert_eq!(here("L2").as_deref(), Some("Big bead"));
        assert_eq!(here("d3b1").as_deref(), Some("First small bead, 1 of 10"));
        assert_eq!(here("d3b4").as_deref(), Some("Small bead 4 of 10"));
        assert_eq!(here("d3b10").as_deref(), Some("Last small bead, 10 of 10"));
        assert_eq!(here("g2").as_deref(), Some("The chain, no bead"));
        assert_eq!(here("medal").as_deref(), Some("The medal"));
        assert_eq!(p.scenes[first_on("d3b10")].place, "Decade 3");
        // Seen only: nothing is said, and there is no click.
        assert!(p.scenes.iter().filter_map(|s| s.next_move.as_ref()).all(|m| m.guide && m.say.is_none() && !m.click));

        // Off unless asked for.
        let plain = plan(json!({}));
        assert!(plain.scenes.iter().all(|s| s.next_move.is_none() && s.here.is_none()));
        assert_eq!(plain.scenes[plain.scenes.iter().position(|s| s.bead.as_deref() == Some("d3b10")).unwrap()].place, "Decade 3 · Small bead 10 of 10");
        // Said aloud, with nothing on screen.
        let said = plan(json!({ "voice": { "sayMoves": true } }));
        let m = said.scenes.iter().find(|s| s.bead.as_deref() == Some("d1b10")).and_then(|s| s.next_move.clone()).unwrap();
        assert_eq!((m.say.as_deref(), m.guide, m.click), (Some("Hold the chain, between the beads."), false, false));
        assert!(said.scenes.iter().all(|s| s.here.is_none()));
        // With no voice there is nothing to say it.
        let quiet = plan(json!({ "voice": { "on": false, "sayMoves": true } }));
        assert!(quiet.scenes.iter().all(|s| s.next_move.is_none()));

        // On a prayer rope: knots.
        let rope = plan(json!({ "prayers": { "devotion": "jesus-prayer" }, "words": { "guide": true } }));
        let after = |bead: &str| {
            let i = rope.scenes.iter().rposition(|s| s.bead.as_deref() == Some(bead)).unwrap();
            rope.scenes[i].next_move.as_ref().map(|m| m.show.clone())
        };
        assert_eq!(rope.scenes[rope.scenes.iter().position(|s| s.bead.as_deref() == Some("cross")).unwrap()].next_move.as_ref().map(|m| m.show.as_str()), Some("Move to the first knot"));
        assert_eq!(after("k1"), None, "from one knot to the next goes without saying");
        assert_eq!(after("k33").as_deref(), Some("Back to the cross"));
        let here = |bead: &str| rope.scenes[rope.scenes.iter().position(|s| s.bead.as_deref() == Some(bead)).unwrap()].here.clone();
        assert_eq!(here("k5").as_deref(), Some("Knot 5 of 33"));
        assert_eq!(here("k33").as_deref(), Some("Last knot, 33 of 33"));
    }

    #[test]
    fn the_rule_of_the_theotokos_goes_once_round_the_rosary_a_day() {
        let p = plan(json!({ "prayers": { "devotion": "theotokos-rule" } }));
        let prayers: Vec<(&str, &str, &str)> = p
            .scenes
            .iter()
            .filter(|s| s.kind == SceneKind::Prayer)
            .map(|s| (s.section.as_str(), s.prayer.as_deref().unwrap(), s.bead.as_deref().unwrap()))
            .collect();
        // The Our Father and "The door of compassion" on the medal; five decades of ten,
        // each followed by its remembrance and petition; "The door of compassion" again.
        assert_eq!(prayers.len(), 2 + 5 * (10 + 2) + 1);
        assert_eq!(prayers[0], ("opening", "ourfather", "medal"));
        assert_eq!(prayers[1], ("opening", "door", "medal"));
        assert_eq!(prayers[2], ("decade-1", "theotokos", "d1b1"));
        assert_eq!(prayers[11], ("decade-1", "theotokos", "d1b10"));
        assert_eq!(prayers[12], ("decade-1", "remember", "L2"));
        assert_eq!(prayers[13], ("decade-1", "petition", "L2"));
        // The fifth decade's remembrance is back on the medal, where the loop began.
        assert_eq!(prayers[2 + 4 * 12 + 10], ("decade-5", "remember", "medal"));
        assert_eq!(*prayers.last().unwrap(), ("closing", "door", "medal"));
        assert_eq!(p.prayer_count, 63);
        let first = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("theotokos")).unwrap();
        assert_eq!(first.pip, Some([1, 10]));
        assert_eq!(first.center.name, "The Nativity of the Theotokos");
        assert_eq!(first.center.number.as_deref(), Some("1"));
        assert_eq!(first.lines.join(" "), prayers::prayer("theotokos").unwrap().lines.join(" "));
        let petition = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("petition")).unwrap();
        assert!(petition.hint.as_deref().unwrap().contains("(names)"));
        assert!(p.title.contains("The Rule of the Theotokos - Day 1 - Decades 1 to 5"), "{}", p.title);

        // Day 2: the next five decades, on the same beads.
        let p = plan(json!({ "prayers": { "devotion": "theotokos-rule", "ruleDay": 2 } }));
        let first = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("theotokos")).unwrap();
        assert_eq!((first.section.as_str(), first.bead.as_deref()), ("decade-6", Some("d1b1")));
        assert_eq!(first.center.name, "The Meeting of the Lord");
        let remember = p.scenes.iter().filter(|s| s.prayer.as_deref() == Some("remember")).map(|s| s.title.as_str()).collect::<Vec<_>>();
        assert_eq!(remember, ["The Meeting of the Lord", "The Flight into Egypt", "The Twelve-Year-Old Jesus in Jerusalem", "The Wedding at Cana", "At the Cross"]);

        // All 150: three times round, fifteen remembrances.
        let p = plan(json!({ "prayers": { "devotion": "theotokos-rule", "ruleDay": 0 } }));
        assert_eq!(p.scenes.iter().filter(|s| s.prayer.as_deref() == Some("theotokos")).count(), 150);
        assert_eq!(p.scenes.iter().filter(|s| s.prayer.as_deref() == Some("remember")).count(), 15);
        let eleventh = p.scenes.iter().find(|s| s.section == "decade-11").unwrap();
        assert_eq!(eleventh.bead.as_deref(), Some("d1b1"));

        // For beginners: from the tenth small bead to the big bead, and round from the medal.
        let p = plan(json!({ "prayers": { "devotion": "theotokos-rule" }, "words": { "guide": true } }));
        let after = |bead: &str, prayer: &str| {
            p.scenes.iter().find(|s| s.bead.as_deref() == Some(bead) && s.prayer.as_deref() == Some(prayer)).and_then(|s| s.next_move.as_ref()).map(|m| m.show.clone())
        };
        assert_eq!(after("medal", "door").as_deref(), Some("Move to the first small bead"));
        assert_eq!(after("d1b3", "theotokos"), None);
        assert_eq!(after("d1b10", "theotokos").as_deref(), Some("Move to the big bead"));
        assert_eq!(after("L2", "remember").as_deref(), Some("Stay on this bead"));
        assert_eq!(after("d5b10", "theotokos").as_deref(), Some("Move to the medal"));
        assert!(setup_error(json!({ "prayers": { "devotion": "theotokos-rule", "ruleDay": 4 } })).contains("ruleDay"));
    }

    #[test]
    fn own_wording_extras_and_readings() {
        let p = plan(json!({ "prayers": {
            "mysteries": "luminous",
            "wording": { "glorybe": ["Gloria Patri."] },
            "extraStart": [{ "title": "My intention", "lines": ["For my family."] }],
            "readings": { "1": "First line.\nSecond line." }
        } }));
        assert_eq!(p.prayer_count, 77);
        assert_eq!(p.scenes[2].title, "My intention");
        let glory = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("glorybe")).unwrap();
        assert_eq!(glory.lines, ["Gloria Patri."]);
        let reading = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("reading")).unwrap();
        assert_eq!(reading.place, "Decade 1 · Matthew 3:13-17");
        assert_eq!(reading.lines.len(), 2);
        assert!(reading.say_first.is_some(), "the mystery is named before the reading");
        let our_father = p.scenes.iter().find(|s| s.mystery == Some(1) && s.prayer.as_deref() == Some("ourfather")).unwrap();
        assert!(our_father.say_first.is_none(), "and not named twice");
    }

    #[test]
    fn a_missing_picture_is_a_warning_not_a_failure() {
        let p = plan(json!({ "rules": [{ "for": { "mystery": 1 }, "set": { "picture": { "file": "pictures/nowhere", "credit": "Someone" } } }] }));
        assert_eq!(p.warnings.len(), 1);
        assert!(p.scenes.iter().all(|s| s.picture.is_none()));
    }

    /// The opening title is the small picture a phone's gallery shows for the video.
    #[test]
    fn the_opening_title_says_what_it_is_and_when_to_pray_it() {
        let intro = |doc: serde_json::Value| plan(doc).scenes[0].clone();
        let when = |s: &Scene| s.announce.as_ref().map(|a| a.say.clone());
        let s = intro(json!({ "name": "Glorious Rosary with Paintings", "prayers": { "mysteries": "glorious" } }));
        assert_eq!(s.kind, SceneKind::Intro);
        assert_eq!(s.title, "Glorious Mysteries");
        assert_eq!(s.place, "The Holy Rosary");
        assert_eq!(when(&s).as_deref(), Some("Wednesdays and Sundays"));
        assert_eq!(s.center.name, "Glorious Rosary with Paintings");
        // A setup with no name of its own: the days again, inside the loop.
        let s = intro(json!({ "name": "Luminous Mysteries", "prayers": { "mysteries": "luminous" } }));
        assert_eq!(s.title, "Luminous Mysteries");
        assert_eq!(when(&s).as_deref(), Some("Thursdays"));
        assert_eq!(s.center.name, "Prayed on Thursdays");
        // The Rule of the Theotokos says which of its three days.
        let s = intro(json!({ "prayers": { "devotion": "theotokos-rule", "ruleDay": 2 } }));
        assert_eq!(s.title, "The Rule of the Theotokos");
        assert_eq!(when(&s).as_deref(), Some("Day 2 of 3"));
        // No day belongs to the Jesus Prayer, so none is shown.
        let s = intro(json!({ "prayers": { "devotion": "jesus-prayer" } }));
        assert_eq!(s.title, "The Jesus Prayer");
        assert_eq!(when(&s), None);
    }

    /// Your own prayers on the rosary's beads: by default the Jesus Prayer where the rosary has the Hail Mary.
    #[test]
    fn your_own_prayers_walk_the_rosarys_beads() {
        let p = plan(json!({ "prayers": {
            "devotion": "chaplet",
            "custom": { "items": ["For a Clear Mind"], "references": ["John 14:26"] },
            "readings": { "1": "A line of the reading." }
        } }));
        let prayers: Vec<&Scene> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).collect();
        let said = |name: &str| prayers.iter().filter(|s| s.prayer.as_deref() == Some(name)).count();
        // Three on the strand and fifty round the loop; an Our Father on each of the six big beads; a Glory Be on each stretch of chain.
        assert_eq!((said("jesus"), said("ourfather"), said("glorybe")), (53, 6, 6));
        assert_eq!((said("sign"), said("creed"), said("reading")), (2, 1, 1));
        // Nothing of the Rosary's own is said, and nothing on screen calls a decade a mystery.
        assert_eq!((said("hailmary"), said("hhq"), said("fatima")), (0, 0, 0));
        assert!(p.scenes.iter().all(|s| s.announce.as_ref().map_or(true, |a| !a.lead.contains("Mystery"))));
        assert!(p.title.contains("Prayers on the Rosary") && !p.title.contains("Mysteries"), "{}", p.title);
        // The same beads, in the rosary's order.
        let beads: Vec<&str> = prayers.iter().filter_map(|s| s.bead.as_deref()).collect();
        assert_eq!(&beads[..9], ["cross", "cross", "p1", "p2", "p3", "p4", "g0", "p5", "p5"]);
        assert_eq!(beads.last(), Some(&"cross"));
        // A decade with a name is named, with its reading first and where the reading is from.
        let reading = prayers.iter().find(|s| s.prayer.as_deref() == Some("reading")).unwrap();
        assert_eq!((reading.place.as_str(), reading.bead.as_deref()), ("Decade 1 · John 14:26", Some("p5")));
        assert_eq!(reading.announce.as_ref().map(|a| (a.lead.as_str(), a.say.as_str())), Some(("The first decade", "For a Clear Mind")));
        assert_eq!(reading.say_first.as_deref(), Some("The first decade. For a Clear Mind."));
        // A decade with no name is only numbered.
        let second = prayers.iter().find(|s| s.bead.as_deref() == Some("d2b1")).unwrap();
        assert_eq!((second.title.as_str(), second.announce.is_none(), second.center.name.as_str()), ("The Jesus Prayer", true, "Decade 2"));
        assert_eq!(second.pip, Some([1, 10]));
    }

    #[test]
    fn each_kind_of_bead_takes_your_own_words_or_none() {
        let p = plan(json!({ "prayers": { "devotion": "chaplet", "chaplet": {
            "small": { "title": "Come, Holy Spirit", "lines": ["Come, Holy Spirit,", "fill the hearts of your faithful."] },
            "chain": { "prayer": "none" }
        } } }));
        let prayers: Vec<&Scene> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).collect();
        let said = |name: &str| prayers.iter().filter(|s| s.prayer.as_deref() == Some(name)).count();
        assert_eq!((said("own"), said("jesus"), said("glorybe"), said("ourfather")), (53, 0, 0, 6));
        assert_eq!(prayers.iter().find(|s| s.bead.as_deref() == Some("d4b7")).unwrap().title, "Come, Holy Spirit");
        assert!(setup_error(json!({ "prayers": { "devotion": "chaplet", "chaplet": { "small": { "prayer": "none" } } } })).contains("small beads"));
        assert!(setup_error(json!({ "prayers": { "chaplet": { "big": { "prayer": "hello" } } } })).contains("not a prayer this tool knows"));
    }

    #[test]
    fn the_first_video_is_about_thirteen_minutes() {
        let p = plan(json!({ "prayers": { "mysteries": "luminous" } }));
        assert!((740.0..840.0).contains(&p.seconds), "guessed {} seconds", p.seconds);
    }

    #[test]
    fn the_title_says_what_the_video_is() {
        let title = |doc: serde_json::Value| plan(doc).title;
        // Nothing chosen: today's mysteries (a Thursday), the usual voice, model and screen.
        assert_eq!(title(json!({})), "2026-11-19 The Holy Rosary - Luminous Mysteries (Imperial - Male, Eleven v4, 2076x2152)");
        // A setup named only for its mysteries adds nothing, even when it has been turned to another set.
        assert_eq!(title(json!({ "name": "Joyful Mysteries", "prayers": { "mysteries": "joyful" } })), "2026-11-19 The Holy Rosary - Joyful Mysteries (Imperial - Male, Eleven v4, 2076x2152)");
        assert_eq!(title(json!({ "name": "Luminous Mysteries", "prayers": { "mysteries": "joyful" } })), "2026-11-19 The Holy Rosary - Joyful Mysteries (Imperial - Male, Eleven v4, 2076x2152)");
        assert_eq!(title(json!({ "name": "Today's Mysteries" })), "2026-11-19 The Holy Rosary - Luminous Mysteries (Imperial - Male, Eleven v4, 2076x2152)");
        // Part of the rosary, a setup with a name of its own, another model, and no picture so no screen.
        assert_eq!(
            title(json!({
                "name": "For a Walk",
                "prayers": { "mysteries": "sorrowful", "opening": false, "firstDecade": 2, "lastDecade": 2 },
                "voice": { "model": "eleven_multilingual_v2" },
                "output": { "video": false, "audio": true }
            })),
            "2026-11-19 The Holy Rosary - Sorrowful Mysteries - Decade 2 + Closing - For a Walk (Imperial - Male, Eleven Multilingual v2)"
        );
        assert_eq!(title(json!({ "prayers": { "closing": false, "lastDecade": 3 } })), "2026-11-19 The Holy Rosary - Luminous Mysteries - Opening + Decades 1 to 3 (Imperial - Male, Eleven v4, 2076x2152)");
        // Who is heard: voices in turn, one that answers, none at all.
        assert_eq!(title(json!({ "voice": { "name": "Ann + Ben", "respond": "Cat" } })), "2026-11-19 The Holy Rosary - Luminous Mysteries (Ann + Ben with Cat, Eleven v4, 2076x2152)");
        assert_eq!(title(json!({ "voice": { "on": false }, "screen": { "preset": "tv-1080p" } })), "2026-11-19 The Holy Rosary - Luminous Mysteries (no voice, 1920x1080)");
        // More than three voices are counted. Two models are both named.
        assert_eq!(
            title(json!({ "voice": { "name": "Ann + Ben" }, "rules": [{ "for": { "prayer": "hailmary" }, "set": { "voice": { "name": "Cat + Dan", "model": "eleven_flash_v2_5" } } }] })),
            "2026-11-19 The Holy Rosary - Luminous Mysteries (4 voices, Eleven v4 + Eleven Flash v2.5, 2076x2152)"
        );
        // The day is the day it is made, not always the 19th.
        let later = Context { today: chrono::NaiveDate::from_ymd_opt(2027, 1, 3).unwrap(), search: vec![] };
        assert_eq!(build(&from_doc(&json!({ "prayers": { "mysteries": "joyful" } })).unwrap(), &later).unwrap().title, "2027-01-03 The Holy Rosary - Joyful Mysteries (Imperial - Male, Eleven v4, 2076x2152)");
        // A file name the person gives is the title, as it stands. No day is added.
        assert_eq!(title(json!({ "output": { "fileName": "  Thursday, for Mum " } })), "Thursday, for Mum");
        // The other prayers are named for themselves, not for mysteries.
        assert_eq!(title(json!({ "prayers": { "devotion": "jesus-prayer" } })), "2026-11-19 The Jesus Prayer (Imperial - Male, Eleven v4, 2076x2152)");
        assert_eq!(
            title(json!({ "name": "Evening", "prayers": { "devotion": "own", "title": "Prayer for Peace", "own": [{ "prayer": "sign" }] } })),
            "2026-11-19 Prayer for Peace - Evening (Imperial - Male, Eleven v4, 2076x2152)"
        );
        assert_eq!(title(json!({ "prayers": { "devotion": "jesus-prayer", "opening": false } })), "2026-11-19 The Jesus Prayer - 33 Knots + Closing (Imperial - Male, Eleven v4, 2076x2152)");
    }

    #[test]
    fn the_jesus_prayer_goes_once_round_the_rope() {
        let p = plan(json!({ "prayers": { "devotion": "jesus-prayer" } }));
        let got = prayers_of(&p);
        let mut want: Vec<(String, String)> = vec![("cross".into(), "sign".into())];
        for k in 1..=33 {
            want.push((format!("k{k}"), "jesus".into()));
        }
        want.push(("cross".into(), "amen".into()));
        assert_eq!(got, want, "the Sign of the Cross, the prayer once on each knot, then Amen");
        assert_eq!(p.prayer_count, 35);
        assert_eq!(p.devotion, Devotion::JesusPrayer);
        // Every knot is prayed on, and the drawing is the rope's.
        for spot in &p.stage.drawing.spots {
            assert!(p.stage.first_scene.contains_key(&spot.id), "nothing is prayed on {}", spot.id);
        }
        let twelfth = p.scenes.iter().find(|s| s.bead.as_deref() == Some("k12")).unwrap();
        assert_eq!(twelfth.place, "Knot 12 of 33");
        assert_eq!(twelfth.lines.join(" "), "Lord Jesus Christ, Son of God, have mercy on me, a sinner.");
        assert_eq!((twelfth.center.number.as_deref(), twelfth.center.name.as_str()), (Some("12"), "of 33"), "the count sits in the loop");
        assert_eq!(twelfth.section, "round-1");
        assert_eq!(p.scenes[0].title, "The Jesus Prayer");
        assert_eq!(p.scenes.last().unwrap().lines[0], "That is one round of the prayer rope.");
        // A rule can reach the closing alone: the bell before the Amen, and nowhere else.
        let p = plan(json!({ "prayers": { "devotion": "jesus-prayer" }, "rules": [{ "for": { "section": "closing" }, "set": { "pace": { "bell": true } } }] }));
        let rung: Vec<&str> = p.scenes.iter().filter(|s| s.bell).map(|s| s.prayer.as_deref().unwrap()).collect();
        assert_eq!(rung, ["amen"]);
    }

    #[test]
    fn your_own_prayers_in_parts() {
        let p = plan(json!({ "prayers": { "devotion": "own", "title": "Prayer for Discernment", "own": [
            { "part": "Opening", "prayer": "sign" },
            { "part": "Scripture", "title": "James 1:5", "say": "James, chapter one, verse five.", "lines": ["If you need wisdom, ask our generous God, and he will give it to you.", "He will not rebuke you for asking."] },
            { "title": "Psalm 141:3", "lines": ["Take control of what I say, O LORD, and guard my lips."] },
            { "part": "The Prayer", "title": "For Good Speech", "lineByLine": true, "lines": ["Line one.", "Line two.", "Amen."] },
            { "part": "Silence", "silence": 30 },
            { "part": "The Jesus Prayer", "prayer": "jesus", "times": 3 }
        ] } }));
        let prayers: Vec<(&str, &str, &str)> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).map(|s| (s.section.as_str(), s.prayer.as_deref().unwrap(), s.title.as_str())).collect();
        assert_eq!(
            prayers,
            [
                ("part-1", "sign", "Sign of the Cross"),
                ("part-2", "own", "James 1:5"),
                ("part-2", "own", "Psalm 141:3"),
                ("part-3", "own", "For Good Speech"),
                ("part-3", "own", "For Good Speech"),
                ("part-3", "own", "For Good Speech"),
                ("part-4", "silence", "Silence"),
                ("part-5", "jesus", "The Jesus Prayer"),
                ("part-5", "jesus", "The Jesus Prayer"),
                ("part-5", "jesus", "The Jesus Prayer"),
            ]
        );
        let scenes: Vec<&Scene> = p.scenes.iter().filter(|s| s.kind == SceneKind::Prayer).collect();
        // Nothing is held, so no bead is lit and none is drawn.
        assert!(scenes.iter().all(|s| s.bead.is_none()) && p.stage.drawing.spots.is_empty());
        // The reference is said first and not shown. The verse is shown and said.
        assert_eq!(scenes[1].say_first.as_deref(), Some("James, chapter one, verse five."));
        assert_eq!(scenes[1].place, "Scripture");
        assert!(scenes[2].say_first.is_none());
        // One line at a time, counted, each with its own quiet after it.
        assert_eq!(scenes[3].lines, ["Line one."]);
        assert_eq!((scenes[4].pip, scenes[5].lines[0].as_str()), (Some([2, 3]), "Amen."));
        assert_eq!(scenes[4].place, "The Prayer · Line 2 of 3");
        // Thirty seconds of quiet, with nothing said.
        assert!(scenes[6].lines.is_empty() && scenes[6].silence == 30.0 && scenes[6].seconds >= 30.0);
        assert_eq!(scenes[6].hint.as_deref(), Some("Quiet for 30 seconds."));
        // Three times, counted.
        assert_eq!(scenes[8].pip, Some([2, 3]));
        assert_eq!(scenes[8].place, "2 of 3");
        // The parts are the chapters.
        let chapters: Vec<&str> = p.scenes.iter().filter_map(|s| s.chapter.as_deref()).collect();
        assert_eq!(chapters, ["Prayer for Discernment", "Opening", "Scripture", "The Prayer", "Silence", "The Jesus Prayer"]);
        assert_eq!(scenes[2].center.name, "Scripture");
    }

    #[test]
    fn the_bell_rings_where_a_choice_of_it_begins() {
        let rung = |doc: serde_json::Value| -> Vec<String> { plan(doc).scenes.iter().filter(|s| s.bell).map(|s| format!("{}:{}", s.section, s.bead.clone().unwrap_or_default())).collect() };
        // Off unless asked for, as in the first video.
        assert!(rung(json!({})).is_empty());
        // For the whole video: once at the start of each section.
        assert_eq!(rung(json!({ "pace": { "bell": true } })), ["opening:cross", "decade-1:p5", "decade-2:L2", "decade-3:L3", "decade-4:L4", "decade-5:L5", "closing:medal"]);
        // For one bead: on that bead.
        assert_eq!(rung(json!({ "rules": [{ "for": { "bead": "d2b5" }, "set": { "pace": { "bell": true } } }] })), ["decade-2:d2b5"]);
        // And the bell's time is counted.
        let with = plan(json!({ "pace": { "bell": true } }));
        let without = plan(json!({}));
        assert!((with.seconds - without.seconds - 7.0 * BELL_LEAD).abs() < 0.01);
    }

    #[test]
    fn a_reading_can_have_its_own_heading() {
        let p = plan(json!({ "prayers": { "mysteries": "joyful", "readingTitle": "The Gospel Scene", "readings": { "1": "Gabriel is sent to Mary." } } }));
        let reading = p.scenes.iter().find(|s| s.prayer.as_deref() == Some("reading")).unwrap();
        assert_eq!(reading.title, "The Gospel Scene");
        assert_eq!(reading.place, "Decade 1 · Luke 1:26-38");
    }
}
