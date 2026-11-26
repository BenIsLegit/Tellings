# Settings

Every setting, with its choices. Each one has a default, so a setup only lists what it changes.

This page is made by the tool itself (`pvc options --markdown`), so it always matches what the tool accepts.

## The setup itself

| Setting | Choices | What it does |
| --- | --- | --- |
| `name` | words | The name of the setup. Also the name of the video file. |
| `description` | words | A line about it, shown in the list. |

## The beads

| Setting | Choices | What it does |
| --- | --- | --- |
| `beads.kind` | five-decade-rosary | Which rosary, for the rosary. Only the five-decade rosary is built so far. The Jesus Prayer brings its own prayer rope of 33 knots, and your own prayers have no beads. |
| `beads.medal` | plain \| st-benedict \| miraculous | The medal where the strand joins the loop. |
| `beads.cross` | latin \| st-benedict \| orthodox \| greek \| knotted \| tassel \| celtic \| san-damiano \| medal | What hangs at the end. |
| `beads.style` | outline \| wood \| glass \| stone \| pearl \| metal \| knots | How the beads look. outline is the first video. |
| `beads.color` | a color, like #9A6B43 | Bead color. Leave out for the usual color of the style. |
| `beads.size` | 0.4 to 2 | Bead size. 1 is the first video. |
| `beads.cord` | chain \| cord | A fine chain or a thicker cord. |
| `beads.cordColor` | a color | Color of the chain or cord. |
| `beads.direction` | right-first \| left-first | Which way around the loop you go. |

## The prayers

| Setting | Choices | What it does |
| --- | --- | --- |
| `prayers.devotion` | rosary \| jesus-prayer \| theotokos-rule \| chaplet \| own | Which prayer. rosary is the five-decade rosary. jesus-prayer is the Jesus Prayer once on each knot of a 33-knot prayer rope, with the Sign of the Cross before and Amen after. theotokos-rule is the Rule of the Theotokos on the rosary's loop: "O Theotokos and Virgin, rejoice" ten times a decade, each decade with its remembrance and petition, fifty a day (see prayers.ruleDay). chaplet is your own prayers on the rosary's beads: the Jesus Prayer on each small bead, the Our Father on each big bead and the Glory Be on the chain, unless you change them in prayers.chaplet. It is not the Rosary. own is your own list of prayers, in prayers.own, with no beads. |
| `prayers.chaplet.small` | { "prayer": "jesus" } or { "title": "…", "lines": ["…"] } | For your own prayers on the rosary: what is said on each small bead. A prayer the tool knows, or your own title and lines. Your own lines win when there are any. |
| `prayers.chaplet.big` | { "prayer": "ourfather" } or your own title and lines | For your own prayers on the rosary: what is said on each big bead. { "prayer": "none" } says nothing there. |
| `prayers.chaplet.chain` | { "prayer": "glorybe" } or your own title and lines | For your own prayers on the rosary: what is said on the chain after each run of small beads. { "prayer": "none" } says nothing there. |
| `prayers.ruleDay` | 0 to 3 | For the Rule of the Theotokos: which fifty. 1 is decades 1 to 5, 2 is 6 to 10, 3 is 11 to 15, each once round the rosary. 0 is all 150, three times round. |
| `prayers.title` | words | The big title on the opening card. Leave out for the usual one: The Holy Rosary, The Jesus Prayer, The Rule of the Theotokos, Prayers on the Rosary, or My Prayers. |
| `prayers.mysteries` | today \| joyful \| sorrowful \| glorious \| luminous \| custom | Which mysteries. today picks by the day of the week. |
| `prayers.custom.name` | words | For your own mysteries: shown as "<name> Mysteries". |
| `prayers.custom.items` | a list of five names | For your own mysteries: one name for each decade. For your own prayers on the rosary: what each decade is for, like For a Clear Mind. Optional there. |
| `prayers.custom.references` | a list of five places | Where each decade's reading is from, like John 14:26. Shown over the reading. |
| `prayers.opening` | true \| false | Start at the crucifix (true), or go straight to the first decade (false). On a prayer rope: the Sign of the Cross on the cross first. |
| `prayers.closing` | true \| false | End with the Hail, Holy Queen and the Sign of the Cross. On a prayer rope: Amen, back at the cross. |
| `prayers.firstDecade` | 1 to 5 | The decade to start on. |
| `prayers.lastDecade` | 1 to 5 | The decade to end on. |
| `prayers.fatima` | true \| false | O My Jesus after each Glory Be. Optional in the rosary. |
| `prayers.closingPrayer` | true \| false | The Closing Prayer after the Hail, Holy Queen. Optional. |
| `prayers.gloryBe` | chain \| next-bead | Where the Glory Be goes: on the chain, or on the next big bead. |
| `prayers.wording` | { "hailmary": ["line", "line"] } | Your own wording for a prayer, line by line. Keys: sign, creed, ourfather, hailmary, glorybe, fatima, hhq, closing, jesus, amen. |
| `prayers.extraStart` | [{ "title": "…", "lines": ["…"] }] | Extra prayers after the opening Sign of the Cross. |
| `prayers.extraEnd` | [{ "title": "…", "lines": ["…"] }] | Extra prayers on the medal, before the final Sign of the Cross. |
| `prayers.readings` | { "1": "text" } | A reading before a mystery, keyed 1 to 5. You supply the text, word for word. |
| `prayers.readingTitle` | words | The heading over each reading. A Reading unless you change it, say to The Gospel Scene when you describe the scene instead of quoting it. |
| `prayers.own` | [{ "part": "…", "prayer": "sign", "title": "…", "lines": ["…"], "say": "…", "times": 3, "lineByLine": true, "silence": 30 }] | Your own prayers, in order, for devotion own. Each one: a prayer the tool knows (prayer), or your own title and lines. part starts a new part with that name; parts are the sections part-1, part-2 and so on. say is said aloud first and not shown, like a reading's reference spelled out. times says it that many times, counted. lineByLine says one line at a time, with the quiet after each. silence is seconds of quiet after it, or alone with no words. |

