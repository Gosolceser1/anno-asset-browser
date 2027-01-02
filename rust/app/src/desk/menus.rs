//! What the menus of the window offer: the same entries in the same order as in the Python one
//! (_build_menus in app/anno_rda_gui.py, asset_menu in app/anno_asset_browser.py, and
//! app/viewer_menu.py). What this program cannot do yet stands there in grey.
use anno_crowd::hologram;
use anno_effects::shots::ALONE;
use anno_files::game::Which;
use anno_render::ground::Look;
use anno_render::studio_worlds::WORLDS;

use super::blender::What as Gives;
use super::checks::Task;
use super::does::{Does, Page};
use super::extract::Act;
use super::farms::{Ground, Known};
use super::judging;
use super::lighting::RUNS;
use super::look::THEMES;
use super::outside;
use super::plot;
use super::popup::Line;
use super::scenes;
use super::speeds;
use super::texts::What;
use crate::choice::{Part, Picked};
use crate::clock;
use crate::journal::Log;
use crate::pace::VSync;
use crate::planned;
use crate::show;
use crate::wishes::{Sees, Time, Wishes};

fn inside(text: &str, lines: Vec<Line>) -> Line {
    Line::Inside(text.into(), lines)
}

/// How the window stands, as far as menus show it.
#[derive(Clone, Copy, Default)]
pub struct Now {
    pub last_grid: Option<Look>,
    pub theme: usize,
    pub is_larger: bool,
    pub waits: VSync,
    pub is_exploded: bool,
    pub is_sliced: bool,
    /// The slider of the ground's height is there.
    pub has_ground: bool,
    /// "Dependencies" lists also what those files need.
    pub deep: bool,
    pub has_details: bool,
    /// The list of parts is open.
    pub has_parts: bool,
    pub counts: bool,
    pub watches: bool,
    /// Something is open.
    pub has_object: bool,
    /// That is a .cfg, or the scene: it names files and has a text of its own.
    pub is_cfg: bool,
    /// It can go to Blender and into a GLB.
    pub saves_model: bool,
    /// It is in the picture and has triangles: there is something to take apart.
    pub has_mesh: bool,
    /// It is in the picture and has a time line.
    pub has_time: bool,
    /// A building is open whose pictures the style check can compare.
    pub can_judge: bool,
    /// Something from outside lies over the game.
    pub is_outside: bool,
    pub can_close_preview: bool,
    /// The object on show is one of a mod.
    pub is_modded: bool,
    /// What a mod brings was compared with the game's.
    pub has_style: bool,
    /// The object on show is starred.
    pub is_favorite: bool,
    /// Something was opened before what is on show, and after it.
    pub trail: [bool; 2],
    pub can_close_asset: bool,
    /// The game whose objects are open: some effects need what only one has.
    pub which: Option<Which>,
    /// The game of what is on show, which can be another one than that of the list.
    pub on_show: Option<Which>,
    /// Whether the game ships it with its fields and modules.
    pub farm: Known,
    /// Whether it has ground that it works on.
    pub ground: Ground,
    /// The user has laid modules of it, and does so now.
    pub is_laid: bool,
    pub is_laying: bool,
    pub wishes: Wishes,
}

/// One of several looks, and one that is on or off.
fn sees(text: &str, key: &'static str, is_on: bool, own: Sees) -> Line {
    match Line::choice(text, is_on, Does::Sees(own)) {
        Line::Does { text, mark, does, is_switch, .. } => {
            Line::Does { text, key, mark, does, is_switch }
        }
        other => other,
    }
}

fn turns(text: &str, key: &'static str, is_on: bool, own: fn(bool) -> Sees) -> Line {
    Line::switch(text, key, is_on, Does::Sees(own(!is_on)))
}

/// A switch for what stands beside a building; grey, with the reason, where it has none. What is on
/// can be switched off there too.
fn beside(text: &str, why_not: Option<&'static str>, is_on: bool, own: fn(bool) -> Sees) -> Line {
    match why_not {
        Some(why) if !is_on => Line::new(text, why, Does::NotNow),
        why => turns(text, why.unwrap_or_default(), is_on, own),
    }
}

fn through(text: &str, key: &'static str, is: bool, is_next: bool) -> Line {
    Line::new(text, key, if is { Does::Neighbour(is_next) } else { Does::NotNow })
}

/// Grey unless there *is* something that it could be done with.
fn only(is: bool, mut own: Line) -> Line {
    if let Line::Does { does, .. } = &mut own
        && !is
    {
        *does = Does::NotNow;
    }
    own
}

fn act(text: &str, key: &'static str, own: Act) -> Line {
    Line::new(text, key, Does::Extract(own))
}

fn star(now: Now) -> Line {
    let text = if now.is_favorite { "Remove from favorites" } else { "Add to favorites" };
    Line::new(text, "Ctrl+D", Does::Star)
}

const MODULES: &str = "Fields and modules";
const LAY_OUT: &str = "Edit module layout";
const LAID: &str = "Use custom layout";
const AREA: &str = "Work area and trees";

/// Whether the user can lay its modules: what the game ships with it does not matter for that.
fn lay_out(now: Now) -> Line {
    let does = Does::Plot(plot::Act::Shown);
    match now.farm {
        Known::Shipped | Known::NoLayout | Known::NoTiles | Known::OnlyBorders => {
            Line::switch(LAY_OUT, "", now.is_laying, does)
        }
        other => Line::new(LAY_OUT, other.why_not().unwrap_or(""), Does::NotNow),
    }
}

