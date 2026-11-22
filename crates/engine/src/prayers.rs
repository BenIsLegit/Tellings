//! The words. Traditional wording, copied line for line from the first video
//! (`prototype/core.js`). Do not reword anything here. A person who wants
//! different wording sets their own text in a setup; that never touches this file.
//!
//! The Jesus Prayer came later, in the words the person gave: "Lord Jesus
//! Christ, Son of God, have mercy on me, a sinner." It is the wording Orthodox
//! parishes give for the prayer rope, checked on 2026-11-21 against the pages
//! of Saint George Greek Orthodox Cathedral, Greenville, SC (Greek Orthodox
//! Archdiocese of America) and Saint John the Evangelist Orthodox Church,
//! Beaver Falls, PA. Both also give the shorter "Lord Jesus Christ, have mercy
//! on me." A person who prays that one sets it as their own wording.

pub struct PrayerText {
    pub key: &'static str,
    pub title: &'static str,
    pub lines: &'static [&'static str],
    /// When two voices take turns, the second voice starts at this line.
    /// `None` means the prayer is said straight through by the leader.
    pub response_from: Option<usize>,
}

pub const PRAYERS: &[PrayerText] = &[
    PrayerText {
        key: "sign",
        title: "Sign of the Cross",
        lines: &[
            "In the name of the Father,",
            "and of the Son,",
            "and of the Holy Spirit.",
            "Amen.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "creed",
        title: "Apostles' Creed",
        lines: &[
            "I believe in God, the Father almighty,",
            "Creator of heaven and earth,",
            "and in Jesus Christ, his only Son, our Lord,",
            "who was conceived by the Holy Spirit,",
            "born of the Virgin Mary,",
            "suffered under Pontius Pilate,",
            "was crucified, died and was buried;",
            "he descended into hell;",
            "on the third day he rose again from the dead;",
            "he ascended into heaven,",
            "and is seated at the right hand of God the Father almighty;",
            "from there he will come to judge the living and the dead.",
            "I believe in the Holy Spirit,",
            "the holy catholic Church,",
            "the communion of saints,",
            "the forgiveness of sins,",
            "the resurrection of the body,",
            "and life everlasting.",
            "Amen.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "ourfather",
        title: "Our Father",
        lines: &[
            "Our Father, who art in heaven,",
            "hallowed be thy name;",
            "thy kingdom come;",
            "thy will be done",
            "on earth as it is in heaven.",
            "Give us this day our daily bread;",
            "and forgive us our trespasses,",
            "as we forgive those who trespass against us;",
            "and lead us not into temptation,",
            "but deliver us from evil.",
            "Amen.",
        ],
        response_from: Some(5),
    },
    PrayerText {
        key: "hailmary",
        title: "Hail Mary",
        lines: &[
            "Hail Mary, full of grace,",
            "the Lord is with thee.",
            "Blessed art thou among women,",
            "and blessed is the fruit of thy womb, Jesus.",
            "Holy Mary, Mother of God,",
            "pray for us sinners,",
            "now and at the hour of our death.",
            "Amen.",
        ],
        response_from: Some(4),
    },
    PrayerText {
        key: "glorybe",
        title: "Glory Be",
        lines: &[
            "Glory be to the Father,",
            "and to the Son,",
            "and to the Holy Spirit,",
            "as it was in the beginning,",
            "is now, and ever shall be,",
            "world without end.",
            "Amen.",
        ],
        response_from: Some(3),
    },
    PrayerText {
        key: "fatima",
        title: "O My Jesus",
        lines: &[
            "O my Jesus,",
            "forgive us our sins,",
            "save us from the fires of hell,",
            "and lead all souls to heaven,",
            "especially those in most need of thy mercy.",
            "Amen.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "hhq",
        title: "Hail, Holy Queen",
        lines: &[
            "Hail, holy Queen, Mother of mercy,",
            "our life, our sweetness, and our hope.",
            "To thee do we cry,",
            "poor banished children of Eve.",
            "To thee do we send up our sighs,",
            "mourning and weeping in this valley of tears.",
            "Turn then, most gracious advocate,",
            "thine eyes of mercy toward us,",
            "and after this, our exile,",
            "show unto us the blessed fruit of thy womb, Jesus.",
            "O clement, O loving, O sweet Virgin Mary.",
            "Pray for us, O holy Mother of God,",
            "that we may be made worthy of the promises of Christ.",
            "Amen.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "closing",
        title: "Closing Prayer",
        lines: &[
            "O God, whose only begotten Son,",
            "by his life, death, and resurrection,",
            "has purchased for us the rewards of eternal life,",
            "grant, we beseech thee,",
            "that by meditating upon these mysteries",
            "of the most holy Rosary of the Blessed Virgin Mary,",
            "we may imitate what they contain",
            "and obtain what they promise,",
            "through the same Christ our Lord.",
            "Amen.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "jesus",
        title: "The Jesus Prayer",
        lines: &["Lord Jesus Christ, Son of God,", "have mercy on me, a sinner."],
        response_from: None,
    },
    PrayerText {
        key: "amen",
        title: "Amen",
        lines: &["Amen."],
        response_from: None,
    },
    // The Rule of the Theotokos. See RULE_DECADES below for where the words come from.
    PrayerText {
        key: "theotokos",
        title: "O Theotokos and Virgin, Rejoice",
        lines: &[
            "O Theotokos and Virgin, rejoice,",
            "Mary, full of grace, the Lord is with thee;",
            "blessed art thou among women,",
            "and blessed is the Fruit of thy womb,",
            "for thou hast borne the Saviour of our souls.",
        ],
        response_from: None,
    },
    PrayerText {
        key: "door",
        title: "The Door of Compassion",
        lines: &[
            "The door of compassion open unto us O blessed Theotokos,",
            "for hoping in thee, let us not perish;",
            "through thee may we be delivered from adversities,",
            "for thou art the salvation of the Christian race.",
        ],
        response_from: None,
    },
];

pub fn prayer(key: &str) -> Option<&'static PrayerText> {
    PRAYERS.iter().find(|p| p.key == key)
}

/// One of the fifteen decades of the Rule of the Theotokos: what is
/// remembered after its ten prayers, and the petition said then.
pub struct RuleDecade {
    /// A short name for the decade, shown in the loop and as its chapter.
    pub name: &'static str,
    /// What we remember and pray for, as the source gives it.
    pub remember: &'static [&'static str],
    /// The petition. A line wholly in brackets, like "(names)", is not said:
    /// the voice stops there so you can say the names yourself.
    pub petition: &'static [&'static str],
}

/// The Rule of the Theotokos as St. Seraphim of Sarov Orthodox Church, an
/// American parish of the Russian Orthodox Church in Boise, Idaho, gives it
/// (stseraphimboise.org/load.php?pageid=1154, read on 2026-11-22): the Our
/// Father and "The door of compassion" first; then ten times "O Theotokos and
/// Virgin, rejoice"; after each ten, the remembrance and petition below; and
/// "The door of compassion" once more at the end. The words are the page's,
/// line for line. Only the lead-in naming each decade ("After the first
/// decade," "Second decade.") is left out, since the screen says which decade
/// it is. The quotation of Psalm 51 in the thirteenth decade is kept as the
/// page gives it, by the person's choice (2026-11-22).
pub const RULE_DECADES: [RuleDecade; 15] = [
    RuleDecade {
        name: "The Nativity of the Theotokos",
        remember: &["We remember the Nativity of the Most Holy Theotokos.", "We pray for mothers, fathers and children."],
        petition: &[
            "O Most Holy Lady Theotokos, save and keep Your servants",
            "(names of parents and relatives),",
            "and give rest with the saints",
            "(names)",
            "in Your eternal glory to those who have passed away.",
        ],
    },
    RuleDecade {
        name: "The Presentation of the Theotokos",
        remember: &["We recall the Presentation of the Holy Theotokos.", "We pray for those who have gone astray and fallen away from the Church."],
        petition: &["O Blessed Lady Mother of God, save and protect Your lost and wayward servants", "(names)", "and join them to the Holy Orthodox Church."],
    },
    RuleDecade {
        name: "The Annunciation",
        remember: &["We remember the Annunciation of the Most Holy Theotokos and pray for the quenching of sorrows and the consolation of those who mourn."],
        petition: &["O Most Holy Lady, Mother of God, quench our sorrows and send consolation to Your sick and grieving servants", "(names)."],
    },
    RuleDecade {
        name: "The Visitation",
        remember: &[
            "We remember the visitation of the Most Holy Theotokos to the righteous Elisabeth.",
            "We pray for the reunion of the separated, and for those whose relatives or children are missing.",
        ],
        petition: &["O Most Holy Mother of God, unite Your separated servants", "(names)."],
    },
    RuleDecade {
        name: "The Nativity of Christ",
        remember: &["We remember the Nativity of Christ and pray for the rebirth of our souls and a new life in Christ."],
        petition: &["O Most Holy Lady Theotokos, grant me, who has been baptized into Christ, to clothe myself with Christ."],
    },
    RuleDecade {
        name: "The Meeting of the Lord",
        remember: &[
            "We recall the Meeting of the Lord and the prophecy of St. Simeon, “…and a sword will pierce your own soul, too.”",
            "(See Luke 2:35)",
            "We pray that the Mother of God will meet our souls in the hour of our death, counting them worthy of receiving the Holy Communion, and guiding them through the aerial toll houses.",
        ],
        petition: &["O Most Holy Lady Theotokos, vouchsafe me in the hour of my last breath to partake of the Holy Mysteries and lead my soul through the terrible trials."],
    },
    RuleDecade {
        name: "The Flight into Egypt",
        remember: &["We remember the flight into Egypt and pray that the Queen of Heaven would help us to avoid temptations in this life and deliver us from misfortunes."],
        petition: &["O Most Holy Lady Theotokos, do not lead me into temptation in this life and deliver me from all misfortunes."],
    },
    RuleDecade {
        name: "The Twelve-Year-Old Jesus in Jerusalem",
        remember: &[
            "We recall the disappearance of the twelve-year-old child Jesus in Jerusalem and the sorrow of the Mother of God over the loss of Her Child.",
            "We pray, asking the Mother of God for an unceasing prayer to Her Son.",
        ],
        petition: &["O Most Holy Lady Theotokos, Most Pure Virgin Mary, grant me an unceasing Jesus Prayer."],
    },
    RuleDecade {
        name: "The Wedding at Cana",
        remember: &[
            "We recall the miracle at Cana of Galilee, when the Lord turned water into wine, hearing the words of His Mother, saying, “They have no wine.”",
            "We ask the Mother of God for help in our affairs and for deliverance from need.",
        ],
        petition: &["O Most Holy Mother of God, help me in all things, and deliver me from all need and sorrow."],
    },
    RuleDecade {
        name: "At the Cross",
        remember: &[
            "We recall the Mother of God standing at the Lord’s Cross, when sorrow pierced Her soul like a weapon.",
            "We ask the Mother of God to increase our spiritual strength and to drive away our despondency.",
        ],
        petition: &["O Most Holy Lady Theotokos, Blessed Virgin Mary, strengthen me spiritually and drive away my despondency."],
    },
    RuleDecade {
        name: "The Resurrection",
        remember: &["We remember the Resurrection of Christ and ask the Mother of God in prayer to resurrect our souls and give us vigour for new deeds of faith."],
        petition: &["O Most Holy Mother of God, resurrect my soul and grant me a constant readiness for new acts of faith."],
    },
    RuleDecade {
        name: "The Ascension",
        remember: &[
            "We remember the Ascension of Christ, at which the Mother of God was present.",
            "We pray and ask the Queen of Heaven to elevate our souls from earthly vain amusements and direct them towards the aspiration to the heavenly kingdom.",
        ],
        petition: &["O Most Holy Lady Theotokos, deliver me from vain thoughts and grant me a mind and a heart striving for the salvation of the soul."],
    },
    RuleDecade {
        name: "The Descent of the Holy Spirit",
        remember: &[
            "We remember the Zion Upper Room and the descent of the Holy Spirit on the apostles and the Mother of God.",
            "We pray, “Create in me a clean heart, O God, and renew a right spirit within me. Cast me not away from Thy presence, and take not Thy Holy Spirit from me.”",
        ],
        petition: &["O Most Holy Lady Theotokos, send down and strengthen the grace of the Holy Spirit in my heart."],
    },
    RuleDecade {
        name: "The Assumption of the Theotokos",
        remember: &["We remember the Assumption of the Most Holy Theotokos and ask Her for a peaceful and serene repose."],
        petition: &["O Most Holy Lady Theotokos, grant me a peaceful death."],
    },
    RuleDecade {
        name: "The Glory of the Theotokos",
        remember: &[
            "We remember the glory of the Mother of God, with which She is crowned by the Lord after Her departure from earth to Heaven, and we pray to Her not to abandon the faithful on earth, protecting them from every evil.",
        ],
        petition: &["O Most Holy Lady Theotokos, save me from all evil and protect me with Your omophorion."],
    },
];

/// How long the voice stops at a line wholly in brackets, if anything: long
/// enough to say names at "(names)", and no time for a note like "(See Luke
/// 2:35)", which is shown and not said. None means the line is said.
pub fn unsaid(line: &str) -> Option<f32> {
    let t = line.trim().trim_end_matches(['.', ',', ';']);
    if !(t.starts_with('(') && t.ends_with(')')) || t[1..t.len() - 1].contains('(') {
        return None;
    }
    Some(if t.starts_with("(names") { NAMES_PAUSE } else { 0.0 })
}

/// Seconds the voice waits at "(names)" for you to say them.
pub const NAMES_PAUSE: f32 = 4.0;

pub struct Mystery {
    pub name: &'static str,
    /// Where the scene is told in Scripture, if it is.
    pub reference: Option<&'static str>,
    pub note: Option<&'static str>,
}

pub struct MysterySet {
    pub key: &'static str,
    pub name: &'static str,
    /// Shown on the opening title: "Prayed on Thursdays".
    pub days: &'static str,
    pub items: [Mystery; 5],
}

const fn m(name: &'static str, reference: &'static str) -> Mystery {
    Mystery { name, reference: Some(reference), note: None }
}

pub const SETS: &[MysterySet] = &[
    MysterySet {
        key: "joyful",
        name: "Joyful",
        days: "Mondays and Saturdays",
        items: [
            m("The Annunciation", "Luke 1:26-38"),
            m("The Visitation", "Luke 1:39-56"),
            m("The Nativity", "Luke 2:1-20"),
            m("The Presentation in the Temple", "Luke 2:22-38"),
            m("The Finding of Jesus in the Temple", "Luke 2:41-52"),
        ],
    },
    MysterySet {
        key: "sorrowful",
        name: "Sorrowful",
        days: "Tuesdays and Fridays",
        items: [
            m("The Agony in the Garden", "Matthew 26:36-46"),
            m("The Scourging at the Pillar", "John 19:1"),
            m("The Crowning with Thorns", "Matthew 27:27-31"),
            m("The Carrying of the Cross", "Luke 23:26-32"),
            m("The Crucifixion", "Luke 23:33-46"),
        ],
    },
    MysterySet {
        key: "glorious",
        name: "Glorious",
        days: "Wednesdays and Sundays",
        items: [
            m("The Resurrection", "Matthew 28:1-10"),
            m("The Ascension", "Acts 1:6-11"),
            m("The Descent of the Holy Spirit", "Acts 2:1-13"),
            Mystery {
                name: "The Assumption of Mary",
                reference: None,
                note: Some("This one is not narrated in Scripture. It comes from Church tradition."),
            },
            Mystery {
                name: "The Coronation of Mary",
                reference: Some("Revelation 12:1"),
                note: Some("This one is not narrated directly in Scripture. It is often read with this verse."),
            },
        ],
    },
    MysterySet {
        key: "luminous",
        name: "Luminous",
        days: "Thursdays",
        items: [
            m("The Baptism in the Jordan", "Matthew 3:13-17"),
            m("The Wedding at Cana", "John 2:1-11"),
            m("The Proclamation of the Kingdom", "Mark 1:14-15"),
            m("The Transfiguration", "Matthew 17:1-8"),
            m("The Institution of the Eucharist", "Matthew 26:26-29"),
        ],
    },
];

pub fn set(key: &str) -> Option<&'static MysterySet> {
    SETS.iter().find(|s| s.key == key)
}

/// Sunday first. The usual custom for each day of the week.
pub const DAY_SET: [&str; 7] = ["glorious", "joyful", "sorrowful", "glorious", "luminous", "sorrowful", "joyful"];

pub const ROMAN: [&str; 5] = ["I", "II", "III", "IV", "V"];
pub const ORDINAL: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
/// The three opening Hail Marys are often offered for these.
pub const VIRTUES: [&str; 3] = ["faith", "hope", "love"];

/// Which set of mysteries is usual on a given date.
pub fn set_for_date(date: chrono::NaiveDate) -> &'static str {
    use chrono::Datelike;
    DAY_SET[date.weekday().num_days_from_sunday() as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn mysteries_follow_the_week() {
        // 2026-11-16 is a Monday.
        let monday = NaiveDate::from_ymd_opt(2026, 11, 16).unwrap();
        let expect = ["joyful", "sorrowful", "glorious", "luminous", "sorrowful", "joyful", "glorious"];
        for (i, want) in expect.iter().enumerate() {
            let day = monday + chrono::Duration::days(i as i64);
            assert_eq!(set_for_date(day), *want, "{day}");
        }
    }

    #[test]
    fn wording_matches_the_first_video() {
        // Spot checks against prototype/core.js. If one of these fails, a prayer was reworded.
        assert_eq!(prayer("hailmary").unwrap().lines[1], "the Lord is with thee.");
        assert_eq!(prayer("ourfather").unwrap().lines[0], "Our Father, who art in heaven,");
        assert_eq!(prayer("creed").unwrap().lines.len(), 19);
        assert_eq!(prayer("hhq").unwrap().lines.len(), 14);
        assert_eq!(prayer("closing").unwrap().lines[8], "through the same Christ our Lord.");
        assert_eq!(prayer("fatima").unwrap().lines[4], "especially those in most need of thy mercy.");
        assert_eq!(PRAYERS.len(), 12);
    }

    #[test]
    fn the_rule_of_the_theotokos_is_word_for_word() {
        // Joined with a space, as the voice says them, these are the sentences on the
        // source page (stseraphimboise.org, read 2026-11-22). If one fails, a prayer was reworded.
        assert_eq!(
            prayer("theotokos").unwrap().lines.join(" "),
            "O Theotokos and Virgin, rejoice, Mary, full of grace, the Lord is with thee; blessed art thou among women, and blessed is the Fruit of thy womb, for thou hast borne the Saviour of our souls."
        );
        assert_eq!(
            prayer("door").unwrap().lines.join(" "),
            "The door of compassion open unto us O blessed Theotokos, for hoping in thee, let us not perish; through thee may we be delivered from adversities, for thou art the salvation of the Christian race."
        );
        assert_eq!(
            RULE_DECADES[0].petition.join(" "),
            "O Most Holy Lady Theotokos, save and keep Your servants (names of parents and relatives), and give rest with the saints (names) in Your eternal glory to those who have passed away."
        );
        assert_eq!(RULE_DECADES[7].petition.join(" "), "O Most Holy Lady Theotokos, Most Pure Virgin Mary, grant me an unceasing Jesus Prayer.");
        assert_eq!(RULE_DECADES[14].petition.join(" "), "O Most Holy Lady Theotokos, save me from all evil and protect me with Your omophorion.");
        assert_eq!(RULE_DECADES[13].name, "The Assumption of the Theotokos", "the source's own name for it");
        assert!(RULE_DECADES.iter().all(|d| !d.remember.is_empty() && !d.petition.is_empty()));
    }

    #[test]
    fn names_are_left_for_you_to_say() {
        assert_eq!(unsaid("(names)"), Some(NAMES_PAUSE));
        assert_eq!(unsaid("(names of parents and relatives),"), Some(NAMES_PAUSE));
        assert_eq!(unsaid("(names)."), Some(NAMES_PAUSE));
        assert_eq!(unsaid("(See Luke 2:35)"), Some(0.0), "shown, not said, no wait");
        assert_eq!(unsaid("Hail Mary, full of grace,"), None);
        assert_eq!(unsaid("(one) and (two)"), None, "only a line wholly in brackets");
        // No prayer the rosary says has such a line, so nothing it says changes.
        assert!(PRAYERS.iter().flat_map(|p| p.lines.iter()).all(|l| unsaid(l).is_none()));
    }

    #[test]
    fn the_jesus_prayer_is_said_as_the_person_gave_it() {
        // The voice says the lines joined with a space. This is the sentence, word for word.
        assert_eq!(prayer("jesus").unwrap().lines.join(" "), "Lord Jesus Christ, Son of God, have mercy on me, a sinner.");
        assert_eq!(prayer("amen").unwrap().lines, ["Amen."]);
    }

    #[test]
    fn the_second_voice_starts_where_a_group_answers() {
        let at = |k: &str| prayer(k).unwrap().lines[prayer(k).unwrap().response_from.unwrap()];
        assert_eq!(at("ourfather"), "Give us this day our daily bread;");
        assert_eq!(at("hailmary"), "Holy Mary, Mother of God,");
        assert_eq!(at("glorybe"), "as it was in the beginning,");
    }
}