## The voice

Can be set for part of the video with a rule.

| Setting | Choices | What it does |
| --- | --- | --- |
| `voice.on` | true \| false | false means no voice: words on screen only, and no credits spent. |
| `voice.name` | a voice name, or several joined with + | The name of a voice in your ElevenLabs account. See: pvc voices. Several names take turns: Bella + George. |
| `voice.turnEvery` | prayer \| decade | With several voices: a different one on every prayer, or one voice for each decade. The opening and closing count as a decade each. |
| `voice.takes` | 1 to 20 | How many different recordings of each prayer take turns. 1 is one recording used every time, as in the first video. More costs more credits, once. |
| `voice.freshEachTime` | true \| false | A new recording every time a prayer is said, so no two sound the same. Costs the most credits. Wins over takes. |
| `voice.shuffle` | true \| false | Mix up the order of the takes and the voices, instead of going in turn. The mix is the same each time the video is made. |
| `voice.id` | a voice id | An exact ElevenLabs voice id. Wins over the name, and leads alone. |
| `voice.model` | a model id | The ElevenLabs model that speaks. See them, and what each costs, with: pvc models. eleven_v4 is the usual one. The first video was recorded with eleven_multilingual_v2. |
| `voice.direction` | words | How to say it, like: reverent, unhurried. Only Eleven v3 and v4 take direction. It is sent as a tag the voice does not read aloud, and left out for other models. |
| `voice.speed` | 0.4 to 2.5 | 1 is the pace of the first video. 0.8 is slower, 1.2 is faster. |
| `voice.exactSpeedup` | 0.5 to 4 | Skip the measuring and speed the recording up by exactly this much. |
| `voice.modelSpeed` | 0.7 to 1.2 | How fast ElevenLabs itself speaks. The tool still lands on voice.speed, so a higher number here means less speeding up afterwards. Eleven v4 has no speed setting. |
| `voice.stability` | 0 to 1 | ElevenLabs voice setting. Lower lets one recording differ more from the next. Leave out to use the voice's own. |
| `voice.similarity` | 0 to 1 | ElevenLabs voice setting: how closely to hold to the voice. Leave out to use the voice's own. |
| `voice.style` | 0 to 1 | ElevenLabs voice setting: how much to play up the voice's style. Leave out to use the voice's own. Not every model uses it. |
| `voice.speakerBoost` | true \| false | ElevenLabs voice setting: holds closer to the original speaker. Leave out to use the voice's own. Not every model uses it. |
| `voice.cloneStrength` | 0 to 1 | Only for a professional voice clone on Eleven v4: how closely to follow its recordings. ElevenLabs suggests 0. |
| `voice.seed` | a whole number | The same number asks ElevenLabs for the same recording again, as near as it can. Each take adds one, so takes still differ. |
| `voice.language` | a language code, like en | Tells the model which language the words are in. Eleven Multilingual v2 works it out by itself and ignores this. |
| `voice.normalize` | auto \| on \| off | Whether ElevenLabs spells out numbers and short forms before speaking them. auto lets it decide. |
| `voice.quality` | standard \| high | How fine the sound from ElevenLabs is. high needs the Creator plan or above. standard is the first video. |
| `voice.dictionary` | a dictionary name, or up to three joined with + | Pronunciation dictionaries in your ElevenLabs account, for a word the voice keeps saying wrong. See: pvc dictionaries. |
| `voice.recording` | a sound file | Your own recording of the prayer, used in place of a generated voice. Set it with a rule for one kind of prayer. |
| `voice.announceRecording` | a sound file | Your own recording of the mystery being named. |
| `voice.recordingSpeed` | 0.5 to 4 | Speed change for your own recordings. 1 leaves them alone. |
| `voice.respond` | a voice name | A second voice that answers with the second half of the Our Father, Hail Mary and Glory Be. |
| `voice.together` | true \| false | With a second voice that answers: record both halves in one go, as one conversation, so the answer follows on. Only Eleven v4 and v3 can. It is kept for that pair of voices and reused, like any recording. |
| `voice.dropAfter` | a number | 0 = the voice says every Hail Mary. 3 = it says the first three of each decade, then leaves the rest to you. |
| `voice.announce` | true \| false | Say the name of each mystery aloud. |
| `voice.sayMoves` | true \| false | For beginners: when a prayer ends and the next is on another kind of bead, the voice says where to move, like "Move to the big bead." or "Hold the chain, between the beads." From one small bead to the next it says nothing. Each phrase is recorded once, a few credits, and reused. |