fn surprise(now: Now) -> Line {
    let is_on = now.wishes.surprises;
    turns("Play a random show when opening an asset", "", is_on, Sees::Surprise)
}

pub(super) const EXTRACTION: &str = "Extraction and verification";

/// The pages of the project that Help opens in the browser.
pub const MANUAL: &str =
    "https://github.com/Gosolceser1/anno-asset-browser/blob/main/docs/shared/manual.md";
const PROBLEM: &str = "https://github.com/Gosolceser1/anno-asset-browser/issues/new/choose";
const VERSIONS: &str = "https://github.com/Gosolceser1/anno-asset-browser/releases";

/// The one behind the three lines.
pub fn main(now: Now) -> Vec<Line> {
    let themes = THEMES.iter().enumerate();
    let themes =
        themes.map(|own| Line::choice(own.1.title, now.theme == own.0, Does::Theme(own.0)));
    vec![
        Line::new("Search assets and commands…", "Ctrl+K", Does::Find),
        Line::Rule,
        act("Open output folder", "", Act::OpenFolder),
        act("Choose output folder…", "", Act::Browse),
        act("Open Blender project…", "", Act::Looks(Task::OpensProject)),
        inside(
            "Mods and external files",
            vec![
                Line::new("Open model or mod…", "", Does::Outside(outside::Act::File)),
                Line::new("Open mod folder…", "", Does::Outside(outside::Act::Folder)),
                Line::Rule,
                only(
                    now.is_modded,
                    Line::new(
                        "Preview with similar buildings",
                        "",
                        Does::Outside(outside::Act::Beside),
                    ),
                ),
                only(
                    now.is_outside,
                    Line::new("Analyze mod style", "", Does::Outside(outside::Act::Style)),
                ),
                only(
                    now.has_style,
                    Line::new("Copy comparison report", "", Does::Outside(outside::Act::Copies)),
                ),
                only(
                    now.can_close_preview,
                    Line::new("Close mod preview", "", Does::Outside(outside::Act::Back)),
                ),
            ],
        ),
        Line::Rule,
        inside(
            EXTRACTION,
            vec![
                act("Extract all files", "F5", Act::Everything),
                act("Extract files changed by patches", "", Act::Changed),
                act("Extract all Blender assets", "", Act::ForBlender),
                act("Custom extraction…", "", Act::Own),
                act("Preview extraction", "F6", Act::Trial),
                Line::Rule,
                act("Verify game files", "F7", Act::Looks(Task::Game)),
                act("Verify extracted files…", "", Act::Looks(Task::Folder)),
                act("Save patch report…", "F8", Act::Looks(Task::Patched)),
                act("Check model in Blender", "", Act::Looks(Task::Blender(Gives::Checks))),
                Line::Rule,
                act("View folder sizes", "F9", Act::FolderSizes),
                act("View archive load order", "", Act::Looks(Task::Order)),
                act("View profile sizes", "", Act::ProfileSizes),
                act("Audit archive descriptors", "", Act::Looks(Task::Budget)),
            ],
        ),
        inside(
            "Games and tools",
            vec![
                Line::new("Choose game folder…", "Ctrl+O", Does::GameFolder),
                Line::new("Rescan for games", "", Does::FindGames),
                Line::Rule,
                act("Locate Blender…", "", Act::Looks(Task::Locates(0))),
                act("Locate rdm4…", "", Act::Looks(Task::Locates(1))),
                act("Locate texconv…", "", Act::Looks(Task::Locates(2))),
                act("Locate FileDBReader…", "", Act::Looks(Task::Locates(3))),
            ],
        ),
        inside(
            "Appearance",
            vec![
                inside("Theme", themes.collect()),
                Line::switch("Larger text", "", now.is_larger, Does::Larger),
                Line::Rule,
                surprise(now),
                Line::Rule,
                Line::new("Reset window size and position", "", Does::ResetWindow),
            ],
        ),
        inside(
            "Logs",
            vec![
                act("View extraction and verification log", "", Act::Details),
                act("Copy last command", "", Act::CopiesLast),
                Line::Rule,
                Line::new("Open warnings and errors log", "", Does::Opens(Log::Problems)),
                Line::new("Open debug log", "", Does::Opens(Log::Everything)),
                Line::new("Open last asset log", "", Does::Opens(Log::LastObject)),
                Line::new("Open asset logs folder", "", Does::Opens(Log::Objects)),
            ],
        ),
        inside(
            "Help",
            vec![
                Line::new("Open user manual", "F1", Does::Web(MANUAL)),
                Line::new("Keyboard shortcuts", "?", Does::Keys),
                Line::Rule,
                act("Run app diagnostics", "", Act::Looks(Task::Program)),
                act("Save diagnostic report", "", Act::Looks(Task::Report)),
                Line::new("Report a problem", "", Does::Web(PROBLEM)),
                Line::Rule,
                Line::new("What's new", "", Does::Changes),
                Line::new("Check for updates", "", Does::CheckForUpdates),
                Line::new("View releases on GitHub", "", Does::Web(VERSIONS)),
                Line::new("About", "", Does::About),
            ],
        ),
        Line::Rule,
        Line::new("Quit", "Ctrl+Q", Does::Quit),
    ]
}

/// "More" beside the object. *saves*: what "Extract" saves; *models*: which
/// of them can be seen alone; *rare*: `Sounds::rare`.
pub fn more(now: Now, saves: Vec<Line>, models: Vec<Line>, rare: Line) -> Vec<Line> {
    let of_object = |own: Line| only(now.has_object, own);
    let of_cfg = |own: Line| only(now.is_cfg, own);
    let of_model = |own: Line| only(now.saves_model, own);
    vec![
        // Only what has a .cfg can be a favorite, as in the Python window.
        of_cfg(star(now)),
        through("Back", "Alt+Left", now.trail[0], false),
        through("Forward", "Alt+Right", now.trail[1], true),
        only(now.can_close_asset, Line::new("Close asset", "", Does::CloseAsset)),
        of_cfg(Line::new("Compare assets…", "", Does::Scene(scenes::Act::Compare))),
        Line::Rule,
        of_model(act("Open in Blender", "", Act::Looks(Task::Blender(Gives::Opens)))),
        of_model(act("Export GLB…", "", Act::ExportGlb)),
        of_object(act("Render still in Blender", "", Act::Looks(Task::Blender(Gives::Draws)))),
        inside("Extraction options", saves),
        Line::Rule,
        if models.is_empty() {
            Line::new("Isolate model", "", Does::NotNow) // it has only one
        } else {
            inside("Isolate model", models)
        },
        inside(
            "Inspect",
            vec![
                of_cfg(Line::new("Dependencies", "", Does::Text(What::Needs { deep: now.deep }))),
                of_cfg(Line::new("Source XML", "", Does::Text(What::Source))),
                of_cfg(Line::new("Shared regional files", "", Does::Text(What::Kit))),
                of_object(Line::new("Buildings using this file", "", Does::Text(What::Users))),
                act("Asset diagnostics", "", Act::Looks(Task::Object)),
                rare,
                Line::Rule,
                Line::switch("Include nested props", "", now.deep, Does::Deep),
                Line::switch("Details bar", "", now.has_details, Does::Details),
            ],
        ),
    ]
}

/// The left side is also used by scripts and the animation code.
/// Keep it as the action ID and only change the text displayed in the menu.
pub(super) const SHOW_LABELS: &[(&str, &str)] = &[
    ("Planned, then built", "Build from blueprint"),
    ("Upgraded", "Building upgrade"),
    ("Blueprint from side to side", "Blueprint sweep"),
    ("Energy shield from the middle", "Expanding energy shield"),
    ("Falling code from the top down", "Falling code"),
    ("Faulty signal", "Signal interference"),
    ("Forged from glowing metal", "Molten metal"),
    ("Beamed in as golden dust", "Golden dust"),
    ("From the middle outwards", "Assemble from center"),
    ("From the outside in", "Assemble from edges"),
    ("Floor by floor from the sky", "Lower floors into place"),
    ("Raining down, tumbling", "Tumbling pieces"),
    ("Growing out of the ground", "Rise from the ground"),
    ("Wave from one end to the other", "Assembly wave"),
    ("Whirlwind", "Whirlwind assembly"),
    ("Orbit, docking one by one", "Orbit into place"),
    ("Magnet, floating pieces snap in", "Magnetic assembly"),
    ("Rebuilt from its ruin", "Rebuild from ruins"),
    ("Folding up like a pop-up card", "Pop-up assembly"),
    ("Clockwork, screwed out of the ground", "Clockwork spiral"),
    ("Explosion running backwards", "Reverse explosion"),
    ("Out of an explosion", "Emerging from a blast"),
    ("Blast after blast", "Successive blasts"),
    ("Blown up", "Explosion"),
    ("Blown up in slow motion", "Slow-motion explosion"),
    ("Shaken down by an earthquake", "Earthquake"),
    ("Lifted and slammed by gravity", "Gravity slam"),
    ("Collapsing into a heap", "Structural collapse"),
    ("Felled like a tree", "Topple like a tree"),
    ("Torn away by a storm", "Storm damage"),
    ("Carried off by a whirlwind", "Whirlwind destruction"),
    ("Losing its weight, then crashing down", "Weightless collapse"),
    ("Into a black hole", "Black hole"),
    ("Swallowed by the ground", "Sink into the ground"),
    ("Lifted off piece by piece", "Lift away in pieces"),
    ("Blown up, bullet time: once around it", "Bullet time: orbit"),
    ("Blown up, bullet time: flown through", "Bullet time: fly-through"),
    ("Blown up, bullet time: under fire", "Bullet time: under fire"),
    ("Shelled from far away", "Artillery strike"),
    ("Bombed from an airship", "Airship bombing"),
    ("Under an erupting volcano", "Volcanic eruption"),
    ("Into it and through it", "Fly through the model"),
    ("Once around it, low", "Low orbit"),
    ("Up from the street to the roof", "Rise from street to roof"),
    ("Slowly closer, from below", "Low-angle approach"),
    ("From high above down to the street", "Descend to street level"),
    ("Away from close by", "Pull back from close-up"),
    ("Straight from the front", "Front view"),
    ("Past it, sideways", "Side pass"),
    ("With the carts, from the first to the last", "Follow production chain carts"),
];