## The pace

Can be set for part of the video with a rule.

| Setting | Choices | What it does |
| --- | --- | --- |
| `pace.before` | seconds | Quiet before each prayer. |
| `pace.after` | seconds | Quiet after each prayer. |
| `pace.announceGap` | seconds | Between naming the mystery and starting the Our Father. |
| `pace.think` | seconds | Extra time to think after the mystery is named. |
| `pace.secondsPerLine` | seconds | With no voice: how long each line of a prayer stays up. |
| `pace.minSeconds` | seconds | With no voice: the shortest any bead stays up. |
| `pace.vary` | seconds | Lets the quiet after each prayer differ from bead to bead, by up to this much either way. 0 keeps every pause the same. |
| `pace.transition` | fade \| cut | How one bead changes to the next. |
| `pace.fade` | seconds | Length of the soft fade. |
| `pace.intro` | seconds | How long the opening title stays up. Whole video only. |
| `pace.outro` | seconds | How long the ending stays up. Whole video only. |
| `pace.bell` | true \| false | A soft bell where this choice begins. For the whole video: at the start of each section. For one section or one bead: once, there. The voice comes in three seconds after it. |
| `pace.click` | true \| false | For beginners: a soft click when it is time to move your fingers to another kind of bead: off the small beads, onto the chain, to a big bead or the medal. Not from one small bead to the next. Made by the tool, so it costs nothing. |

## The words on screen

Can be set for part of the video with a rule.

| Setting | Choices | What it does |
| --- | --- | --- |
| `words.size` | 0.4 to 2.5 | Size of the words. 1 is the first video. |
| `words.text` | always \| first \| never | Show the prayer's words always, only the first time each prayer comes up, or never. |
| `words.follow` | true \| false | The line being spoken lights up. |
| `words.counter` | true \| false | The dots that fill as you go through a decade. |
| `words.progress` | true \| false | "Prayer 13 of 75" and the bar under it. |
| `words.mysteryName` | true \| false | The mystery's name beside the prayer. |
| `words.hints` | true \| false | Lines like "Many people offer this one for faith." |
| `words.place` | true \| false | The line that says where your fingers are. |
| `words.optionalLabel` | true \| false | The "Optional" label on optional prayers. |
| `words.guide` | true \| false | For beginners: big, plain words for the bead you are on, like "Big bead" or "Last small bead, 10 of 10". When the next prayer is on another kind of bead, where to move shows inside the loop of beads, and that bead is ringed. |

## The picture

Can be set for part of the video with a rule.

| Setting | Choices | What it does |
| --- | --- | --- |
| `picture.file` | a picture file | The picture. Set it with a rule for one mystery or section. Leave out for none. |
| `picture.focus` | like 50% 90% | Which part sits in the middle: across, then down. |
| `picture.zoom` | 1 to 5 | 1 shows as much as fits. Higher moves in closer. |
| `picture.credit` | words | Artist, title and date. |
| `picture.showCredit` | true \| false | Show the credit line. On by default. |
| `picture.place` | loop \| beside \| background | Inside the loop of beads, above the words, or behind everything. |
| `picture.show` | true \| false | false hides the picture here without forgetting which file it was. |

## Colors and fonts

Can be set for part of the video with a rule.

| Setting | Choices | What it does |
| --- | --- | --- |
| `colors.mode` | dark \| light | Dark is the first video. |
| `colors.background` | a color | The background. |
| `colors.panel` | a color | Behind pictures while they load, and other quiet surfaces. |
| `colors.text` | a color | The words. |
| `colors.quietText` | a color | The smaller, quieter words. |
| `colors.lines` | a color | The chain and thin lines. |
| `colors.done` | a color | Beads you have already prayed. |
| `colors.marker` | a color | The bead you are on. Gold in the first video. |
| `colors.titleFont` | a font name | The font for titles. Cardo in the first video. |
| `colors.textFont` | a font name | The font for everything else. Fira Sans in the first video. |