fn show_label(name: &'static str) -> &'static str {
    SHOW_LABELS.iter().find_map(|&(id, label)| (id == name).then_some(label)).unwrap_or(name)
}

/// The effects.
pub fn shows(now: Now) -> Vec<Line> {
    let effect = |name| Line::new(show_label(name), "", Does::Show(name));
    let names = show::names_of(now.which);
    let names: Vec<_> = names.map(effect).collect();
    let mut together = names;
    let apart = together.split_off(show::together());
    let holograms = hologram::STYLES.iter().map(|own| effect(own.name));
    let planned = planned::NAMES.into_iter().map(effect);
    let shots = ALONE
        .iter()
        .enumerate()
        .map(|(index, (name, _))| Line::new(show_label(name), "", Does::Shot(index)));
    vec![
        inside("Construction", planned.collect()),
        inside("Holograms", holograms.collect()),
        inside("Assembly", together),
        inside("Destruction", apart),
        inside("Camera moves", shots.collect()),
        Line::Rule,
        turns("Use cinematic camera for shows", "", now.wishes.filmed, Sees::Filmed),
        surprise(now),
    ]
}

/// *at_night*: how many lamps and effects of the object are there at night alone.
pub fn light(now: Now, at_night: usize) -> Vec<Line> {
    let own = now.wishes;
    let world = own.world();
    let minute = clock::minute(now.on_show, &own);
    let can_advance = minute.is_some() && clock::can_advance(now.on_show);
    let hour = |text, time| sees(text, "", own.time() == Some(time) && !own.runs, Sees::Game(time));
    // Its mark is inside: so the one in use is named outside too.
    let title = world.map_or("Studio light".into(), |own| format!("Studio light: {own}"));
    let worlds = WORLDS
        .iter()
        .map(|own| sees(own.name, "", world == Some(own.name), Sees::Studio(own.name)));
    let profile = |name, primary| {
        let action = Sees::InGame(primary);
        let mut wishes = own;
        wishes.take(action);
        let source = if wishes.world().is_some() { "studio" } else { "game" };
        let current = own.is_in_game() == primary;
        sees(
            &format!("Lighting profile {name}: {source}"),
            if current { "" } else { "R" },
            current,
            action,
        )
    };
    let mut lines = vec![
        profile("A", true),
        profile("B", false),
        Line::Rule,
        hour("Day", Time::Day),
        hour("Dawn", Time::Dawn),
        hour("Dusk", Time::Dusk),
        hour("Night", Time::Night),
        match minute {
            Some(minute) => {
                let text = format!("Time of day: {}…", clock::of_day(minute));
                Line::new(&text, "", Does::LightSettings)
            }
            None => Line::new("Time of day…", "", Does::NotNow),
        },
        only(can_advance, turns(RUNS, "", own.runs && can_advance, Sees::Runs)),
        inside(&title, worlds.collect()),
        Line::Rule,
    ];
    if at_night > 0 {
        // The night of the game, and back to its day.
        let (next, target) = if !own.runs && own.time() == Some(Time::Night) {
            (Time::Day, "day")
        } else {
            (Time::Night, "night")
        };
        let text = format!("Switch to {target} ({at_night} night-only lights and effects)");
        lines.push(Line::new(&text, "", Does::Sees(Sees::Game(next))));
    }
    lines.extend([
        // Two options of the games themselves; the second is of Anno 1800 alone.
        turns("Lock sun position", "", own.fixed_sun, Sees::FixedSun),
        only(
            now.on_show.or(now.which) == Some(Which::Anno1800),
            turns("Electricity (Anno 1800)", "", own.electric, Sees::Electric),
        ),
        Line::Rule,
        turns("Anti-aliasing", "", own.smooth, Sees::Smooth),
        v_sync(now.waits),
        turns("Depth blur and contact shadows", "", own.blurred, Sees::Blurred),
        Line::new("Lighting settings…", "", Does::LightSettings),
        Line::new("Graphics settings…", "", Does::GraphicsSettings),
    ]);
    lines
}

/// Whether pictures wait for the screen, as the switch of both games.
fn v_sync(taken: VSync) -> Line {
    let is_on = taken == VSync::On;
    Line::switch("V-sync", "", is_on, Does::Wait(if is_on { VSync::Off } else { VSync::On }))
}

/// Something that is done with the part that is chosen, if there *is* one.
fn with_part(text: &str, key: &'static str, is: bool, own: Part) -> Line {
    Line::new(text, key, if is { Does::Part(own) } else { Does::NotNow })
}

/// The right button on the picture: for the part under it, or for all of the view.
pub fn part(picked: &Picked, is_listed: bool) -> Vec<Line> {
    let mut lines = if picked.row.is_empty() {
        vec![Line::new("Reset camera", "F", Does::ResetCamera)]
    } else {
        vec![
            Line::new(picked.row.as_str(), "", Does::NotNow),
            Line::Rule,
            with_part("Zoom to selected part", ".", true, Part::Zoom),
            with_part("Hide selected part", "H", true, Part::Hide),
            with_part("Isolate selected part", "/", true, Part::Alone),
        ]
    };
    if !picked.hidden.is_empty() {
        lines.push(with_part("Show all parts", "Alt+H", true, Part::All));
    }
    lines.extend([
        Line::switch("Parts and materials", "N", is_listed, Does::Parts),
        Line::Rule,
        Line::new("Copy image", "Ctrl+C", Does::CopyPicture),
        Line::new("Save image as PNG", "F12", Does::SavePicture),
    ]);
    lines
}

/// These are manual alternatives, not a simulation of the aqueduct network.
pub(super) fn noria_preview(groups: &[crate::plays::PreviewGroup], selected: u32) -> Option<Line> {
    let mut lines = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        if group.choices.is_empty() {
            continue;
        }
        if !lines.is_empty() {
            lines.push(Line::Rule);
        }
        let choice = |bit, name: &str, on| {
            Line::choice(
                format!("{}: {name}", group.name),
                on,
                Does::NoriaPreview(Some((index, bit))),
            )
        };
        lines.push(choice(0, "No selection", group.select(selected, 0) == selected));
        for (bit, name) in &group.choices {
            lines.push(choice(*bit, name, selected & bit != 0));
        }
    }
    if lines.is_empty() {
        return None;
    }
    lines.push(Line::Rule);
    lines.push(Line::new("Reset preview", "", Does::NoriaPreview(None)));
    Some(inside("Noria preview", lines))
}

/// Use the supported grid for this picture without overwriting the stored preference.
pub(super) fn grid_for(which: Option<Which>, look: Option<Look>) -> Option<Look> {
    match look {
        Some(Look::Slanted) if which != Some(Which::Anno117) => Some(Look::Game),
        other => other,
    }
}

/// *levels*: the detail levels to choose from; *picked*: what is chosen in the picture.
/// *moves*: something of the object moves on joints; *has_markers*: it has an .ifo.
/// *has_plot*: that names the ground which it takes; *has_reach*: its ground can move.
pub fn view(
    now: Now,
    levels: Vec<Line>,
    picked: &Picked,
    [moves, has_markers, has_plot, has_reach]: [bool; 4],
) -> Vec<Line> {
    let is = !picked.says.is_empty();
    let own = now.wishes;
    let is_117 = now.on_show == Some(Which::Anno117);
    let grids = [
        ("Off", None),
        ("Game grid", Some(Look::Game)),
        ("Angled grid (Anno 117)", Some(Look::Slanted)),
        ("Subtle grid", Some(Look::Quiet)),
        ("High-contrast grid", Some(Look::Clear)),
    ];
    let speeds = speeds::all(now.on_show).into_iter();
    let speeds =
        speeds.map(|(text, pace)| sees(&text, "", own.pace == pace, Sees::Pace(pace))).collect();
    let current = grid_for(now.on_show, own.grid);
    let target = current.is_none().then(|| now.last_grid.unwrap_or(Look::Game));
    let grids = grids.map(|(text, look)| {
        let key = if look == grid_for(now.on_show, target) { "G" } else { "" };
        let enabled = look != Some(Look::Slanted) || is_117;
        only(enabled, sees(text, key, current == look, Sees::Grid(look)))
    });
    let mut grids = Vec::from(grids);
    if has_plot {
        grids.extend([Line::Rule, turns("Building plot", "", own.plot, Sees::Plot)]);
    }
    let [sharpness, brightness] = judging::lines(now.can_judge, own.judges);
    vec![
        Line::new("Reset camera", "F", Does::ResetCamera),
        turns("Perspective", "5", own.perspective, Sees::Perspective),
        if levels.is_empty() {
            Line::new("Detail level", "", Does::NotNow)
        } else {
            inside("Detail level", levels)
        },
        Line::Rule,
        inside("Playback speed", speeds),
        only(now.has_time, Line::new("Previous frame", "Left", Does::Frame(false))),
        only(now.has_time, Line::new("Next frame", "Right", Does::Frame(true))),
        Line::Rule,
        inside("Ground grid", grids),
        turns("Regional terrain", "", own.land, Sees::Land),
        only(
            own.land,
            Line::switch(
                "Switch island terrain",
                "",
                crate::land::other_island(),
                Does::OtherIsland,
            ),
        ),
        if has_reach {
            Line::switch("Ground height slider", "", now.has_ground, Does::HasGround)
        } else {
            Line::new("Ground height slider", "", Does::NotNow)
        },
        beside(MODULES, now.farm.why_not(), own.modules, Sees::Modules),
        lay_out(now),
        only(now.is_laid || own.laid, turns(LAID, "", own.laid, Sees::Laid)),
        beside(AREA, now.ground.why_not(), own.area, Sees::Area),
        // What is on can be switched off, also where nothing can be opened.
        only(
            now.has_mesh || now.has_object && now.is_exploded,
            Line::switch("Exploded view", "E", now.is_exploded, Does::Exploded),
        ),
        inside(
            "Exploded view options",
            vec![
                turns("Part labels and guides", "", own.names, Sees::Names),
                turns("Part details", "", own.facts, Sees::Facts),
                turns("Dust and weight", "", own.dust, Sees::Dust),
                turns("Cinematic camera", "", own.filmed, Sees::Filmed),
                turns("Part hierarchy", "", own.tree, Sees::Tree),
            ],
        ),
        only(
            now.has_mesh || now.has_object && now.is_sliced,
            Line::switch("Section cut and circular cutout", "C", now.is_sliced, Does::Slicing),
        ),
        Line::Rule,
        with_part("Zoom to selected part", ".", is, Part::Zoom),
        with_part("Hide selected part", "H", is, Part::Hide),
        with_part("Isolate selected part", "/", is, Part::Alone),
        with_part("Show all parts", "Alt+H", !picked.hidden.is_empty(), Part::All),
        Line::Rule,
        inside(
            "Inspect",
            vec![
                Line::switch("Parts and materials", "N", now.has_parts, Does::Parts),
                turns("Wireframe", "W", own.wireframe, Sees::Wireframe),
                turns("Light and particle markers", "O", own.signs, Sees::Signs),
                if moves {
                    turns("Bones", "", own.bones, Sees::Bones)
                } else {
                    Line::new("Bones", "", Does::NotNow)
                },
                if has_markers {
                    turns("Dummies, blockers and lights", "", own.markers, Sees::Markers)
                } else {
                    Line::new("Dummies, blockers and lights", "", Does::NotNow)
                },
                turns("Highlight front and back faces", "", own.sides, Sees::Sides),
                sharpness,
                brightness,
                turns("Interior walls", "", own.inside, Sees::Inside),
                Line::switch("Frame timing overlay", "", now.counts, Does::Counts),
                Line::switch("Trace slow frames", "", now.watches, Does::Watches),
                Line::new("Identify performance bottlenecks", "", Does::FindsLimit),
            ],
        ),
        Line::Rule,
        Line::new("Save image as PNG", "F12", Does::SavePicture),
        Line::new("Copy image", "Ctrl+C", Does::CopyPicture),
    ]
}