## The screen

| Setting | Choices | What it does |
| --- | --- | --- |
| `screen.preset` | pixel-9-pro-fold \| pixel-9-pro-fold-cover \| phone-tall \| phone-wide \| tablet \| tablet-tall \| tv-1080p \| tv-4k \| square | A named screen size. |
| `screen.width` | pixels | An exact width. Needs height too. |
| `screen.height` | pixels | An exact height. Needs width too. |
| `screen.safe.top` | pixels | Space kept clear at the top, for a camera cutout. |
| `screen.safe.right` | pixels | Space kept clear on the right. |
| `screen.safe.bottom` | pixels | Space kept clear at the bottom. |
| `screen.safe.left` | pixels | Space kept clear on the left. |
| `screen.fps` | 1 to 120 | Frames a second. 30 is the first video. |

## Background sound

| Setting | Choices | What it does |
| --- | --- | --- |
| `music.file` | a sound file | Music or chant that you supply. Leave out for silence. A file here wins over music.prompt. |
| `music.volume` | 0 to 1 | How loud it is under the voice. |
| `music.prompt` | words | Music for ElevenLabs to make, like: slow, quiet organ in an empty chapel. Describe the sound. Do not name a hymn, a song or an artist: ElevenLabs refuses those. Making it spends credits, about 900 a minute, once. The piece is kept. |
| `music.minutes` | 0.5 to 5 | How long a piece ElevenLabs makes. It loops under the whole video. Longer costs more: about 900 credits a minute, a rough figure. |
| `music.instrumental` | true \| false | true means no singing. Only for music ElevenLabs makes. |
| `music.take` | 1 to 99 | Which piece. A new number asks ElevenLabs for a different piece from the same words, and costs again. |

## What comes out

| Setting | Choices | What it does |
| --- | --- | --- |
| `output.video` | true \| false | A video file (.mp4). |
| `output.audio` | true \| false | A sound-only file (.m4a), for praying on a walk. |
| `output.captions` | true \| false | Captions: a separate .srt file, and the same captions inside the video, for players that can show them. |
| `output.chapters` | true \| false | Chapter marks, so you can jump to a decade. |
| `output.guide` | true \| false | The tap-through guide: a page you move a bead at a time. |
| `output.folder` | a folder | Where the files go. Leave out for Videos/Prayer Videos. |
| `output.fileName` | words | The file name, without the ending. It is also the title inside the file, which a player shows. Leave out for a name that says what the video is: the day it is made (like 2026-11-20, so files sort by day), the prayer, the mysteries, the part, the voice, the model and the screen size. A name you give is used as it is, with no day added. |
| `output.quality` | 0 to 51 | Picture quality. Lower is better and bigger. 18 is the first video. |

## Rules

```
Rules: one setting for part of the video
  The groups marked [narrows] can be set for part of the video with a rule.
  The narrowest rule wins: one bead beats one kind of prayer, which beats one
  mystery, which beats one section, which beats the whole video.

  A rule says where, then what:
    --rule "mystery=3: voice.name=Bella"
    --rule "prayer=ourfather: voice.name=George"
    --rule "section=closing: words.size=1.2"
    --rule "bead=d3b10: voice.name=Sarah"
    --rule "prayer=hailmary: voice.name=Bella + George; voice.takes=3"
    --rule "prayer=hailmary: voice.respond=George; voice.together=true"
    --rule "prayer=creed: voice.model=eleven_v3; voice.direction=reverent, unhurried"
    --rule "mystery=1: picture.file=pictures/baptism.jpg; picture.credit=Piero della Francesca, The Baptism of Christ, c. 1450"

  where:
    section  intro | opening | decade-1 … decade-5 | closing | outro
             decade-1 … decade-15 (the Rule of the Theotokos)
             round-1 (the knots of a prayer rope)
             part-1, part-2 … (the parts of your own prayers, in order)
    mystery  1 to 5 (also the five decades of your own prayers on the rosary)
    prayer   sign | creed | ourfather | hailmary | glorybe | fatima | hhq | closing
             jesus | amen | reading | extra | own (your own words) | silence
             theotokos | door | remember | petition (the Rule of the Theotokos)
    bead     cross | p1 … p5 (the strand, p1 nearest the cross) | medal
             d1b1 … d5b10 (decade 3, bead 10 is d3b10) | L2 … L5 (the big beads in the loop)
             g0 … g5 (the stretches of chain where the Glory Be is said)
             k1 … k33 (the knots of a prayer rope)
```