/// A right click on the *file* in the list, that is in that *archive*. *scene*: what of a scene can
/// be done.
pub fn object(
    now: Now,
    scene: Vec<Line>,
    file: &str,
    (archive, owner): (Option<&str>, Option<&str>),
) -> Vec<Line> {
    let is_model = file.ends_with(".cfg") || file.ends_with(".rdm");
    let mut lines = vec![
        act("Extract asset", "", Act::Object),
        act("Extract selected files", "", Act::Selected),
    ];
    if let Some(own) = owner {
        let name = own.rsplit('/').next().unwrap_or(own);
        let text = format!("Open parent asset ({name})");
        lines.insert(0, Line::new(&text, "", Does::OpenOwner));
    }
    if is_model {
        lines.push(act("Export GLB…", "", Act::ExportGlb));
    }
    lines.push(Line::Rule);
    if file.ends_with(".cfg") {
        lines.push(star(now));
    }
    lines.extend(scene);
    lines.extend([
        Line::Rule,
        Line::new("Show only this folder", "", Does::OnlyFolder),
        Line::new("Use folder for extraction", "", Does::TakesFolder),
        Line::new("Copy name", "", Does::CopyName),
        Line::new("Copy path", "", Does::CopyPath),
    ]);
    if let Some(own) = archive {
        lines.push(Line::new(format!("Copy archive name ({own})"), "", Does::CopyArchive));
    }
    lines
}

/// A right click on the title of a section in the list.
pub fn section(is_shut: bool) -> Vec<Line> {
    let text = if is_shut { "Expand section" } else { "Collapse section" };
    vec![Line::new(text, "", Does::TurnsSection)]
}

/// The right button on a text. *link*: the file that the mouse is over.
pub fn text(link: Option<&str>, has_marked: bool) -> Vec<Line> {
    let mut lines = Vec::new();
    if let Some(link) = link {
        let name = link.rsplit('/').next().unwrap_or(link);
        lines.push(Line::new(format!("Open {name}"), "", Does::OpenLink));
        lines.push(Line::new("Copy linked file path", "", Does::CopyLink));
        lines.push(Line::Rule);
    }
    let does = if has_marked { Does::CopyMarked } else { Does::NotNow };
    lines.push(Line::new("Copy", "Ctrl+C", does));
    lines.push(Line::new("Copy all of the text", "", Does::CopyText));
    lines
}

pub const PAGES: [(Page, &str); 3] =
    [(Page::Assets, "Assets"), (Page::Extract, "Extract"), (Page::Tools, "Tools")];

#[cfg(test)]
mod tests {
    use super::*;

    /// The names of all that is grey, also in the menus inside.
    fn grey(lines: &[Line]) -> Vec<&str> {
        let of = |own| match own {
            &Line::Does { ref text, does: Does::NotNow, .. } => vec![text.as_str()],
            Line::Inside(_, lines) => grey(lines),
            _ => Vec::new(),
        };
        lines.iter().flat_map(of).collect()
    }

    fn of(now: Now) -> [Vec<Line>; 2] {
        [
            more(now, vec![], vec![], Line::Rule),
            view(now, Vec::new(), &Picked::default(), [false; 4]),
        ]
    }

    #[test]
    fn external_file_actions_keep_their_order_and_availability() {
        use outside::Act::{Back, Beside, Copies, File, Folder, Style};
        let actions = |now| {
            main(now)
                .into_iter()
                .find_map(|line| match line {
                    Line::Inside(title, lines) if title == "Mods and external files" => Some(
                        lines
                            .into_iter()
                            .filter_map(|line| match line {
                                Line::Does { does, .. } => Some(does),
                                _ => None,
                            })
                            .collect::<Vec<_>>(),
                    ),
                    _ => None,
                })
                .unwrap()
        };
        let mut expected = [File, Folder, Beside, Style, Copies, Back].map(Does::Outside);
        let mut now = Now {
            is_modded: true,
            is_outside: true,
            can_close_preview: true,
            has_style: true,
            ..Now::default()
        };
        assert_eq!(actions(now), expected);
        now.has_style = false;
        expected[4] = Does::NotNow;
        assert_eq!(actions(now), expected);
        now.is_modded = false;
        expected[2] = Does::NotNow;
        assert_eq!(actions(now), expected);
        expected[2..].fill(Does::NotNow);
        assert_eq!(actions(Now::default()), expected);
        expected[5] = Does::Outside(Back);
        assert_eq!(actions(Now { can_close_preview: true, ..Now::default() }), expected);
    }

    #[test]
    fn help_has_a_manual_update_check_and_a_separate_download_link() {
        let menu = main(Now::default());
        let help = menu
            .iter()
            .find_map(|line| match line {
                Line::Inside(title, lines) if title == "Help" => Some(lines),
                _ => None,
            })
            .unwrap();
        assert!(help.windows(3).any(|items| matches!(items,
            [Line::Does { does: Does::Changes, .. },
             Line::Does { text, does: Does::CheckForUpdates, .. },
             Line::Does { does: Does::Web(VERSIONS), .. }] if text == "Check for updates"
        )));
    }

    #[test]
    fn display_names_keep_the_action_and_game_for_every_show_and_camera() {
        let mut aliases = std::collections::BTreeSet::new();
        for game in [Which::Anno117, Which::Anno1800] {
            let now = Now { which: Some(game), ..Now::default() };
            let mut names = std::collections::BTreeSet::new();
            let mut actions = Vec::new();
            let mut shots = Vec::new();
            for group in shows(now) {
                let Line::Inside(_, items) = group else { continue };
                for line in items {
                    let Line::Does { text, does, .. } = line else { panic!() };
                    let id = match does {
                        Does::Shot(i) => {
                            shots.push(i);
                            ALONE[i].0
                        }
                        Does::Show(name) => {
                            actions.push(name);
                            name
                        }
                        _ => panic!(),
                    };
                    assert!(names.insert(text.clone()), "{text}");
                    assert!(super::super::toured::same_name(&text, id), "{id}");
                    if text != id {
                        aliases.insert(id);
                    }
                }
            }
            let expected: Vec<_> = planned::NAMES
                .into_iter()
                .chain(hologram::STYLES.iter().map(|own| own.name))
                .chain(show::names_of(Some(game)))
                .collect();
            assert_eq!(actions, expected);
            assert_eq!(shots, (0..ALONE.len()).collect::<Vec<_>>());
        }
        for &(id, _) in SHOW_LABELS {
            assert!(aliases.contains(id), "{id}");
        }
    }

    #[test]
    fn lighting_profiles_keep_separate_sources_and_lamps_and_one_shortcut() {
        for game in [Which::Anno117, Which::Anno1800] {
            let mut now = Now { which: Some(game), on_show: Some(game), ..Now::default() };
            let select = |now: &mut Now, name: &str| {
                let lines = light(*now, 7);
                let mut keys = 0;
                let mut action = None;
                for line in lines {
                    if let Line::Does { text, key, mark, does: Does::Sees(own), .. } = line {
                        if key == "R" {
                            keys += 1;
                            assert_eq!(mark, "");
                        }
                        if super::super::toured::same_name(&text, name) {
                            action = Some(own);
                        }
                    }
                }
                assert_eq!(keys, 1);
                now.wishes.take(action.unwrap_or_else(|| panic!("{name}")));
            };
            let lamps = now.wishes.lamps();
            select(&mut now, "Plain materials");
            assert!(now.wishes.world().is_some());
            now.wishes.take(Sees::Lamps(!lamps));
            select(&mut now, "Lighting profile A: game");
            assert_eq!(now.wishes.lamps(), lamps);
            select(&mut now, "Night: 7 more fires and lamps");
            assert_eq!(now.wishes.time(), Some(Time::Night));
            select(&mut now, "Switch to day (7 night-only lights and effects)");
            assert_eq!(now.wishes.time(), Some(Time::Day));
            select(&mut now, "Lighting profile B");
            assert!(now.wishes.world().is_some());
            assert_ne!(now.wishes.lamps(), lamps);
            select(&mut now, "Nighttime");
            assert_eq!(now.wishes.time(), Some(Time::Night));
            now.wishes.take(Sees::Runs(true));
            select(&mut now, "Switch to night (7 night-only lights and effects)");
            assert!(!now.wishes.runs);
            assert_eq!(now.wishes.time(), Some(Time::Night));
        }
    }

    #[test]
    fn grid_shortcut_and_mark_follow_the_picture_without_losing_the_117_choice() {
        let mut now = Now { last_grid: Some(Look::Slanted), ..Now::default() };
        for (game, chosen) in [
            (Which::Anno117, Look::Slanted),
            (Which::Anno1800, Look::Game),
            (Which::Anno117, Look::Slanted),
        ] {
            now.on_show = Some(game);
            for enabled in [true, false] {
                now.wishes.take(Sees::Grid(if enabled { now.last_grid } else { None }));
                let lines = of(now);
                let mut keys = Vec::new();
                let mut marks = Vec::new();
                for line in &lines[1] {
                    if let Line::Inside(text, sub) = line
                        && text == "Ground grid"
                    {
                        for line in sub {
                            if let Line::Does {
                                does: Does::Sees(Sees::Grid(look)),
                                key,
                                mark,
                                ..
                            } = line
                            {
                                if *key == "G" {
                                    keys.push(*look);
                                }
                                if *mark == "●" {
                                    marks.push(*look);
                                }
                            }
                        }
                    }
                }
                assert_eq!(keys, [(!enabled).then_some(chosen)]);
                assert_eq!(marks, [enabled.then_some(chosen)]);
                assert_eq!(
                    grey(&lines[1]).contains(&"Angled grid (Anno 117)"),
                    game == Which::Anno1800
                );
            }
        }
    }

    #[test]
    fn electricity_is_of_anno_1800_alone() {
        let of = |which| light(Now { which: Some(which), ..Now::default() }, 0);
        // Of a game whose clock is not known there is none to set, and no day goes on.
        let clock = ["Time of day…", RUNS];
        let both = [clock[0], clock[1], "Electricity (Anno 1800)"];
        assert_eq!(grey(&of(Which::Anno117)), both);
        assert_eq!(grey(&of(Which::Anno1800)), clock);
    }

    #[test]
    fn changing_the_island_needs_ground() {
        for land in [false, true] {
            let mut now = Now::default();
            now.wishes.take(Sees::Land(land));
            let lines = view(now, vec![], &Picked::default(), [false; 4]);
            assert_eq!(grey(&lines).contains(&"Switch island terrain"), !land);
        }
    }

    #[test]
    fn a_farm_of_the_game_has_its_switch() {
        let of =
            |farm| view(Now { farm, ..Now::default() }, vec![], &Picked::default(), [false; 4]);
        assert!(!grey(&of(Known::Shipped)).contains(&MODULES));
        for own in [Known::Nothing, Known::Asked, Known::NoLayout, Known::OnlyBorders] {
            assert!(grey(&of(own)).contains(&MODULES));
        }
        // One lays them oneself where the game ships none.
        for (own, is_grey) in [
            (Known::Shipped, false),
            (Known::NoLayout, false),
            (Known::OnlyBorders, false),
            (Known::NoModules, true),
            (Known::Asked, true),
        ] {
            assert_eq!(grey(&of(own)).contains(&LAY_OUT), is_grey, "{own:?}");
        }
        let of = |ground, area| {
            let mut wishes = Wishes::default();
            wishes.take(Sees::Area(area));
            let now = Now { ground, wishes, ..Now::default() };
            view(now, vec![], &Picked::default(), [false; 4])
        };
        for own in [Ground::Nothing, Ground::Asked, Ground::HasNone, Ground::Unread] {
            assert!(grey(&of(own, false)).contains(&AREA));
            assert!(!grey(&of(own, true)).contains(&AREA)); // it can be switched off
        }
        assert!(!grey(&of(Ground::There, false)).contains(&AREA));
    }

    #[test]
    fn history_and_close_are_independent_in_each_game() {
        for which in [Which::Anno1800, Which::Anno117] {
            let now = Now {
                which: Some(which),
                has_object: true,
                trail: [true, false],
                ..Now::default()
            };
            let check = |now, disabled: &[&str]| {
                let lines = of(now);
                let unavailable = grey(&lines[0]);
                for label in ["Back", "Forward", "Close asset"] {
                    assert_eq!(unavailable.contains(&label), disabled.contains(&label));
                }
            };
            check(now, &["Forward", "Close asset"]);
            check(Now { can_close_asset: true, trail: [false, true], ..now }, &["Back"]);
        }
    }

    #[test]
    fn what_can_do_nothing_is_grey() {
        const FILES: [&str; 3] = ["Compare assets…", "Dependencies", "Source XML"];
        const MODEL: [&str; 2] = ["Open in Blender", "Export GLB…"];
        const APART: [&str; 2] = ["Exploded view", "Section cut and circular cutout"];
        const TIME: [&str; 2] = ["Previous frame", "Next frame"];
        let has = |[more, view]: &[Vec<Line>; 2], own: &[&str]| {
            let all = [grey(more), grey(view)].concat();
            let many = own.iter().filter(|own| all.contains(own)).count();
            assert!(many == 0 || many == own.len(), "some of {own:?} are grey, and others not");
            many > 0
        };
        let own = Now { has_object: true, ..Now::default() };
        // A building that moves.
        let (is_cfg, saves_model, has_mesh, has_time) = (true, true, true, true);
        let lines = of(Now { is_cfg, saves_model, has_mesh, has_time, ..own });
        assert_eq!([&FILES[..], &MODEL, &APART, &TIME].map(|own| has(&lines, own)), [false; 4]);
        // An object that has only effects.
        let lines = of(Now { is_cfg, has_time, ..own });
        let found = [&FILES[..], &MODEL, &APART, &TIME].map(|own| has(&lines, own));
        assert_eq!(found, [false, true, true, false]);
        // A lone .rdm that stands still.
        let lines = of(Now { saves_model, has_mesh, ..own });
        let found = [&FILES[..], &MODEL, &APART, &TIME].map(|own| has(&lines, own));
        assert_eq!(found, [true, false, false, true]);
        // Without anything, what is wrong can still be reported.
        assert!(!has(&of(Now::default()), &["Asset diagnostics"]));
    }
}
